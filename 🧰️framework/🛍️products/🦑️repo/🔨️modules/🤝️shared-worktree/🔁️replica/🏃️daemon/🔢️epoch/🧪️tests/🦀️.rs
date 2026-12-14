//! 🧪️ Runs the language-agnostic vectors `🧫️fixtures/🔣️.json` against the tree epoch and checks the written record against its schema `../🧬️schema/🔣️.json`.

use super::{path, read, trusted, Epoch, Record, HEARTBEAT_MILLISECONDS, MAXIMUM_AGE_MILLISECONDS};
use serde_json::Value;
use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn scratch(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("epoch-{label}-{}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), { static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }));
    fs::create_dir_all(root.join(".cache").join("f")).unwrap();
    root
}

#[test]
fn the_policy_of_the_fixture_is_the_policy_of_the_code_and_of_the_schema() {
    let (fixture, schema): (Value, Value) = (fixture(), serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).unwrap());
    assert_eq!(fixture["policy"]["heartbeatMilliseconds"], HEARTBEAT_MILLISECONDS);
    assert_eq!(fixture["policy"]["maximumAgeMilliseconds"], MAXIMUM_AGE_MILLISECONDS);
    assert_eq!(schema["definitions"]["Policy"], fixture["policy"]);
}

#[test]
fn a_reader_trusts_only_a_fresh_running_record_of_a_live_daemon() {
    for vector in fixture()["trust"].as_array().unwrap() {
        let record = Record { origin: "o".into(), pid: 1, start_ms: 1, epoch: 1, running: vector["record"]["state"] == "running", wall_ms: vector["record"]["wallMs"].as_u64().unwrap() };
        assert_eq!(trusted(&record, vector["now"].as_u64().unwrap(), vector["alive"].as_bool().unwrap()), vector["trusted"].as_bool().unwrap(), "{}", vector["name"]);
    }
}

#[test]
fn the_counter_continues_after_the_file_it_finds() {
    for vector in fixture()["sequence"].as_array().unwrap() {
        let root = scratch("sequence");
        match &vector["previous"] {
            Value::Null => {}
            Value::Number(number) => fs::write(path(&root), format!("{{\"version\":1,\"origin\":\"o\",\"pid\":1,\"startMs\":1,\"epoch\":{number},\"state\":\"stopped\",\"wallMs\":1}}")).unwrap(),
            _ => fs::write(path(&root), "{damaged").unwrap(),
        }
        let epoch = Epoch::open(&root, "g1-m03");
        assert_eq!(epoch.epoch(), vector["start"].as_u64().unwrap(), "{}", vector["name"]);
        assert_eq!(read(&root).unwrap().epoch, epoch.epoch());
        let _ = fs::remove_dir_all(root);
    }
}

#[test]
fn a_batch_of_changes_raises_the_counter_once_and_an_idle_daemon_only_rewrites_the_heartbeat() {
    let root = scratch("bump");
    let mut epoch = Epoch::open(&root, "g1-m03");
    let first = epoch.epoch();
    let written = read(&root).unwrap().wall_ms;
    epoch.flush(written + 10);
    assert_eq!((epoch.epoch(), read(&root).unwrap().wall_ms), (first, written), "nothing changed and the heartbeat is not due");
    epoch.flush(written + HEARTBEAT_MILLISECONDS);
    assert_eq!((epoch.epoch(), read(&root).unwrap().wall_ms), (first, written + HEARTBEAT_MILLISECONDS), "the heartbeat rewrites the record without a bump");
    epoch.bump(); epoch.bump(); epoch.bump();
    epoch.flush(written + HEARTBEAT_MILLISECONDS + 1);
    assert_eq!(read(&root).unwrap().epoch, first + 1, "three changes of one batch are one step");
    epoch.close();
    let last = read(&root).unwrap();
    assert!(!last.running && last.epoch == first + 2);
    assert!(!trusted(&last, last.wall_ms, true));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_written_record_has_exactly_the_fields_of_the_schema() {
    let (root, schema): (PathBuf, Value) = (scratch("schema"), serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).unwrap());
    Epoch::open(&root, "g1-m03");
    let value: Value = serde_json::from_str(&fs::read_to_string(path(&root)).unwrap()).unwrap();
    let mut keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
    let mut required: Vec<&str> = schema["required"].as_array().unwrap().iter().map(|key| key.as_str().unwrap()).collect();
    keys.sort(); required.sort();
    assert_eq!(keys, required);
    assert_eq!(value["version"], 1);
    assert!(value["origin"].is_string() && value["pid"].is_u64() && value["startMs"].is_u64() && value["epoch"].is_u64() && value["wallMs"].is_u64());
    assert!(matches!(value["state"].as_str(), Some("running" | "stopped")));
    let _ = fs::remove_dir_all(root);
}
