//! 🩹️ Every remedy button does what it says: an applicable remedy names an existing field of the right type, and writing its value helps the check, alone or as the last of the buttons that a check with several wrong entries needs; everything else is advice without a button.

use crate::evaluate;
use crate::unit_reads::{blanks, edits, every_list, extremes};
use semio_framework_value::{DslValue, FromValue, Number, ToValue};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_plugin_norm_compliance::{CheckResult, CheckStatus, Remedy, RemedyBound};
use std::collections::BTreeMap;

/// 🧭️ The parts of a path: `.field`, `[index]` and `[id=…]`.
fn parts(path: &str) -> Vec<&str> {
    path.split(['.', '[']).map(|part| part.trim_end_matches(']')).filter(|part| !part.is_empty()).collect()
}

fn place<'v>(value: &'v mut DslValue, path: &str) -> Option<&'v mut DslValue> {
    parts(path).into_iter().try_fold(value, |value, part| match value {
        DslValue::Object(entries) => entries.iter_mut().find(|(key, _)| key == part).map(|(_, entry)| entry),
        DslValue::Array(items) => match part.strip_prefix("id=") {
            Some(id) => items.iter_mut().find(|item| item.get("id").and_then(DslValue::as_str) == Some(id)),
            None => items.get_mut(part.parse::<usize>().ok()?),
        },
        _ => None,
    })
}

/// ✍️ The value a remedy writes over `current`, or why it cannot.
fn written(remedy: &Remedy, current: &DslValue, option: Option<&String>) -> Result<DslValue, &'static str> {
    let number = |value: f64| match current {
        DslValue::Number(Number::UInt(_)) if value >= 0.0 && value.fract() == 0.0 => Ok(DslValue::Number(Number::UInt(value as u64))),
        DslValue::Number(Number::Int(_)) if value.fract() == 0.0 => Ok(DslValue::Number(Number::Int(value as i64))),
        DslValue::Number(Number::Float(_)) if value.is_finite() => Ok(DslValue::Number(Number::Float(value))),
        DslValue::Bool(_) => Ok(DslValue::Bool(value >= 0.5)),
        _ => Err("a number does not fit the field"),
    };
    match (option, current) {
        (Some(option), DslValue::Number(_)) => option.parse().map_err(|_| "an option is no number").and_then(number),
        (Some(option), DslValue::String(_) | DslValue::Null) => Ok(DslValue::String(option.clone())),
        (Some(_), _) => Err("an option does not fit the field"),
        (None, _) => number(remedy.field_number(match current { DslValue::Number(number) => Some(number.as_f64()), _ => None })),
    }
}

/// ⚖️ How bad the check `id` stands in the document `tree`: nothing once its row is gone, no answer for a tree that is no document.
fn standing(tree: &DslValue, id: &str) -> Option<Option<(u8, f64)>> {
    let document = Iso16757Snapshot::from_value(tree.clone()).ok()?;
    Some(evaluate(&document).checks.iter().find(|row| row.id == id).map(|row| (u8::from(row.status == CheckStatus::Fail) * 2 + u8::from(row.status == CheckStatus::UnverifiedBasis), row.utilization)))
}

fn is_button(remedy: &Remedy) -> bool {
    remedy.applicable && (remedy.bound != RemedyBound::OneOf || !remedy.options.is_empty())
}

/// 🖱️ `document` after the button of `remedy` with `option`.
fn pressed(document: &DslValue, remedy: &Remedy, option: Option<&String>) -> Result<DslValue, String> {
    let mut tree = document.clone();
    let path = &remedy.target.path;
    let field = place(&mut tree, path).ok_or_else(|| format!("no field {path}"))?;
    *field = written(remedy, field, option).map_err(|fault| format!("{fault} {path}"))?;
    Ok(tree)
}

/// ⚖️ What is wrong with the buttons of one check, option by option.
fn faults(document: &DslValue, check: &CheckResult) -> Vec<String> {
    let mut faults = Vec::new();
    for remedy in &check.remedies {
        let advice = remedy.bound == RemedyBound::OneOf && remedy.options.is_empty();
        if remedy.applicable == advice {
            faults.push(if advice { "a button without an option" } else { "an advice with a value" }.to_owned());
        }
        if !is_button(remedy) { continue; }
        let options: Vec<Option<&String>> = if remedy.bound == RemedyBound::OneOf { remedy.options.iter().take(3).map(Some).collect() } else { vec![None] };
        for option in options {
            let tree = match pressed(document, remedy, option) {
                Ok(tree) => tree,
                Err(fault) => { faults.push(fault); break }
            };
            let Some(alone) = standing(&tree, &check.id) else { faults.push(format!("no document after {option:?} in {}", remedy.target.path)); break };
            if alone < standing(document, &check.id).expect("document") { continue; }
            let others = check.remedies.iter().filter(|other| is_button(other) && other.target.path != remedy.target.path);
            let rest = others.fold(document.clone(), |tree, other| pressed(&tree, other, other.options.first()).unwrap_or(tree));
            let last = pressed(&rest, remedy, option).ok().and_then(|tree| standing(&tree, &check.id));
            if standing(&rest, &check.id).zip(last).is_none_or(|(before, after)| after >= before) {
                faults.push(format!("{option:?} in {} does not help", remedy.target.path));
            }
        }
    }
    faults
}

#[test]
fn every_remedy_button_helps_its_check() {
    let mut documents = vec![("broken".to_owned(), Iso16757Snapshot::broken_fixture().to_value())];
    edits(&every_list().to_value(), "$", |value| blanks(value).into_iter().chain(extremes(value)).collect(), &mut documents);
    let mut found = BTreeMap::new();
    for (edit, tree) in documents {
        let Ok(document) = Iso16757Snapshot::from_value(tree) else { continue };
        let tree = document.to_value();
        for check in evaluate(&document).checks.iter().filter(|check| !check.remedies.is_empty()) {
            let kind = check.id.split('.').take(5).collect::<Vec<_>>().join(".");
            if found.contains_key(&kind) { continue; }
            if let Some(fault) = faults(&tree, check).into_iter().next() {
                found.insert(kind, format!("{} after {edit}: {fault}", check.id));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}
