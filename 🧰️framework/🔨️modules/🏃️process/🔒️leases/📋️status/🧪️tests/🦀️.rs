//! 🧪️ The judgement of a lease holder (`stale`, `stuck`, `silent`, `progressing`) of seeded registries against `leaseHolderStateV1` of the TypeScript twin.

use super::{holder, Snapshot};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

fn snapshot(now: u64, entries: Vec<Value>, bound: Option<fn(&str) -> Vec<String>>) -> Snapshot {
    Snapshot { directory: String::new(), now, entries, tickets: Vec::new(), violations: Vec::new(), incompatible: Vec::new(), history: HashMap::new(), requests: HashMap::new(), agents: HashMap::new(), bound }
}

fn bound(_: &str) -> Vec<String> { ["format", "graph", "tools"].map(str::to_owned).to_vec() }

#[test]
fn every_holder_state_is_identical_to_the_typescript_twin() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    let cases = fixture["cases"].as_array().expect("cases");
    assert!(cases.len() >= 100);
    let mut seen = BTreeSet::new();
    for (index, case) in cases.iter().enumerate() {
        let now = case["now"].as_u64().expect("now");
        let entries = case["entries"].as_array().expect("entries").clone();
        let found = holder(&snapshot(now, entries.clone(), Some(bound)), Some(&entries[0]), "lease/x", now - 200_000_000);
        let expected = &case["expected"];
        assert_eq!(found["state"], expected["state"], "case {index}");
        assert_eq!(found.get("staleIds").cloned().unwrap_or(Value::Null), expected.get("staleIds").cloned().unwrap_or(Value::Null), "case {index}");
        seen.insert(found["state"].as_str().expect("state").to_owned());
    }
    assert!(["stale", "stuck", "silent", "progressing"].iter().all(|state| seen.contains(*state)), "{seen:?}");
}

#[test]
fn a_process_without_a_provider_never_reports_stale() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let now = case["now"].as_u64().expect("now");
        let entries = case["entries"].as_array().expect("entries").clone();
        let found = holder(&snapshot(now, entries.clone(), None), Some(&entries[0]), "lease/x", now - 200_000_000);
        assert_ne!(found["state"], "stale");
        assert!(found.get("staleIds").is_none());
    }
}

#[test]
fn records_of_an_incompatible_writer_are_reported_never_interpreted() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/incompatible-writer.json")).expect("fixture");
    let directory = fixture["directory"].as_str().expect("directory");
    let now = fixture["now"].as_u64().expect("now");
    let root = std::env::temp_dir().join(format!("semio-lease-incompatible-{}", std::process::id()));
    for (index, case) in fixture["cases"].as_array().expect("cases").iter().enumerate() {
        let base = super::snapshot::folder(&root.join(index.to_string()), directory);
        std::fs::create_dir_all(&base).expect("registry");
        let pid = if case["alive"] == true { u64::from(std::process::id()) } else { 0 };
        let row = serde_json::json!({"version":case["version"],"directory":directory,"pid":pid,"startMs":0,"startedAtMs":1,"holds":[],"waits":[],
            "standing":{"version":case["standing"]},"updatedAtMs":case["updatedAtMs"]});
        std::fs::write(base.join(format!("{}-1.json", pid.max(1))), row.to_string()).expect("row");
        let found = super::snapshot::read(&root.join(index.to_string()), directory, &|_| None, now, 0, &|| false).expect("snapshot");
        assert_eq!(Value::Array(found.incompatible.clone()), case["expected"], "{}", case["name"]);
        assert_eq!(found.entries.len() as u64, case["entries"].as_u64().expect("entries"), "{}", case["name"]);
        let report = super::report(&found, &super::POLICY, &|| false).expect("report");
        assert_eq!(report.get("incompatible").is_some(), !found.incompatible.is_empty(), "{}", case["name"]);
        for language in ["en", "de"] {
            let lines = super::presentation::lines(language, &report);
            assert_eq!(lines.iter().any(|line| line.starts_with(if language == "en" { "INCOMPATIBLE" } else { "INKOMPATIBEL" })), !found.incompatible.is_empty(), "{language} {}", case["name"]);
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}
