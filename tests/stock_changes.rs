//! Changes to stock that must not lose anything: deleted rows are only
//! marked, the pages stop showing them and an item comes back with Undo;
//! moving part of a batch splits it without losing dates or price; sign-in
//! sessions outlive a restart.

mod common;

use common::*;
use vorrat::stock::queries::NewItem;

fn count(s: &vorrat::db::Store, table: &str) -> i64 {
    s.dump_table(table).unwrap().len() as i64
}

#[test]
fn a_deleted_item_is_hidden_and_comes_back() {
    let s = store();
    let rice = item_with(
        &s,
        NewItem {
            name: "Rice".into(),
            barcode: Some("4000000000001".into()),
            ..Default::default()
        },
    );
    s.add_batch(rice, 2.0, d(30), None, None).unwrap();
    s.add_shopping("Rice", Some(rice), None).unwrap();
    let token = s.delete_item(rice).unwrap();
    assert!(s.item(rice).unwrap().is_none());
    assert!(s.all_items().unwrap().is_empty());
    assert!(s.batches(None).unwrap().is_empty());
    assert!(s.shopping().unwrap().is_empty());
    assert!(s.item_by_barcode("4000000000001").unwrap().is_none());
    assert_eq!(count(&s, "items"), 1);
    assert_eq!(count(&s, "batches"), 1);

    let (id, msg) = s.undo(&token).unwrap();
    assert_eq!(id, Some(rice));
    assert!(msg.starts_with("Undone"), "{msg}");
    assert_eq!(s.item(rice).unwrap().unwrap().total, 2.0);
    assert_eq!(s.shopping().unwrap().len(), 1);
}

#[test]
fn a_deleted_items_barcode_can_be_used_again() {
    let s = store();
    let old = item_with(
        &s,
        NewItem {
            name: "Old".into(),
            barcode: Some("4000000000002".into()),
            ..Default::default()
        },
    );
    s.link_barcode("4000000000003", old).unwrap();
    s.delete_item(old).unwrap();
    let new = item_with(
        &s,
        NewItem {
            name: "New".into(),
            barcode: Some("4000000000002".into()),
            ..Default::default()
        },
    );
    s.link_barcode("4000000000003", new).unwrap();
    assert_eq!(s.item_by_barcode("4000000000002").unwrap().unwrap().id, new);
    assert_eq!(s.item_by_barcode("4000000000003").unwrap().unwrap().id, new);
}

#[test]
fn places_people_targets_and_entries_are_only_marked() {
    let s = store();
    let shelf = s.add_location("Shelf", None).unwrap();
    let rice = item(&s, "Rice");
    s.add_batch(rice, 1.0, None, Some(shelf), None).unwrap();
    let places = count(&s, "locations");
    s.delete_location(shelf).unwrap();
    assert!(!s.locations().unwrap().iter().any(|l| l.id == shelf));
    assert_eq!(count(&s, "locations"), places);
    assert_eq!(s.batches(None).unwrap()[0].location_id, None);

    let ana = s.add_member("person", "adult", "Ana", &[]).unwrap();
    let people = count(&s, "members");
    s.delete_member(ana).unwrap();
    assert!(!s.members().unwrap().iter().any(|m| m.id == ana));
    assert_eq!(count(&s, "members"), people);

    let targets = s.targets().unwrap();
    s.delete_target(targets[0].id).unwrap();
    assert_eq!(s.targets().unwrap().len(), targets.len() - 1);
    assert_eq!(count(&s, "targets"), targets.len() as i64);

    let (e, _) = s.add_shopping("Candles", None, None).unwrap();
    s.toggle_shopping(e).unwrap();
    s.clear_shopping_done().unwrap();
    assert!(s.shopping().unwrap().is_empty());
    assert_eq!(count(&s, "shopping"), 1);
}

#[test]
fn moving_part_of_a_batch_splits_it() {
    let s = store();
    let bag = s.add_location("Bag", None).unwrap();
    let rice = item(&s, "Rice");
    let b = s.add_batch(rice, 4.0, d(30), None, Some(8.0)).unwrap();
    s.move_batch(b, bag, 1.0).unwrap();
    let mut v = s.batches(Some(rice)).unwrap();
    v.sort_by(|x, y| x.qty.total_cmp(&y.qty));
    assert_eq!(
        (v[0].qty, v[0].location_id, v[0].price),
        (1.0, Some(bag), Some(2.0))
    );
    assert_eq!(
        (v[1].qty, v[1].location_id, v[1].price),
        (3.0, None, Some(6.0))
    );
    assert_eq!(v[0].expires_on, v[1].expires_on);
    assert!(s.move_batch(b, bag, 5.0).is_err());
    s.move_batch(b, bag, 3.0).unwrap();
    assert!(s
        .batches(Some(rice))
        .unwrap()
        .iter()
        .all(|x| x.location_id == Some(bag)));
}

/// A session outlives the server process, and the database holds only a hash
/// of its token.
#[test]
fn sessions_survive_a_restart() {
    let s = store();
    let token = vorrat::auth::Sessions::default().create(&s).unwrap();
    let after_restart = vorrat::auth::Sessions::default();
    assert!(after_restart.valid(&s, &token));
    assert!(!after_restart.valid(&s, "not-a-token"));
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("copy.db");
    s.backup_to(&copy).unwrap();
    let bytes = std::fs::read(&copy).unwrap();
    assert!(!bytes.windows(token.len()).any(|w| w == token.as_bytes()));
    after_restart.end(&s, &token);
    assert!(!after_restart.valid(&s, &token));
}
