//! 🧪 Proves the phase ledger rows against the schema and the request keys against the TypeScript vectors.
//! @see ../🧬️schema/🔣️.json

use crate as ledger;
use serde_json::Value;
use std::path::PathBuf;

static REQUESTS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../🪪️request/🧪️tests/🔣️.json"));
static SCHEMA: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| json(include_str!("../🧬️schema/🔣️.json")));

fn disk(relative: &str) -> String { std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(relative)).expect("fixture file") }
fn json(text: &str) -> Value { serde_json::from_str(text).expect("fixture") }
fn list<T: serde::de::DeserializeOwned>(value: &Value) -> Vec<T> { serde_json::from_value(value.clone()).expect("fixture list") }
fn scratch(name: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    let path = std::env::temp_dir().join(format!("semio-nt-{name}-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn the_ledger_rows_follow_the_schema_and_the_request_keys_follow_the_vectors() {
    let row: Value = serde_json::from_str(&ledger::ledger_row(7, "cargo:check", "store", "begin", 10, 0, Some(("0123456789abcdef", "fedcba9876543210"))).unwrap()).unwrap();
    let required: Vec<&str> = SCHEMA["definitions"]["LedgerRow"]["required"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
    for name in &required { assert!(row.get(*name).is_some(), "{name}"); }
    for name in row.as_object().unwrap().keys() { assert!(SCHEMA["definitions"]["LedgerRow"]["properties"].get(name).is_some(), "{name}"); }
    assert_eq!(row["phase"], "store");
    assert_eq!(row["request"], "fedcba9876543210");
    assert!(ledger::ledger_row(7, "c", "nothing", "begin", 1, 0, None).is_err());
    let fixture = json(&REQUESTS);
    let keys: Vec<(String, String)> = fixture["cases"].as_array().unwrap().iter().map(|case| ledger::request_identity(&list::<String>(&case["args"]))).collect();
    for pair in fixture["sameBuild"].as_array().unwrap() { assert_eq!(keys[pair[0].as_u64().unwrap() as usize].0, keys[pair[1].as_u64().unwrap() as usize].0); }
    for pair in fixture["sameRequest"].as_array().unwrap() { assert_eq!(keys[pair[0].as_u64().unwrap() as usize].1, keys[pair[1].as_u64().unwrap() as usize].1); }
    let directory = scratch("ledger");
    let mut book = ledger::Ledger::begin(&["check".to_owned()]);
    book.mark("store", "begin");
    book.open(&directory);
    book.mark("store", "ready");
    let text = std::fs::read_to_string(directory.join("timing").join("cargo-phases.jsonl")).unwrap();
    assert_eq!(text.lines().count(), 2);
}
