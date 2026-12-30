//! 🔕 Zero vectors: a 0 beside other actions is named and changes nothing, a member without any action stays open, and a thickness shown only for an assumed 0 °C stays open; the language-neutral cases in `🔣️.json` are the ones the outcome oracle replays.

use crate::check_full_steel_structure;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_artifact_norm_en1993_showcase::full_showcase;
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus};
use serde_json::Value;

const VECTORS: &str = include_str!("🔣️.json");

fn text<'a>(case: &'a Value, key: &str) -> &'a str {
    case[key].as_str().unwrap_or_else(|| panic!("{key} of {case}"))
}

fn cases(vectors: &Value, key: &str) -> Vec<Value> {
    let cases = vectors[key].as_array().expect("cases").clone();
    assert!(!cases.is_empty(), "{key}");
    cases
}

fn edited(base: &Value, case: &Value) -> CheckReport {
    let mut tree = base.clone();
    for edit in case["edits"].as_array().expect("edits") {
        let rows = tree[text(edit, "collection")].as_array_mut().expect("collection");
        if edit["remove"] == true {
            rows.retain(|row| row[text(edit, "key")] != edit["row"]);
            continue;
        }
        let row = rows.iter_mut().find(|row| row["id"] == edit["row"]).unwrap_or_else(|| panic!("row of {case}"));
        for (field, value) in edit["set"].as_object().expect("set") {
            match value.as_object() {
                Some(leaves) => leaves.iter().for_each(|(leaf, value)| row[field][leaf] = value.clone()),
                None => row[field] = value.clone(),
            }
        }
    }
    check_full_steel_structure(&serde_json::from_value::<En1993Snapshot>(tree).unwrap_or_else(|e| panic!("{case}: {e}")))
}

fn find<'a>(report: &'a CheckReport, case: &Value) -> &'a CheckResult {
    report.checks.iter().find(|c| c.id == text(case, "check")).unwrap_or_else(|| panic!("missing check of {case}"))
}

#[test]
fn a_zero_action_beside_others_is_named_in_the_checks_that_rest_on_it() {
    let vectors: Value = serde_json::from_str(VECTORS).expect("vectors");
    let base = serde_json::to_value(full_showcase()).expect("showcase");
    for case in cases(&vectors, "notes") {
        let report = edited(&base, &case);
        let checks: Vec<_> = report.checks.iter().filter(|c| c.id.starts_with(text(&case, "check")) && c.subject.path.contains(&format!("members[id={}]", text(&case, "member")))).collect();
        assert!(!checks.is_empty(), "{case}");
        for check in checks {
            let (en, de) = (text(&case, "en"), text(&case, "de"));
            assert!(check.explanation.en.contains(en) && check.explanation.de.contains(de), "{case}: {:?}", check.explanation);
            assert_eq!(check.explanation.en.contains("0 is taken as none"), !en.is_empty(), "{case}: {}", check.explanation.en);
            assert_eq!(check.explanation.de.contains("0 gilt als keine"), !de.is_empty(), "{case}: {}", check.explanation.de);
        }
    }
}

#[test]
fn a_member_without_any_action_stays_open_unless_its_tower_leg_carries_them() {
    let vectors: Value = serde_json::from_str(VECTORS).expect("vectors");
    let base = serde_json::to_value(full_showcase()).expect("showcase");
    for case in cases(&vectors, "unloaded") {
        let report = edited(&base, &case);
        let check = find(&report, &case);
        let open = text(&case, "status") == "unverifiedBasis";
        assert_eq!(check.status, if open { CheckStatus::UnverifiedBasis } else { CheckStatus::NotApplicable }, "{case}");
        assert_eq!(check.remedies.is_empty(), !open, "{case}");
        assert_eq!(check.explanation.en.contains("No action is entered") && check.explanation.de.contains("keine Einwirkung eingegeben"), open, "{case}");
    }
}

#[test]
fn a_thickness_shown_only_for_an_assumed_zero_temperature_stays_open() {
    let vectors: Value = serde_json::from_str(VECTORS).expect("vectors");
    let base = serde_json::to_value(full_showcase()).expect("showcase");
    for case in cases(&vectors, "temperature") {
        let report = edited(&base, &case);
        let check = find(&report, &case);
        let expected = case["utilisation"].as_f64().expect("utilisation");
        assert!((check.utilization - expected).abs() <= 1e-9 * expected, "{case}: {}", check.utilization);
        assert_eq!(check.status == CheckStatus::Fail, expected > 1.0, "{case}");
        let named = check.remedies.iter().any(|r| r.target.path.ends_with("].designTemperature"));
        assert_eq!(named, case["open"] == true, "{case}");
        assert!(!named || check.status == CheckStatus::UnverifiedBasis, "{case}");
    }
}

#[test]
fn a_plate_and_a_deck_never_ignore_an_entered_field() {
    let vectors: Value = serde_json::from_str(VECTORS).expect("vectors");
    let base = serde_json::to_value(full_showcase()).expect("showcase");
    for case in cases(&vectors, "fields") {
        let report = edited(&base, &case);
        let Some(status) = case["status"].as_str() else {
            assert!(report.checks.iter().all(|c| c.id != text(&case, "check")), "{case}");
            continue;
        };
        let check = find(&report, &case);
        assert_eq!(check.status, if status == "fail" { CheckStatus::Fail } else { CheckStatus::UnverifiedBasis }, "{case}");
        if let Some(expected) = case["utilisation"].as_f64() {
            assert!((check.utilization - expected).abs() <= 1e-9 * expected, "{case}: {}", check.utilization);
        }
        for field in case["named"].as_array().expect("named") {
            let leaf = format!("].{}", field.as_str().expect("field"));
            assert!(check.remedies.iter().any(|r| r.target.path.ends_with(&leaf)), "{case}: {leaf}");
        }
        assert_eq!(check.remedies.iter().any(|r| r.target.path.ends_with("].designTemperature")), case["named"].as_array().is_some_and(|n| n.iter().any(|f| f == "designTemperature")), "{case}");
        assert!(status != "fail" || !check.remedies.is_empty(), "{case}");
    }
}
