//! 🌡️ Temperatures of report rows: the quantity is held in kelvin, the utilisation is a ratio of °C, both texts name the same temperature in °C, and a remedy writes the °C a document field stores; the expected values come from a separate Python calculation of EN 1993-1-2 4.2.4 and 4.2.5. See [EN 1993](https://eurocodes.jrc.ec.europa.eu/).

use crate::check_full_steel_structure;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_artifact_norm_en1993_showcase::full_showcase;
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, QuantityKind, UnitId};
use serde_json::Value;

fn vectors() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("vectors")
}

fn number(case: &Value, key: &str) -> f64 {
    case[key].as_f64().unwrap_or_else(|| panic!("{key} of {case}"))
}

fn report_at(celsius: f64) -> CheckReport {
    let mut tree = serde_json::to_value(full_showcase()).expect("showcase");
    let fires = tree["fireExposures"].as_array_mut().expect("rows");
    fires.iter_mut().find(|row| row["id"] == "fire-1").expect("row")["designTemperature"] = celsius.into();
    let document: En1993Snapshot = serde_json::from_value(tree).expect("document");
    check_full_steel_structure(&document)
}

fn check<'r>(report: &'r CheckReport, id: &str) -> &'r CheckResult {
    report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("{id} is missing"))
}

#[test]
fn a_row_at_550_degrees_says_550_degrees_in_both_languages_and_holds_kelvin() {
    let vectors = vectors();
    let case = &vectors["row"];
    let report = report_at(number(case, "entered"));
    let found = check(&report, "en1993.1-2.theta.fire-1");
    assert_eq!((found.computed.kind, found.limit.kind), (QuantityKind::Temperature, QuantityKind::Temperature));
    assert!((found.limit.value - number(case, "kelvin")).abs() < 1e-9, "{} K", found.limit.value);
    assert!((UnitId::Celsius.from_si(found.limit.value) - number(case, "entered")).abs() < 1e-9);
    assert!((UnitId::Celsius.from_si(found.computed.value) - number(case, "criticalCelsius")).abs() < 1e-3, "{} K", found.computed.value);
    assert!((found.utilization - number(case, "utilisation")).abs() < 1e-6, "{}", found.utilization);
    for (text, key) in [(&found.explanation.en, "en"), (&found.explanation.de, "de")] {
        assert!(text.contains(case[key].as_str().expect("text")), "{key}: {text}");
    }
    let hotter = &case["exceedance"];
    let report = report_at(number(hotter, "entered"));
    let found = check(&report, "en1993.1-2.theta.fire-1");
    assert_eq!(found.status, CheckStatus::Fail);
    assert!((found.utilization - number(hotter, "utilisation")).abs() < 1e-6, "{}", found.utilization);
}

#[test]
fn the_catalogue_row_of_the_critical_temperature_holds_kelvin() {
    use semio_s_plugin_norm_compliance::{design_case, AnnexChoice};
    let vectors = vectors();
    let case = &vectors["catalogue"];
    let entry = design_case::entry::<crate::case_catalogue::En1993Cases>(case["entry"].as_str().expect("entry")).expect("catalogue entry");
    let results = crate::case_catalogue::evaluate_design_case(&design_case::seed::<crate::case_catalogue::En1993Cases>(&entry, "case-temperature"), AnnexChoice::En);
    for (quantity, key) in [(results[0].computed, "steelCelsius"), (results[0].limit, "criticalCelsius")] {
        assert_eq!(quantity.kind, QuantityKind::Temperature);
        assert!((UnitId::Celsius.from_si(quantity.value) - number(case, key)).abs() < 1.0, "{key}: {} K", quantity.value);
    }
    assert!((results[0].utilization - number(case, "utilisation")).abs() < 2e-3, "{}", results[0].utilization);
}

#[test]
fn a_temperature_remedy_writes_the_degrees_celsius_of_the_field() {
    let vectors = vectors();
    let case = &vectors["remedy"];
    let (entered, id) = (number(case, "entered"), case["check"].as_str().expect("check"));
    let report = report_at(entered);
    let failing = check(&report, id);
    assert_eq!(failing.status, CheckStatus::Fail);
    let remedy = failing.remedies.iter().find(|remedy| remedy.target.path == "fireExposures[id=fire-1].designTemperature").expect("temperature remedy");
    assert_eq!((remedy.current.kind, remedy.current.value), (QuantityKind::Temperature, UnitId::Celsius.to_si(entered)));
    let written = remedy.field_number(Some(entered));
    assert!(written > 20.0 && written < entered, "{written}");
    assert_ne!(check(&report_at(written), id).status, CheckStatus::Fail, "{written} °C");
}
