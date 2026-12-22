//! 🧪️ Plays the language-agnostic mesh fixtures (also played by `🟦️.ts` and the Python oracle): gate verdicts, rotation, fingerprints, `authorized_keys` and `known_hosts`, the binary resolution, the identity paths, the self-heal plan and the parsers of the verb `service`, after validating each fixture against its schema.

use super::*;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

#[test]
fn the_rules_of_the_mesh_give_the_verdicts_and_texts_of_the_fixture() {
    let (fixture, mut root) = (fixture(), ROOT.clone());
    root["$ref"] = json!("#/definitions/Fixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    let (now, policy) = (fixture["nowMs"].as_i64().unwrap(), policy());
    for case in fixture["gate"].as_array().unwrap() {
        let mut played = policy.clone();
        if let Some(verb) = case["disabled"].as_str() { played["verbs"][verb]["enabled"] = json!(false); }
        assert_eq!(gate_verdict(case["command"].as_str().unwrap(), &played), case["expected"], "{}", case["command"]);
    }
    for case in fixture["rebaseline"].as_array().unwrap() { assert_eq!(rebaseline_marker(case["atMs"].as_i64().unwrap(), policy), case["marker"].as_str().unwrap()); }
    for case in fixture["mac"].as_array().unwrap() { assert_eq!(mac_verdict(case["mac"].as_str().unwrap(), policy), case["expected"].as_str().unwrap(), "{}", case["mac"]); }
    for case in fixture["rotation"].as_array().unwrap() { assert_eq!(rotation(case["createdMs"].as_i64().unwrap(), now, policy), case["expected"].as_str().unwrap()); }
    let roster = fixture["roster"].as_array().unwrap();
    for key in roster.iter().flat_map(|entry| entry["userKeys"].as_array().unwrap().iter().chain(entry["hostKeys"].as_array().unwrap())) { assert_eq!(fingerprint(key["key"].as_str().unwrap()).as_deref(), key["fingerprint"].as_str()); }
    assert_eq!(authorized_keys(roster, &fixture["revocations"], now, fixture["gateCommand"].as_str().unwrap(), policy, &|entry| !entry["signature"].is_null()), fixture["authorized"].as_str().unwrap());
    assert_eq!(known_hosts(roster, &fixture["revocations"], now, policy, &|entry| !entry["signature"].is_null()), fixture["known"].as_str().unwrap());
}

#[test]
fn the_binary_resolution_of_the_mesh_gives_the_cases_of_its_fixture() {
    let (fixture, mut root, policy) = (serde_json::from_str::<Value>(include_str!("🧫️fixtures/🧰️binaries.json")).unwrap(), ROOT.clone(), policy());
    root["$ref"] = json!("#/definitions/BinaryFixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    let text = |value: &Value| value.as_str().map(str::to_owned);
    for case in fixture["candidates"].as_array().unwrap() { assert_eq!(json!(binary_candidates(case["kind"].as_str().unwrap(), case["platform"].as_str().unwrap(), case["managedDirectory"].as_str(), policy)), case["expected"], "{case}"); }
    for case in fixture["managedDirectory"].as_array().unwrap() { assert_eq!(managed_directory(&case["listing"], policy), text(&case["expected"]), "{case}"); }
    for case in fixture["repoCandidates"].as_array().unwrap() { assert_eq!(json!(repo_candidates(case["platform"].as_str().unwrap(), &case["environment"], case["entryDirectory"].as_str().unwrap(), policy)), case["expected"], "{case}"); }
    for case in fixture["acl"].as_array().unwrap() { assert_eq!(json!(acl_arguments(case["file"].as_str().unwrap(), case["user"].as_str().unwrap())), case["expected"]); }
}

#[test]
fn the_identity_paths_and_reason_summaries_give_the_cases_of_their_fixture() {
    let (fixture, mut root) = (serde_json::from_str::<Value>(include_str!("🧫️fixtures/🪪️identity.json")).unwrap(), ROOT.clone());
    root["$ref"] = json!("#/definitions/IdentityFixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    for case in fixture["identityPaths"].as_array().unwrap() {
        let environment = case["environment"].clone();
        assert_eq!(identity_path(case["worktree"].as_str().unwrap(), &|name| environment[name].as_str().map(str::to_owned)), case["expected"].as_str().unwrap(), "{}", case["name"]);
    }
    for case in fixture["reasonSummaries"].as_array().unwrap() {
        let reasons: Vec<&str> = case["reasons"].as_array().unwrap().iter().map(|row| row.as_str().unwrap()).collect();
        assert_eq!(reason_summary(&reasons), case["expected"].as_str().unwrap());
    }
}

#[test]
fn the_self_heal_plan_for_stopped_processes_gives_the_cases_of_its_fixture() {
    let (fixture, mut root, policy) = (serde_json::from_str::<Value>(include_str!("🧫️fixtures/🛟️paused.json")).unwrap(), ROOT.clone(), policy());
    root["$ref"] = json!("#/definitions/PausedFixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    for case in fixture["cases"].as_array().unwrap() { assert_eq!(paused_plan(case, policy), case["expected"], "{}", case["name"]); }
}

#[test]
fn the_parsers_of_the_service_verb_give_the_cases_of_their_fixture() {
    let (fixture, mut root, policy) = (serde_json::from_str::<Value>(include_str!("🧫️fixtures/🩺️service.json")).unwrap(), ROOT.clone(), policy());
    root["$ref"] = json!("#/definitions/ServiceFixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    for case in fixture["launchd"].as_array().unwrap() { assert_eq!(service_launchd(case["text"].as_str().unwrap(), policy), case["expected"], "{}", case["name"]); }
    for case in fixture["systemd"].as_array().unwrap() { assert_eq!(service_systemd(case["text"].as_str().unwrap(), policy), case["expected"], "{}", case["name"]); }
    for case in fixture["codesign"].as_array().unwrap() { assert_eq!(service_signature(case["text"].as_str().unwrap(), policy), case["expected"], "{}", case["name"]); }
    for case in fixture["tcc"].as_array().unwrap() {
        let mut played = policy.clone();
        if let Some(lines) = case.get("maximumLines") { played["serviceReport"]["tcc"]["maximumLines"] = lines.clone(); }
        if let Some(characters) = case.get("textCharacters") { played["serviceReport"]["textCharacters"] = characters.clone(); }
        assert_eq!(service_tcc_lines(case["text"].as_str().unwrap(), &played), case["expected"], "{}", case["name"]);
    }
    assert_eq!(service_tcc_predicate(policy), fixture["predicate"].as_str().unwrap());
    assert_eq!(gate_verdict("service", policy), json!({"ok": true, "verb": "service", "args": []}));
    assert_eq!(gate_verdict("service tech.semio.fleet.replica", policy), json!({"ok": false, "verb": "service", "reason": "argument-invalid"}));
}
