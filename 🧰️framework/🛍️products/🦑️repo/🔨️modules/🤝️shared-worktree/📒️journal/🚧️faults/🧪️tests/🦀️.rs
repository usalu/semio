use super::{Fault, Faults};
use serde_json::Value;

#[test]
fn findings_are_limited_and_the_oldest_cause_comes_first() {
    let mut faults = Faults::default();
    for (at, origin) in [(30, "c"), (10, "a"), (20, "b")] { faults.note(Fault { kind: "read-failed", origin: origin.into(), path: None, segment: None, byte: None, event: None, reason: "r".into(), since_ms: at, last_ms: at, count: 0 }, at); }
    let found = faults.findings(2);
    assert_eq!(found.iter().map(|each| each["origin"].as_str().unwrap()).collect::<Vec<_>>(), ["a", "b"]);
    assert!(found[0].get("byte").is_none() && found[0]["sample"].as_array().unwrap().is_empty());
}

#[test]
fn a_finding_built_by_the_faults_validates_against_the_health_finding_of_the_resilience_schema() {
    let mut root: Value = serde_json::from_str(include_str!("../../../🛡️resilience/🧬️schema/🔣️.json")).unwrap();
    root["$ref"] = serde_json::json!("#/definitions/Finding");
    let validator = semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap();
    let text = |value: &str| Some(value.to_owned());
    let mut faults = Faults::default();
    for (at, kind, path, segment, byte, event) in [(10, "read-failed", None, text("000000000312.jsonl"), Some(248117), text("1796807499126-000000-g1-server")), (20, "newer-code", None, None, None, None), (30, "apply-failed", text("src/a.ts"), None, None, text("1796807499126-000000-g1-server"))] {
        faults.note(Fault { kind, origin: "g1-server".into(), path, segment, byte, event, reason: "scratch".into(), since_ms: at, last_ms: at, count: 0 }, at);
    }
    let found = faults.findings(8);
    assert_eq!(found.len(), 3);
    for finding in found {
        validator.validate_json(&finding.to_string()).unwrap_or_else(|error| panic!("{finding}: {error:?}"));
        assert_eq!(finding["sample"], serde_json::json!([]));
        assert!(finding.as_object().unwrap().values().all(|value| !value.is_null()), "no null member: {finding}");
    }
}
