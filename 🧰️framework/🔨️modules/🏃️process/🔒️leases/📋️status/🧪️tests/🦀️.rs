//! 🧪️ The judgement of a lease holder (`stale`, `stuck`, `silent`, `progressing`) of seeded registries against `leaseHolderStateV1` of the TypeScript twin.

use super::{holder, Snapshot};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

fn snapshot(now: u64, entries: Vec<Value>, bound: Option<fn(&str) -> Vec<String>>) -> Snapshot {
    Snapshot { directory: String::new(), now, entries, tickets: Vec::new(), violations: Vec::new(), history: HashMap::new(), requests: HashMap::new(), agents: HashMap::new(), bound }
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
