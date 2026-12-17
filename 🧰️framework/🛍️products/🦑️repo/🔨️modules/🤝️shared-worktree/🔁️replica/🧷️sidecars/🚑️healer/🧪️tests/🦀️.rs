//! 🧪️ Plays the language-agnostic healer fixture (also played by `🟦️.ts` and the Python oracle): plans, lease verdicts and assignments, after validating the fixture against its schema.

use super::*;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

#[test]
fn the_rules_of_the_healer_give_the_plans_leases_and_assignments_of_the_fixture() {
    let (fixture, mut root) = (fixture(), ROOT.clone());
    root["$ref"] = json!("#/definitions/Fixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    for case in fixture["plan"].as_array().unwrap() { assert_eq!(json!(plan(case, policy(), crate::mesh::policy())), case["expected"], "{}", case["name"]); }
    for case in fixture["shapeRefused"].as_array().unwrap() { assert_eq!(shape_refused(&case["order"], &case["outcome"]), case["expected"].as_bool().unwrap(), "{}", case["name"]); }
    for case in fixture["directMode"].as_array().unwrap() {
        let behind = !case["shapeRefused"].as_bool().unwrap() && !case["pinned"].is_null() && !case["digest"].is_null() && case["digest"] != case["pinned"];
        assert_eq!(direct_mode(case["ageMs"].as_i64(), behind, policy()), case["expected"].as_str().unwrap(), "{}", case["name"]);
    }
    for case in fixture["lease"].as_array().unwrap() { assert_eq!(lease_verdict(&case["lease"], case["nowMs"].as_i64().unwrap(), case["self"].as_str().unwrap()), case["expected"].as_str().unwrap()); }
    for case in fixture["assign"].as_array().unwrap() {
        let healers: Vec<&str> = case["healers"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        assert_eq!(json!(assignees(case["target"].as_str().unwrap(), &healers, case["count"].as_u64().unwrap() as usize)), case["expected"]);
    }
}
