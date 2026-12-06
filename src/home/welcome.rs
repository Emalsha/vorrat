//! The first-time setup: who lives here, which country's guide to follow and
//! how many days to plan for, then a short tour of what to do next. It shows
//! on the home page until it is finished or skipped, and only while nothing is
//! in stock, so households that already use Vorrat never see it.

use askama::Template;
use axum::extract::{Form, Query, State};
use axum::response::{Html, IntoResponse, Redirect, Response};
use serde::Deserialize;

use crate::country::rules::{find, Status, COUNTRIES};
use crate::db::Store;
use crate::i18n::{tr, trf, trn};
use crate::plan::pages::PLAN_PRESETS;
use crate::web::form::opt_i64;
use crate::web::respond::{back, not_saved, render, Flash, Res};
use crate::web::view::filters;
use crate::web::St;

/// The setting that records the setup as finished or skipped.
const DONE_KEY: &str = "welcome";

/// The most people or pets of one kind the setup takes; the household page
/// takes more.
const MAX_EACH: i64 = 20;

/// Whether the home page should show the setup instead.
pub(super) fn first_run(store: &Store) -> anyhow::Result<bool> {
    Ok(store.setting(DONE_KEY)?.is_none() && store.all_items()?.is_empty())
}

/// Step one: who lives here, and the country.
///
/// - `counts`: (field name, label, value) for adults, children, dogs, cats and other pets.
#[derive(Template)]
#[template(path = "home/welcome.html")]
pub(super) struct HouseholdT {
    msg: Option<String>,
    tab: &'static str,
    undo: Option<String>,
    counts: Vec<(&'static str, &'static str, i64)>,
    countries: Vec<(&'static str, String)>,
    country: String,
}

/// The household as counts per setup field.
fn counts(store: &Store) -> anyhow::Result<Vec<(&'static str, &'static str, i64)>> {
    let m = store.members()?;
    let n = |kind: &str, types: &[&str]| {
        m.iter()
            .filter(|x| x.kind == kind && types.contains(&x.r#type.as_str()))
            .count() as i64
    };
    Ok(vec![
        ("adults", "Adults", n("person", &["adult", "older adult"])),
        (
            "children",
            "Children",
            n("person", &["baby", "child", "teen"]),
        ),
        ("dogs", "Dogs", n("pet", &["dog"])),
        ("cats", "Cats", n("pet", &["cat"])),
        (
            "pets",
            "Other pets",
            n("pet", &["small animal", "bird", "other pet"]),
        ),
    ])
}

/// The setup's first step, also what the home page shows on a first run.
pub(super) fn household_view(store: &Store, msg: Option<String>) -> Res<Html<String>> {
    let mut countries: Vec<(&'static str, String)> =
        COUNTRIES.iter().map(|c| (c.code, tr(c.name))).collect();
    countries.sort_by(|a, b| (a.0 != "EU", &a.1).cmp(&(b.0 != "EU", &b.1)));
    render(HouseholdT {
        msg,
        tab: "home",
        undo: None,
        counts: counts(store)?,
        countries,
        country: store.setting("country")?.unwrap_or_default(),
    })
}

pub(super) async fn household_page(State(s): St, Query(f): Query<Flash>) -> Res<Html<String>> {
    household_view(&s.store, f.msg)
}

#[derive(Deserialize)]
pub(super) struct HouseholdForm {
    adults: Option<String>,
    children: Option<String>,
    dogs: Option<String>,
    cats: Option<String>,
    pets: Option<String>,
    country: Option<String>,
}

/// Saves who lives here and the country. The household is only rebuilt when
/// the counts changed, so names and needs typed in earlier stay.
pub(super) async fn household(State(s): St, Form(f): Form<HouseholdForm>) -> Response {
    let r = (|| -> anyhow::Result<()> {
        let get = |v: &Option<String>| -> anyhow::Result<i64> {
            match v.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
                None => Ok(0),
                Some(_) => opt_i64(v)
                    .filter(|n| (0..=MAX_EACH).contains(n))
                    .ok_or_else(|| anyhow::anyhow!("each number must be 0 to 20")),
            }
        };
        let want = [
            get(&f.adults)?,
            get(&f.children)?,
            get(&f.dogs)?,
            get(&f.cats)?,
            get(&f.pets)?,
        ];
        if want[0] + want[1] == 0 {
            anyhow::bail!("the household needs at least one person");
        }
        let now: Vec<i64> = counts(&s.store)?.iter().map(|c| c.2).collect();
        if now != want {
            for m in s.store.members()? {
                s.store.delete_member(m.id)?;
            }
            let kinds = [
                ("person", "adult"),
                ("person", "child"),
                ("pet", "dog"),
                ("pet", "cat"),
                ("pet", "other pet"),
            ];
            for ((kind, r#type), n) in kinds.iter().zip(want) {
                for _ in 0..n {
                    s.store.add_member(kind, r#type, "", &[])?;
                }
            }
        }
        let code = f.country.as_deref().unwrap_or("").trim();
        if code.is_empty() {
            s.store.set_setting("country", "")?;
        } else {
            let c = find(code).ok_or_else(|| anyhow::anyhow!("unknown country"))?;
            s.store.set_setting("country", c.code)?;
        }
        Ok(())
    })();
    match r {
        Ok(()) => Redirect::to("/welcome/length").into_response(),
        Err(e) => back("/welcome", not_saved(&e)),
    }
}

/// Step two: how many days to plan for.
///
/// - `choices`: (days, label) for each length a public body recommends.
/// - `days`: the length picked now; the country's when its guide gives one.
/// - `custom`: true when `days` is none of the choices.
/// - `intro`: what the chosen country's guide says, or the European range.
/// - `numbers`: true when the guide is verified, so its water and cash amounts can be used.
#[derive(Template)]
#[template(path = "home/welcome_length.html")]
pub(super) struct LengthT {
    msg: Option<String>,
    tab: &'static str,
    undo: Option<String>,
    choices: Vec<(i64, String)>,
    days: i64,
    custom: bool,
    intro: String,
    numbers: bool,
}

pub(super) async fn length_page(State(s): St, Query(f): Query<Flash>) -> Res<Html<String>> {
    let code = s.store.setting("country")?.unwrap_or_default();
    let c = find(&code);
    let verified = c.is_some_and(|c| c.status == Status::Verified);
    let rec = c.filter(|_| verified).and_then(|c| c.days);
    let days = rec.unwrap_or_else(|| s.store.setting_int("days", 3).max(1));
    render(LengthT {
        msg: f.msg,
        tab: "home",
        undo: None,
        choices: PLAN_PRESETS.iter().map(|(d, l)| (*d, tr(l))).collect(),
        days,
        custom: !PLAN_PRESETS.iter().any(|(d, _)| *d == days),
        intro: match (c, rec) {
            (Some(c), Some(d)) => trf(
                "The official guide for {0} recommends {1} days.",
                &[&tr(c.name), &d],
            ),
            (Some(c), None) if verified => trf(
                "The official guide for {0} gives no number of days.",
                &[&tr(c.name)],
            ),
            (Some(c), None) => trf(
                "Vorrat has not checked the guide for {0} yet, so it suggests no number of days.",
                &[&tr(c.name)],
            ),
            (None, _) => tr("Public bodies in Europe recommend between 3 and 10 days."),
        },
        numbers: verified,
    })
}

#[derive(Deserialize)]
pub(super) struct LengthForm {
    days: Option<String>,
    other: Option<String>,
    numbers: Option<String>,
}

/// Saves the plan length and, if asked, the country's water and cash amounts,
/// and marks the setup as finished.
pub(super) async fn length(State(s): St, Form(f): Form<LengthForm>) -> Response {
    let r = (|| -> anyhow::Result<()> {
        let pick = match f.days.as_deref() {
            Some("other") => opt_i64(&f.other),
            _ => opt_i64(&f.days),
        };
        let days = pick
            .filter(|d| (1..=365).contains(d))
            .ok_or_else(|| anyhow::anyhow!("days must be 1 to 365"))?;
        s.store.set_setting("days", &days.to_string())?;
        if f.numbers.is_some() {
            let code = s.store.setting("country")?.unwrap_or_default();
            if let Some(c) = find(&code) {
                crate::country::use_numbers(&s.store, c, false)?;
            }
        }
        s.store.set_setting(DONE_KEY, "done")?;
        Ok(())
    })();
    match r {
        Ok(()) => Redirect::to("/welcome/done").into_response(),
        Err(e) => back("/welcome/length", not_saved(&e)),
    }
}

/// The last step: what to do next.
#[derive(Template)]
#[template(path = "home/welcome_done.html")]
pub(super) struct DoneT {
    msg: Option<String>,
    tab: &'static str,
    undo: Option<String>,
    summary: String,
}

pub(super) async fn done_page(State(s): St) -> Res<Html<String>> {
    let (people, pets) = s.store.household_counts()?;
    let days = s.store.setting_int("days", 3).max(1);
    let people_t = trn(people, "1 person", "{0} people");
    let days_t = trn(days, "1 day", "{0} days");
    let summary = if pets > 0 {
        trf(
            "Your plan: {0} and {1}, {2}.",
            &[&people_t, &trn(pets, "1 pet", "{0} pets"), &days_t],
        )
    } else {
        trf("Your plan: {0}, {1}.", &[&people_t, &days_t])
    };
    render(DoneT {
        msg: None,
        tab: "home",
        undo: None,
        summary,
    })
}

/// Skips the setup; the household, country and plan length stay as they are.
pub(super) async fn skip(State(s): St) -> Response {
    match s.store.set_setting(DONE_KEY, "skipped") {
        Ok(()) => Redirect::to("/").into_response(),
        Err(e) => back("/welcome", not_saved(&e)),
    }
}
