//! ⚖️ The native serve journal reducer over the language-neutral supervisor scenarios.

use super::{fold, Event, Facts, POLICY};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Scenario {
    id: String,
    now: u64,
    heartbeat_at_ms: Option<u64>,
    supervisor_alive: bool,
    events: Vec<Event>,
    expect: Value,
}

#[test]
fn journal_projection_matches_the_existing_supervisor_scenarios() {
    let document: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let cases: Vec<Scenario> = serde_json::from_value(document["scenarios"].clone()).unwrap();
    for case in cases {
        let facts = Facts {
            now_ms: case.now,
            heartbeat_at_ms: case.heartbeat_at_ms,
            supervisor_alive: case.supervisor_alive,
        };
        let record = fold(&case.events, facts, POLICY["staleHeartbeatMilliseconds"].as_u64().unwrap()).expect("fixture starts a serve");
        let observed = json!(&record);
        let accessors = json!({
            "name": record.name(), "phase": record.phase(), "url": record.url(),
            "firstFailure": record.first_failure(), "failure": record.failure(),
            "exitCode": record.exit_code(), "logFile": record.log_file(), "logBytes": record.log_bytes(),
        });
        for (field, value) in accessors.as_object().unwrap() {
            assert_eq!(observed[field], *value, "{} / accessor {field}", case.id);
        }
        for (field, expected) in case.expect.as_object().unwrap() {
            assert_eq!(observed[field], *expected, "{} / {field}", case.id);
        }
    }
}

#[test]
fn a_journal_without_a_start_has_no_record() {
    let event: Event = serde_json::from_str(r#"{"kind":"output","atMs":10}"#).unwrap();
    let facts = Facts { now_ms: 20, heartbeat_at_ms: None, supervisor_alive: true };
    assert!(fold(&[event], facts, 8_000).is_none());
}
