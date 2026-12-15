//! 🧪️ Plays the language-agnostic mesh fixture (also played by `🟦️.ts` and the Python oracle): gate verdicts, rotation, fingerprints, `authorized_keys` and `known_hosts`, after validating the fixture against its schema.

use super::*;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

#[test]
fn the_rules_of_the_mesh_give_the_verdicts_and_texts_of_the_fixture() {
    let (fixture, mut root) = (fixture(), ROOT.clone());
    root["$ref"] = json!("#/definitions/Fixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    let (now, policy) = (fixture["nowMs"].as_i64().unwrap(), policy());
    for case in fixture["gate"].as_array().unwrap() { assert_eq!(gate_verdict(case["command"].as_str().unwrap(), policy), case["expected"], "{}", case["command"]); }
    for case in fixture["rebaseline"].as_array().unwrap() { assert_eq!(rebaseline_marker(case["atMs"].as_i64().unwrap(), policy), case["marker"].as_str().unwrap()); }
    for case in fixture["mac"].as_array().unwrap() { assert_eq!(mac_verdict(case["mac"].as_str().unwrap(), policy), case["expected"].as_str().unwrap(), "{}", case["mac"]); }
    for case in fixture["rotation"].as_array().unwrap() { assert_eq!(rotation(case["createdMs"].as_i64().unwrap(), now, policy), case["expected"].as_str().unwrap()); }
    let roster = fixture["roster"].as_array().unwrap();
    for key in roster.iter().flat_map(|entry| entry["userKeys"].as_array().unwrap().iter().chain(entry["hostKeys"].as_array().unwrap())) { assert_eq!(fingerprint(key["key"].as_str().unwrap()).as_deref(), key["fingerprint"].as_str()); }
    assert_eq!(authorized_keys(roster, &fixture["revocations"], now, fixture["gateCommand"].as_str().unwrap(), policy, &|_| false), fixture["authorized"].as_str().unwrap());
    assert_eq!(known_hosts(roster, &fixture["revocations"], now, policy, &|_| false), fixture["known"].as_str().unwrap());
}
