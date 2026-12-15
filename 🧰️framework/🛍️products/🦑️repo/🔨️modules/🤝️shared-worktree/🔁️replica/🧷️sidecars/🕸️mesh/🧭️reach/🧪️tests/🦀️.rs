//! 🧪️ Plays the language-agnostic reach fixture (also played by `🟦️.ts`): causes, address union with the last good address first, probe back-off, doubling timeout, enrol plan, loopback banner, self-check escalation, service priority, entry body and admission, closure paths.

use super::*;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;

fn fixture() -> Value { serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🧭️reach.json")).unwrap() }
fn names(value: &Value) -> Vec<String> { strings(value) }

#[test]
fn the_reach_fixture_is_valid_against_the_schema() {
    let mut root = crate::mesh::ROOT.clone();
    root["$ref"] = json!("#/definitions/ReachFixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture().to_string()).unwrap();
}

#[test]
fn the_reach_rules_give_the_verdicts_of_the_fixture() {
    let fixture = fixture();
    let (now, policy) = (fixture["nowMs"].as_i64().unwrap(), &fixture["policy"]);
    for case in fixture["cause"].as_array().unwrap() { assert_eq!(reach_cause(&case["row"], now, policy), case["expected"].as_str().unwrap(), "{}", case["name"]); }
    for case in fixture["union"].as_array().unwrap() { assert_eq!(json!(address_union(&case["entry"], &case["store"], policy, case["lastOk"].as_str())), case["expected"], "{}", case["name"]); }
    for case in fixture["next"].as_array().unwrap() { assert_eq!(probe_next(case["atMs"].as_i64().unwrap(), case["failures"].as_u64().unwrap() as u32, case["addressChanged"] == json!(true), policy), case["expected"].as_i64().unwrap()); }
    for case in fixture["timeout"].as_array().unwrap() { assert_eq!(connect_timeout(case["attempt"].as_u64().unwrap() as u32, policy), case["expected"].as_i64().unwrap()); }
    for case in fixture["enrol"].as_array().unwrap() { assert_eq!(json!(enrol_plan(&case["facts"])), case["expected"], "{}", case["name"]); }
    for case in fixture["banner"].as_array().unwrap() { assert_eq!(banner_ok(case["received"].as_str().unwrap()), case["expected"] == json!(true), "{}", case["received"]); }
    for case in fixture["selfCheck"].as_array().unwrap() { assert_eq!(self_check_step(&case["state"], case["ok"] == json!(true), case["nowMs"].as_i64().unwrap(), policy), case["expected"], "{}", case["name"]); }
    for case in fixture["priority"].as_array().unwrap() { assert_eq!(service_priority(case["platform"].as_str().unwrap(), policy), case["expected"].as_str().unwrap()); }
    for case in fixture["entryBody"].as_array().unwrap() { assert_eq!(entry_body(&case["entry"]), case["expected"].as_str().unwrap(), "{}", case["name"]); }
    for case in fixture["admit"].as_array().unwrap() { assert_eq!(entry_admitted(case["facts"]["signed"] == json!(true), case["facts"]["verified"] == json!(true), case["nowMs"].as_i64().unwrap(), policy), case["expected"] == json!(true), "{}", case["name"]); }
    for case in fixture["closure"].as_array().unwrap() { assert_eq!(json!(closure_missing_paths(&names(&case["wanted"]), &names(&case["present"]))), case["expected"], "{}", case["name"]); }
}

#[test]
fn the_body_of_the_signed_fixture_entry_is_the_canonical_text_the_signature_covers() {
    let fixture = fixture();
    let entry = &fixture["signed"]["entry"];
    assert_eq!(entry_body(entry), entry_body(&json!({"wallMs": 1, "signature": "x", "version": 1, "originId": "g1-m01", "platform": "macos", "user": "ueli", "port": 22977, "addresses": ["192.168.178.77"], "macs": [], "sequence": 2})));
    assert!(!entry_body(entry).contains("wallMs"));
}
