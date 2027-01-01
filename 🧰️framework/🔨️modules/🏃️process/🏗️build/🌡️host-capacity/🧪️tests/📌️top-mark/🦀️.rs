//! 📌️ The Rust evaluator keeps the memory a request marked by `repo scheduler prioritize` free for it like the shared vectors and the TypeScript evaluator: nothing else starts while it waits (but the requests that run inside the grant of a running holder), only the growth bookings of running work still pass it (a running build gets the memory of its next unit first), and a marked request that can never fit the machine budget holds nothing back.
//! @see ./🧫️fixtures/🔣️.json
//! @see ./🟦️.ts
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;

fn policy() -> Value {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    policy["memory"]["floorBasisPoints"] = json!(1250);
    let wait = policy["wait"].as_object_mut().unwrap();
    for name in ["backfillAllowanceMilliseconds", "backfillAssumedMilliseconds", "backfillFreezeMilliseconds"] { wait.remove(name); }
    wait.insert("headOfLineMilliseconds".into(), json!(60000));
    policy.as_object_mut().unwrap().remove("lightLane");
    policy
}

fn marked(row: &Value, entry: &Value) -> bool {
    let named = |text: &Value| text.as_str().is_some_and(|text| row["marks"].as_array().unwrap().iter().any(|mark| mark == text));
    named(&entry["id"]) || named(&entry["label"])
}

fn queue(row: &Value) -> Vec<Value> {
    row["waiters"].as_array().unwrap().iter().enumerate().map(|(at, entry)| {
        let mut request = json!({"id": entry["id"], "operation": "command", "priority": if marked(row, entry) { "top" } else { "batch" }, "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": entry["megabytes"], "perJobMegabytes": 0, "cpuPerJob": 1});
        if let Some(label) = entry["label"].as_str() { request["label"] = json!(label); }
        if entry["quiet"].as_bool() == Some(true) { request["quiet"] = json!(true); }
        if let Some(parent) = entry["growthOf"].as_str() { request["operation"] = json!("cargo-growth"); request["label"] = json!(format!("unit-growth:{parent}")); }
        if let Some(holder) = entry["holder"].as_str() { request["elastic"] = json!(true); request["essential"] = json!(true); request["holder"] = json!(holder); request["label"] = json!("inner"); }
        json!({"request": request, "arrivedAtMs": NOW - entry["waitedSeconds"].as_f64().unwrap() * 1000., "pid": at + 2, "startMs": 1})
    }).collect()
}

fn started(fixture: &Value, row: &Value) -> Vec<String> {
    let ledger: Vec<Value> = fixture["grants"].as_array().unwrap().iter().map(|grant| json!({"id": grant["id"], "operation": "command", "jobs": 1, "cpu": 1, "reservedMegabytes": grant["reservedMegabytes"], "admittedAtMs": NOW - fixture["grantAgeSeconds"].as_f64().unwrap() * 1000., "observedMegabytes": null, "pid": 1, "startMs": 1, "bootAtMs": 0})).collect();
    let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": row["availableMegabytes"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &ledger);
    let evaluation = evaluate(&policy(), &host, &ledger, &queue(row), NOW, &|| false).expect("evaluation");
    let mut ids: Vec<String> = evaluation["decisions"].as_array().unwrap().iter().filter(|decision| decision["verdict"] == "admit").map(|decision| decision["id"].as_str().unwrap().to_owned()).collect();
    ids.sort();
    ids
}

#[test]
fn the_rust_evaluator_keeps_the_memory_for_the_marked_request_like_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut want: Vec<String> = row["admitted"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        want.sort();
        assert_eq!(started(&fixture, row), want, "{}", row["name"]);
    }
}

#[test]
fn the_shared_vectors_are_what_the_independent_python_oracle_derives() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let path = std::env::temp_dir().join(format!("semio-top-mark-policy-{}.json", std::process::id()));
    std::fs::write(&path, json!({"hostCapacity": policy()}).to_string()).unwrap();
    let script = format!("{}/../../../🧪️tests/📌️top-mark/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script, path.to_str().unwrap()]).output().expect("python3");
    std::fs::remove_file(&path).ok();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let expected: Vec<Vec<String>> = serde_json::from_slice(&done.stdout).unwrap();
    for (row, want) in fixture["cases"].as_array().unwrap().iter().zip(expected) {
        let mut stored: Vec<String> = row["admitted"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        stored.sort();
        assert_eq!(stored, want, "{}", row["name"]);
    }
}
