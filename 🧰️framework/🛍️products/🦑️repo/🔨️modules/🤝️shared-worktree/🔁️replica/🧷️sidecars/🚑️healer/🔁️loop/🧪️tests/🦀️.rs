//! 🧪️ Plays the language-agnostic loop fixture, verdicts and restart outcomes (also played by `🟦️.ts` and the Python oracle), after validating it against its schema.

use super::*;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

#[test]
fn the_verdicts_of_the_loop_rule_give_the_fixture() {
    let (fixture, mut root) = (fixture(), ROOT.clone());
    root["$ref"] = json!("#/definitions/Fixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    for case in fixture["verdict"].as_array().unwrap() { assert_eq!(verdict(&case["input"], policy()), case["expected"], "{}", case["name"]); }
}

#[test]
fn the_outcome_of_a_restart_ready_answer_gives_the_fixture() {
    let fixture = fixture();
    let cases = fixture["restart"].as_array().unwrap();
    assert!(cases.len() >= 8);
    for case in cases { assert_eq!(restart_outcome(&case["detail"]), case["expected"], "{}", case["name"]); }
}

#[test]
fn the_silent_state_follows_the_failure_of_the_connection() {
    assert_eq!(silent_state(false, "ssh: connect to host x port 22977: Connection refused"), "silent-gate-down");
    assert_eq!(silent_state(false, "ssh: connect to host x port 22977: Operation timed out"), "silent-host-off");
    assert_eq!(silent_state(true, "Connection refused"), "silent-unmeshed");
    assert_eq!(silent_state(false, ""), "silent-unknown");
}
