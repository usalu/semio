//! 🧮️ The retained session equals the full evaluation after every single edit: a check unit that reads an entry its section does not declare keeps old rows and fails here.

use crate::{evaluate, Iso16757Units};
use semio_framework_value::{DslValue, FromValue, Number, ToValue};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_plugin_norm_compliance::incremental_evaluation::{owned, CancelToken, SharedEvaluation};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus};
use std::collections::BTreeSet;

include!("🧾️every-list.rs");

fn full(document: &Iso16757Snapshot) -> CheckReport {
    owned::<Iso16757Units>(document, evaluate(document))
}

/// 🕳️ The changed and blank values of one entry; a list and a record are emptied.
pub(crate) fn blanks(value: &DslValue) -> Vec<DslValue> {
    match value {
        DslValue::Bool(flag) => vec![DslValue::Bool(!flag)],
        DslValue::Number(Number::UInt(n)) => vec![DslValue::Number(Number::UInt(0)), DslValue::Number(Number::UInt(n + 1))],
        DslValue::Number(Number::Int(n)) => vec![DslValue::Number(Number::Int(0)), DslValue::Number(Number::Int(n + 1))],
        DslValue::Number(Number::Float(n)) => vec![DslValue::Number(Number::Float(0.0)), DslValue::Number(Number::Float(n + 1.0))],
        DslValue::String(text) => vec![DslValue::Null, DslValue::String(String::new()), DslValue::String(format!("{text}~"))],
        DslValue::Array(_) => vec![DslValue::Array(Vec::new())],
        DslValue::Object(_) => vec![DslValue::Null, DslValue::Object(Vec::new())],
        _ => Vec::new(),
    }
}

/// 📉️ Zero, negative and very large values of a number.
pub(crate) fn extremes(value: &DslValue) -> Vec<DslValue> {
    match value {
        DslValue::Number(_) => [0.0, -1.0, -50.0, 1e-9, 1e9, f64::MAX, f64::MIN].map(|n| DslValue::Number(Number::Float(n))).into_iter().chain([0, 1, 1_000_000_000].map(|n| DslValue::Number(Number::UInt(n)))).collect(),
        _ => Vec::new(),
    }
}

/// 🌿️ `value` with one entry replaced per result, each with its path; `variants` gives the replacements of an entry.
pub(crate) fn edits(value: &DslValue, path: &str, variants: fn(&DslValue) -> Vec<DslValue>, out: &mut Vec<(String, DslValue)>) {
    out.extend(variants(value).into_iter().map(|blank| (path.to_owned(), blank)));
    match value {
        DslValue::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                let mut inner = Vec::new();
                edits(item, &format!("{path}.{index}"), variants, &mut inner);
                out.extend(inner.into_iter().map(|(at, changed)| (at, DslValue::Array(items.iter().enumerate().map(|(other, kept)| if other == index { changed.clone() } else { kept.clone() }).collect()))));
            }
        }
        DslValue::Object(entries) => {
            for (key, entry) in entries {
                let mut inner = Vec::new();
                edits(entry, &format!("{path}.{key}"), variants, &mut inner);
                out.extend(inner.into_iter().map(|(at, changed)| (at, DslValue::Object(entries.iter().map(|(other, kept)| (other.clone(), if other == key { changed.clone() } else { kept.clone() })).collect()))));
            }
        }
        _ => {}
    }
}

/// 🕳️ The paths of the lists without an entry.
fn empty_lists(value: &DslValue, path: &str, out: &mut Vec<String>) {
    match value {
        DslValue::Array(items) if items.is_empty() => out.push(path.to_owned()),
        DslValue::Object(entries) if entries.is_empty() => out.push(path.to_owned()),
        DslValue::Array(items) => items.iter().enumerate().for_each(|(index, item)| empty_lists(item, &format!("{path}.{index}"), out)),
        DslValue::Object(entries) => entries.iter().for_each(|(key, entry)| empty_lists(entry, &format!("{path}.{key}"), out)),
        _ => {}
    }
}

/// 🏷️ A path without its row numbers and ids of objects, so the rows of one list count as one.
fn field(path: &str) -> String {
    path.split('.').map(|part| if part.parse::<usize>().is_ok() { "*" } else { part }).collect::<Vec<_>>().join(".")
}

#[test]
fn a_descriptive_object_without_uri_fails_in_the_retained_session_too() {
    let mut document = every_list();
    let session = SharedEvaluation::<Iso16757Units>::new(document.clone());
    let row = |report: &CheckReport| report.checks.iter().find(|check| check.id == "iso16757.4.media.media-manual").expect("media row").clone();
    let before = session.report_for(&document, &CancelToken::never());
    assert_ne!(row(&before).status, CheckStatus::Fail);
    document.catalogue.descriptive_objects[0].uri.clear();
    let after = session.report_for(&document, &CancelToken::never());
    assert_eq!(row(&after).status, CheckStatus::Fail);
    assert_eq!(row(&after).subject.path, "catalogue.descriptiveObjects[id=media-manual].uri");
    assert_eq!(*after, full(&document));
    document.catalogue.descriptive_objects.clear();
    assert_eq!(*session.report_for(&document, &CancelToken::never()), full(&document));
}

#[test]
fn the_retained_session_follows_every_changed_or_blanked_entry() {
    let base = every_list();
    let value = base.to_value();
    let (mut filled, mut changes) = (Vec::new(), Vec::new());
    empty_lists(&value, "$", &mut filled);
    let named: BTreeSet<_> = filled.iter().map(|path| field(path)).collect();
    let covered: BTreeSet<_> = {
        edits(&value, "$", blanks, &mut changes);
        changes.iter().map(|(path, _)| field(path)).collect()
    };
    let missed: Vec<_> = named.iter().filter(|path| !covered.iter().any(|known| known.starts_with(&format!("{path}.")))).collect();
    assert!(missed.is_empty(), "no row stands in {missed:?}");
    let session = SharedEvaluation::<Iso16757Units>::new(base.clone());
    let (mut read, mut stale) = (0, BTreeSet::new());
    for (path, changed) in changes {
        let Ok(document) = Iso16757Snapshot::from_value(changed) else { continue };
        read += 1;
        if *session.report_for(&document, &CancelToken::never()) != full(&document) {
            stale.insert(path);
        }
    }
    assert!(read > 300, "only {read} edits are documents");
    assert!(stale.is_empty(), "the session keeps old rows after an edit of {stale:?}");
}

#[test]
fn no_extreme_number_gives_a_negative_or_infinite_utilisation() {
    let mut changes = Vec::new();
    edits(&every_list().to_value(), "$", extremes, &mut changes);
    let (mut read, mut faults) = (0, BTreeSet::new());
    for (path, changed) in changes {
        let Ok(document) = Iso16757Snapshot::from_value(changed) else { continue };
        read += 1;
        for check in evaluate(&document).checks {
            let sound = |value: f64| value.is_finite() && value >= 0.0;
            if !sound(check.utilization) || check.stations.iter().any(|station| !sound(station.utilization)) || (check.status == CheckStatus::Pass && (check.computed.value < 0.0 || check.limit.value < 0.0)) {
                faults.insert(format!("{path}: {} {:?} {} of {}, {}", check.id, check.status, check.computed.value, check.limit.value, check.utilization));
            }
        }
    }
    assert!(read > 100, "only {read} edits are documents");
    assert!(faults.is_empty(), "{faults:#?}");
}
