use super::{Fault, Faults};
use serde_json::Value;

fn fault(note: &Value) -> Fault {
    let text = |key: &str| note[key].as_str().map(str::to_owned);
    let kind = ["read-failed", "newer-code", "event-quarantined", "blob-missing", "blob-corrupt", "apply-failed"].into_iter().find(|kind| *kind == note["kind"].as_str().unwrap()).unwrap();
    let at = note["atMs"].as_u64().unwrap();
    Fault { kind, origin: text("origin").unwrap(), path: text("path"), segment: text("segment"), byte: note["byte"].as_u64(), event: text("event"), reason: text("reason").unwrap(), since_ms: at, last_ms: at, count: 0 }
}

#[test]
fn the_fixture_cases_note_resolve_and_publish_bilingual_findings() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚧️faults.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut faults = Faults::default();
        for step in case["steps"].as_array().unwrap() {
            if let Some(note) = step.get("note") { faults.note(fault(note), note["atMs"].as_u64().unwrap()); }
            if let Some(origin) = step["resolveReads"].as_str() { faults.resolve_reads(origin); }
            if let Some(path) = step["resolvePath"].as_str() { faults.resolve_path(path); }
        }
        let found = faults.findings(8);
        let expect = case["expect"].as_array().unwrap();
        assert_eq!(found.len(), expect.len(), "{}", case["name"]);
        for (got, want) in found.iter().zip(expect) {
            assert_eq!((got["kind"].as_str(), got["sinceMs"].as_u64(), got["count"].as_u64()), (want["kind"].as_str(), want["sinceMs"].as_u64(), want["count"].as_u64()), "{}", case["name"]);
            assert!(got["en"].as_str().unwrap().contains(want["enContains"].as_str().unwrap()), "{}", case["name"]);
            assert!(got["de"].as_str().unwrap().contains(want["deContains"].as_str().unwrap()), "{}", case["name"]);
            assert_eq!(got["version"], 1);
        }
        assert_eq!(faults.open().count(), expect.len());
    }
}

#[test]
fn findings_are_limited_and_the_oldest_cause_comes_first() {
    let mut faults = Faults::default();
    for (at, origin) in [(30, "c"), (10, "a"), (20, "b")] { faults.note(Fault { kind: "read-failed", origin: origin.into(), path: None, segment: None, byte: None, event: None, reason: "r".into(), since_ms: at, last_ms: at, count: 0 }, at); }
    let found = faults.findings(2);
    assert_eq!(found.iter().map(|each| each["origin"].as_str().unwrap()).collect::<Vec<_>>(), ["a", "b"]);
    assert!(found[0].get("byte").is_none() && found[0]["sample"].as_array().unwrap().is_empty());
}
