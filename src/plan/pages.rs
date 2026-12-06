//! The plan page, its printable checklist and the power-cut view.

use askama::Template;
use axum::extract::{Form, Path, Query, State};
use axum::response::{Html, Response};
use serde::Deserialize;

use crate::i18n::{tr, trf, trn};
use crate::plan::rules;
use crate::plan::rules::{Coverage, Plan};
use crate::stock::pages::BatchRow;
use crate::stock::queries::{CATEGORIES, CURRENCIES, UNITS};
use crate::stock::rules::fmt_qty;
use crate::web::form::{opt_f64, opt_i64};
use crate::web::respond::{done, render, Flash, Res};
use crate::web::view::{bar_class, day_cells, filters, hdate, pct};
use crate::web::St;
use crate::{db, stock};

/// A plan target as the plan page shows it.
///
/// - `cells`: one square per planned day, filled for the days it lasts; empty for targets that are not counted in days.
pub struct PlanLine {
    pub id: i64,
    pub label: String,
    pub category: String,
    pub mode: String,
    pub unit: String,
    pub amount: String,
    pub progress: String,
    pub pct: u32,
    pub contributors: String,
    pub status: &'static str,
    pub status_text: String,
    pub cells: Vec<bool>,
}

impl From<&Coverage> for PlanLine {
    fn from(c: &Coverage) -> Self {
        let mut progress = format!(
            "{} / {} {}",
            fmt_qty(c.have),
            fmt_qty(c.need),
            crate::i18n::tr_unit(c.need, &c.target.unit)
        );
        if let Some(d) = c.days {
            progress += &format!(" · {} {}", fmt_qty(d), tr("days"));
        }
        if let Some(d) = c.no_cook_days {
            progress += &format!(" · {}", trf("{0} days without cooking", &[&fmt_qty(d)]));
        }
        let contributors = if c.items.is_empty() {
            format!(
                "{} \"{}\"",
                tr("Nothing yet in category"),
                tr(&c.target.category)
            )
        } else {
            c.items
                .iter()
                .map(|x| format!("{} ({} {})", x.name, fmt_qty(x.amount), tr(&c.target.unit)))
                .collect::<Vec<_>>()
                .join(", ")
        };
        Self {
            id: c.target.id,
            label: c.target.label.clone(),
            category: c.target.category.clone(),
            mode: c.target.mode.clone(),
            unit: c.target.unit.clone(),
            amount: fmt_qty(c.target.amount),
            progress,
            pct: pct(c.ratio),
            contributors,
            status: match bar_class(c.ratio) {
                _ if c.missing <= 0.0 => "ok",
                "crit" => "crit",
                _ => "warn",
            },
            status_text: if c.missing <= 0.0 {
                tr("Covered")
            } else {
                format!(
                    "{} {} {}",
                    tr("Missing"),
                    fmt_qty(c.missing),
                    crate::i18n::tr_unit(c.missing, &c.target.unit)
                )
            },
            cells: Vec::new(),
        }
    }
}

/// Days the weakest essential lasts, at most the days planned for: the big
/// number on Home and Plan.
pub(crate) fn ready_days(plan: &Plan) -> Option<String> {
    plan.weakest_days
        .map(|w| fmt_qty(w.clamp(0.0, plan.days as f64).floor()))
}

/// The first three targets not yet covered, then "+2 more". Labels contain
/// commas, so the template joins them with "; ".
pub(crate) fn gap_labels(plan: &Plan) -> Vec<String> {
    let g: Vec<String> = plan.gaps().map(|c| tr(&c.target.label)).collect();
    if g.len() > 3 {
        vec![format!(
            "{}; +{} {}",
            g[..3].join("; "),
            g.len() - 3,
            tr("more")
        )]
    } else {
        g
    }
}

/// The plan lines with day squares, the least covered first, so the line
/// that sets the big number comes right below it.
fn weakest_first(plan: &Plan) -> Vec<PlanLine> {
    let mut lines: Vec<(f64, PlanLine)> = plan
        .lines
        .iter()
        .map(|c| {
            let mut l = PlanLine::from(c);
            l.cells = day_cells(c.days, plan.days);
            (c.ratio, l)
        })
        .collect();
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    lines.into_iter().map(|(_, l)| l).collect()
}

/// The plan page.
///
/// - `first_aid`: (have, of) for the first-aid kit; `essentials` and `documents` likewise.
/// - `country`: the chosen country's name, translated.
/// - `washing`, `cash`: a target for washing water or cash exists, so the offer to add one is hidden.
/// - `currency`: preselected for the cash offer: the chosen country's, or the euro.
#[derive(Template)]
#[template(path = "plan/plan.html")]
struct PlanT {
    msg: Option<String>,
    tab: &'static str,
    undo: Option<String>,
    people: i64,
    pets: i64,
    days: i64,
    plan_pct: u32,
    plan_bar: &'static str,
    ready_days: Option<String>,
    ready_of: String,
    ready_cells: Vec<bool>,
    gaps: Vec<String>,
    lines: Vec<PlanLine>,
    has_gaps: bool,
    categories: &'static [&'static str],
    units: &'static [&'static str],
    presets: &'static [(i64, &'static str)],
    modes: &'static [(&'static str, &'static str)],
    medicine_days: Option<String>,
    suggestions: Vec<SuggestRow>,
    first_aid: (usize, usize),
    essentials: (usize, usize),
    documents: (usize, usize),
    country: Option<String>,
    washing: bool,
    cash: bool,
    currencies: &'static [&'static str],
    currency: &'static str,
    review: Review,
}

/// The twice-yearly kit check as the plan page shows it.
///
/// - `last`: the date of the last check, if there was one.
/// - `due`: "due in 40 days" or "overdue by 3 days".
/// - `overdue`: the check is due now.
struct Review {
    last: Option<String>,
    due: String,
    overdue: bool,
}

/// A suggestion as the plan page shows it.
///
/// - `who`: the people and pets it is for.
struct SuggestRow {
    key: &'static str,
    label: &'static str,
    who: String,
    named_by: String,
    candidates: Vec<(i64, String)>,
}

/// How a target scales, with the text the plan page shows for it.
const MODE_LABELS: &[(&str, &str)] = &[
    ("per_person_day", "per person per day"),
    ("per_person", "per person"),
    ("per_pet_day", "per pet per day"),
    ("per_pet", "per pet"),
    ("per_adult", "per adult"),
    ("per_child", "per child"),
    ("fixed", "fixed total"),
];

pub(super) async fn plan_page(State(s): St, Query(f): Query<Flash>) -> Res<Html<String>> {
    use crate::essentials::rules as es;
    let snap = s.store.snapshot(db::today())?;
    let plan = s.store.plan_for(&snap)?;
    let count = |list| {
        let c = es::checklist(list, &snap, plan.people);
        (c.iter().filter(|x| x.ok()).count(), c.len())
    };
    let has_gaps = plan.gaps().next().is_some();
    let washing = plan
        .lines
        .iter()
        .any(|c| c.target.category == "washing water");
    let cash = plan.lines.iter().any(|c| c.target.category == "cash");
    let country = s
        .store
        .setting("country")?
        .and_then(|c| crate::country::rules::find(&c));
    let today = db::today();
    let review_in = rules::review_in(s.store.review_since(today)?, today);
    let review = Review {
        last: s.store.setting("reviewed_on")?,
        due: if review_in > 0 {
            trf("Next check in {0} days", &[&review_in])
        } else {
            tr("The kit check is due")
        },
        overdue: review_in <= 0,
    };
    render(PlanT {
        review,
        msg: f.msg,
        tab: "plan",
        undo: None,
        people: plan.people,
        pets: plan.pets,
        days: plan.days,
        plan_pct: pct(plan.ratio),
        plan_bar: bar_class(plan.ratio),
        ready_days: ready_days(&plan),
        ready_of: trf("of {0} days", &[&plan.days]),
        ready_cells: day_cells(plan.weakest_days, plan.days),
        gaps: gap_labels(&plan),
        has_gaps,
        washing,
        lines: weakest_first(&plan),
        categories: CATEGORIES,
        units: UNITS,
        presets: PLAN_PRESETS,
        modes: MODE_LABELS,
        medicine_days: plan.medicine_days.map(fmt_qty),
        first_aid: count(es::FIRST_AID),
        essentials: count(es::ESSENTIALS),
        documents: count(es::DOCUMENTS),
        country: country.map(|c| tr(c.name)),
        cash,
        currencies: CURRENCIES,
        currency: country.and_then(|c| c.cash.first()).map_or("EUR", |c| c.2),
        suggestions: es::suggestions(
            &s.store.members()?,
            &snap,
            &s.store.dismissed(&db::today().to_string())?,
        )
        .into_iter()
        .map(|g| SuggestRow {
            key: g.state.check.key,
            label: g.state.check.label,
            who: g.who.join(", "),
            named_by: g.state.check.named_by.join(", "),
            candidates: snap
                .items
                .iter()
                .filter(|i| {
                    i.preset.is_none() && i.category.as_deref() == Some(g.state.check.category)
                })
                .map(|i| (i.id, i.name.clone()))
                .collect(),
        })
        .collect(),
    })
}

#[derive(Template)]
#[template(path = "plan/plan_print.html")]
struct PlanPrintT {
    msg: Option<String>,
    tab: &'static str,
    undo: Option<String>,
    head: String,
    days: String,
    today: String,
    pct: u32,
    weakest: Option<String>,
    lines: Vec<PrintLine>,
    extras: &'static [&'static str],
    soon: Vec<PrintBatch>,
}

struct PrintLine {
    label: String,
    need: String,
    have: String,
    missing: String,
    covered: bool,
}

struct PrintBatch {
    name: String,
    qty: String,
    when: String,
}

/// Things every European civil-protection list mentions that aren't stock you
/// count by category.
const PRINT_EXTRAS: &[&str] = &[
    "Torch and spare batteries",
    "Battery or wind-up radio",
    "First-aid kit",
    "Personal medicines",
    "Copies of documents, in a waterproof bag",
    "Some cash in small notes",
    "Charged power bank",
    "Candles, matches, lighter",
    "Hygiene items and toilet paper",
    "Warm blankets or sleeping bags",
];

pub(super) async fn plan_print(State(s): St) -> Res<Html<String>> {
    let today = db::today();
    let plan = s.store.plan(today)?;
    let unit = |v: f64, u: &str| format!("{} {}", fmt_qty(v), crate::i18n::tr_unit(v, u));
    let soon = stock::rules::expiring(s.store.batches(None)?, today, plan.days)
        .into_iter()
        .filter(|b| b.days_left.is_some_and(|d| d >= 0))
        .map(|b| PrintBatch {
            qty: unit(b.batch.qty, &b.batch.unit),
            when: hdate(b.batch.expires_on.as_deref()),
            name: b.batch.item_name,
        })
        .collect();
    render(PlanPrintT {
        msg: None,
        tab: "plan",
        undo: None,
        head: trf(
            "{0}, {1}.",
            &[
                &trn(plan.people, "1 person", "{0} people"),
                &trn(plan.days, "1 day", "{0} days"),
            ],
        ),
        days: trn(plan.days, "1 day", "{0} days"),
        today: hdate(Some(&today.to_string())),
        pct: pct(plan.ratio),
        weakest: plan.weakest_days.map(|w| {
            if w == 1.0 {
                tr("1 day")
            } else {
                trf("{0} days", &[&fmt_qty(w)])
            }
        }),
        lines: plan
            .lines
            .iter()
            .map(|c| PrintLine {
                label: c.target.label.clone(),
                need: unit(c.need, &c.target.unit),
                have: unit(c.have, &c.target.unit),
                missing: if c.missing > 0.0 {
                    unit(c.missing, &c.target.unit)
                } else {
                    String::new()
                },
                covered: c.missing <= 0.0,
            })
            .collect(),
        extras: PRINT_EXTRAS,
        soon,
    })
}

/// Days of self-sufficiency that public bodies in Europe recommend. Only the
/// length: quantities stay with the household's own targets.
pub(crate) const PLAN_PRESETS: &[(i64, &str)] = &[
    (3, "72 hours (EU)"),
    (7, "1 week (Sweden, Switzerland)"),
    (10, "10 days (Germany, BBK)"),
];

#[derive(Deserialize)]
pub(super) struct PlanSettings {
    days: Option<String>,
}

/// The number of days. Who the plan is for comes from the household page.
pub(super) async fn plan_settings(State(s): St, Form(f): Form<PlanSettings>) -> Response {
    done(
        "/plan",
        (|| {
            let days = opt_i64(&f.days)
                .filter(|d| (1..=365).contains(d))
                .ok_or_else(|| anyhow::anyhow!("days must be 1 to 365"))?;
            s.store.set_setting("days", &days.to_string())?;
            Ok(format!("Plan: {days} days"))
        })(),
    )
}

#[derive(Deserialize)]
pub(super) struct TargetForm {
    label: String,
    category: String,
    mode: String,
    amount: Option<String>,
    unit: String,
    delete: Option<String>,
}

pub(super) async fn add_target(State(s): St, Form(f): Form<TargetForm>) -> Response {
    done(
        "/plan",
        (|| {
            let amount = opt_f64(&f.amount)?.unwrap_or(0.0);
            s.store
                .add_target(&f.label, &f.category, &f.mode, amount, &f.unit)?;
            Ok("Target added".into())
        })(),
    )
}

pub(super) async fn edit_target(
    State(s): St,
    Path(id): Path<i64>,
    Form(f): Form<TargetForm>,
) -> Response {
    done(
        "/plan",
        (|| {
            if f.delete.is_some() {
                s.store.delete_target(id)?;
                return Ok("Target removed".into());
            }
            let amount = opt_f64(&f.amount)?.unwrap_or(0.0);
            s.store
                .update_target(id, &f.label, &f.category, &f.mode, amount, &f.unit)?;
            Ok("Target saved".into())
        })(),
    )
}

/// Records today as the day the kit was checked.
pub(super) async fn reviewed(State(s): St) -> Response {
    done(
        "/plan",
        s.store
            .set_setting("reviewed_on", &db::today().to_string())
            .map(|_| "Saved".into()),
    )
}

#[derive(Deserialize)]
pub(super) struct CashForm {
    adult: Option<String>,
    child: Option<String>,
    currency: String,
}

/// Adds a cash target per adult, and one per child when an amount is given.
pub(super) async fn add_cash(State(s): St, Form(f): Form<CashForm>) -> Response {
    done(
        "/plan",
        (|| {
            if !CURRENCIES.contains(&f.currency.as_str()) {
                anyhow::bail!("unknown currency");
            }
            let adult = opt_f64(&f.adult)?
                .ok_or_else(|| anyhow::anyhow!("amount per adult is required"))?;
            s.store.add_target(
                rules::cash_label("per_adult"),
                "cash",
                "per_adult",
                adult,
                &f.currency,
            )?;
            if let Some(child) = opt_f64(&f.child)?.filter(|c| *c > 0.0) {
                s.store.add_target(
                    rules::cash_label("per_child"),
                    "cash",
                    "per_child",
                    child,
                    &f.currency,
                )?;
            }
            Ok("Target added".into())
        })(),
    )
}

pub(super) async fn plan_to_shopping(State(s): St) -> Response {
    done(
        "/shopping",
        (|| {
            let plan = s.store.plan(db::today())?;
            let mut n = 0;
            for c in plan.gaps() {
                if s.store
                    .add_shopping(&c.target.label, None, Some(c.missing))?
                    .1
                {
                    n += 1;
                }
            }
            Ok(format!("{n} gaps added"))
        })(),
    )
}

#[derive(Template)]
#[template(path = "plan/power_cut.html")]
struct PowerCutT {
    msg: Option<String>,
    tab: &'static str,
    undo: Option<String>,
    fridge: Vec<BatchRow>,
    freezer: Vec<BatchRow>,
    no_cook: Vec<BatchRow>,
    water_days: Option<String>,
    people: i64,
}

pub(super) async fn power_cut_page(State(s): St, Query(f): Query<Flash>) -> Res<Html<String>> {
    let today = db::today();
    let no_cook = s
        .store
        .all_items()?
        .into_iter()
        .filter(|i| i.no_cook)
        .map(|i| i.id)
        .collect();
    let pc = rules::power_cut(
        &s.store.locations()?,
        s.store.batches(None)?,
        &no_cook,
        today,
    );
    let plan = s.store.plan(today)?;
    let water_days = plan
        .lines
        .iter()
        .find(|c| c.target.category == "water")
        .and_then(|c| c.days)
        .map(fmt_qty);
    render(PowerCutT {
        msg: f.msg,
        tab: "plan",
        undo: f.undo,
        fridge: pc.fridge.iter().map(BatchRow::from).collect(),
        freezer: pc.freezer.iter().map(BatchRow::from).collect(),
        no_cook: pc.no_cook.iter().map(BatchRow::from).collect(),
        water_days,
        people: plan.people,
    })
}
