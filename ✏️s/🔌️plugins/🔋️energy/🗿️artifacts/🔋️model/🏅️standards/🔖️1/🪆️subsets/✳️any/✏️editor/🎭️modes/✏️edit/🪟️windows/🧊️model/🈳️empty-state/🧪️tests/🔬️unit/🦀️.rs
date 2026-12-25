use super::*;
use serde_json::Value;

fn cases() -> Vec<Value> {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("the fixture parses");
    fixture["cases"].as_array().expect("cases").clone()
}

fn inputs(case: &Value) -> (usize, Tool, Locale) {
    let locale = match case["locale"].as_str() {
        Some("en") => Locale::En,
        Some("de") => Locale::De,
        other => panic!("unknown locale {other:?}"),
    };
    (case["zones"].as_u64().expect("zones") as usize, Tool::of(case["utility"].as_str()), locale)
}

#[test]
fn every_case_attaches_exactly_the_expected_state() {
    for case in cases() {
        let (zones, tool, locale) = inputs(&case);
        let mut selection = case["selection"].to_string();
        attach(&mut selection, zones, tool, locale);
        let mut expected = case["selection"].clone();
        if !case["expected"].is_null() {
            expected["emptyState"] = case["expected"].clone();
        }
        let actual: Value = serde_json::from_str(&selection).expect("the selection stays JSON");
        assert_eq!(actual, expected, "{}", case["name"]);
    }
}

#[test]
fn the_offered_example_is_a_bundled_one() {
    assert_eq!(EXAMPLE_ID, semio_s_artifact_energy_model_examples::demo::ID);
}

#[test]
fn a_selection_that_is_no_object_is_left_alone() {
    let mut selection = String::from("[]");
    attach(&mut selection, 0, Tool::Select, Locale::En);
    assert_eq!(selection, "[]");
}
