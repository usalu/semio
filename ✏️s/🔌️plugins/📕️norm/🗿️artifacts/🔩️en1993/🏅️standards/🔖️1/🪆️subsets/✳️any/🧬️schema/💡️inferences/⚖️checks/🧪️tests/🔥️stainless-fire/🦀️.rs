//! 🔥️ Stainless members in fire: the temperature is the higher of the entered and the calculated one, with the specific heat and emissivity of stainless steel; the expected values come from a separate Python calculation of EN 1993-1-2 4.2.5. See [EN 1993](https://eurocodes.jrc.ec.europa.eu/).

use crate::check_full_steel_structure;
use crate::clauses::fatigue_fire::{HeatedSteel, stainless_specific_heat};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_artifact_norm_en1993_showcase::full_showcase;
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, UnitId};
use serde_json::Value;

fn vectors() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("vectors")
}

fn number(case: &Value, key: &str) -> f64 {
    case[key].as_f64().unwrap_or_else(|| panic!("{key} of {case}"))
}

fn report_with(edit: impl FnOnce(&mut Value)) -> CheckReport {
    let mut tree = serde_json::to_value(full_showcase()).expect("showcase");
    edit(&mut tree);
    let document: En1993Snapshot = serde_json::from_value(tree).expect("document");
    check_full_steel_structure(&document)
}

fn row<'t>(tree: &'t mut Value, collection: &str, id: &str) -> &'t mut Value {
    tree[collection].as_array_mut().expect("rows").iter_mut().find(|row| row["id"] == id).expect("row")
}

fn check<'r>(report: &'r CheckReport, id: &str) -> &'r CheckResult {
    report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("{id} is missing"))
}

fn cites(check: &CheckResult, prefix: &str) -> bool {
    check.ndps().iter().any(|id| id.starts_with(prefix))
}

#[test]
fn the_specific_heat_of_stainless_steel_follows_its_formula() {
    let heat = stainless_specific_heat();
    for pair in vectors()["specificHeat"].as_array().expect("pairs") {
        let (theta, expected) = (pair[0].as_f64().expect("temperature"), pair[1].as_f64().expect("specific heat"));
        assert!((heat(theta) - expected).abs() < 0.01, "{theta} °C: {}", heat(theta));
    }
    assert_eq!((HeatedSteel::Carbon.emissivity(), HeatedSteel::Stainless.emissivity()), (0.7, 0.4));
}

#[test]
fn a_stainless_member_is_checked_at_the_higher_of_the_entered_and_the_calculated_temperature() {
    for case in vectors()["cases"].as_array().expect("cases") {
        let report = report_with(|tree| {
            let fire = row(tree, "fireExposures", "fire-ss");
            for key in ["designTemperature", "protectionThickness", "rating", "mu0"] {
                fire[key] = case[key].clone();
            }
        });
        let found = check(&report, "en1993.1-4.fire.fire-ss");
        assert!((found.limit.value - number(case, "k02")).abs() < 1e-3, "{case}: {}", found.limit.value);
        let expected = if case["status"] == "fail" { CheckStatus::Fail } else { CheckStatus::UnverifiedBasis };
        assert_eq!(found.status, expected, "{case}");
        assert!(found.explanation.en.contains("calculated by 4.2.5") && found.explanation.de.contains("berechnet nach 4.2.5"), "{case}");
        let steel = check(&report, "en1993.1-2.theta.fire-ss");
        let theta = UnitId::Celsius.from_si(steel.limit.value);
        assert!((theta - number(case, "temperature")).abs() < 0.5, "{case}: {theta} °C");
        for family in [found, steel] {
            assert!(cites(family, "ndp.en1993.1-2.stainless-fire.specific-heat.") && !cites(family, "ndp.en1993.1-2.3.4.1.2."), "{case}: {}", family.id);
        }
        let carbon = check(&report, "en1993.1-2.theta.fire-1");
        assert!(cites(carbon, "ndp.en1993.1-2.3.4.1.2.") && !cites(carbon, "ndp.en1993.1-2.stainless-fire."), "{case}");
    }
}

#[test]
fn a_stainless_grade_without_reduction_factors_stays_open_in_fire() {
    let report = report_with(|tree| row(tree, "materials", "mat-1-4301")["grade"] = "1.4462".into());
    let found = check(&report, "en1993.1-4.fire.fire-ss");
    assert_eq!(found.status, CheckStatus::UnverifiedBasis);
    assert!(found.explanation.en.contains("1.4462") && found.explanation.de.contains("nicht nachgewiesen"));
    assert_eq!(found.remedies[0].target.path, "materials[id=mat-1-4301].grade");
}
