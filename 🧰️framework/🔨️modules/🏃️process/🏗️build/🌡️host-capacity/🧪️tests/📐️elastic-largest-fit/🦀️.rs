//! 📐️ The Rust evaluator grants an elastic request the largest amount that fits, `min(fixed, spare)` and never below its minimum, like the independent Python oracle and the TypeScript evaluator.
//! @see ./🐍️.py
//! @see ./🧫️fixtures/🔣️.json
//! @see ../../📏️decision/🛤️light-lane/🦀️.rs (`top_up_lane`)
use semio_framework_capacity_decision::evaluate;
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;

fn policy() -> Value {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    build["hostCapacity"].clone()
}

fn oracle() -> Vec<Vec<f64>> {
    let script = format!("{}/../../../🧪️tests/📐️elastic-largest-fit/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    serde_json::from_slice(&done.stdout).unwrap()
}

fn decide(fixture: &Value, row: &Value, policy: &Value) -> Vec<Value> {
    let host = json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": row["availableMegabytes"], "compressedMegabytes": fixture["compressedMegabytes"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760, "attachedImages": 0});
    let waiters: Vec<Value> = row["waiters"].as_array().unwrap().iter().enumerate().map(|(index, entry)| {
        let mut request = json!({"id": entry["id"], "operation": "command", "priority": "interactive", "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": entry["megabytes"], "perJobMegabytes": 0, "cpuPerJob": 1});
        if entry["minimumMegabytes"].is_number() { request["minimumMegabytes"] = entry["minimumMegabytes"].clone(); }
        json!({"request": request, "arrivedAtMs": NOW - entry["waitedSeconds"].as_f64().unwrap() * 1000., "pid": 10 + index, "startMs": 1})
    }).collect();
    evaluate(policy, &host, &[], &waiters, NOW, &|| false).expect("evaluation")["decisions"].as_array().unwrap().clone()
}

fn reserved(decisions: &[Value], id: &Value) -> f64 {
    let decision = decisions.iter().find(|candidate| &candidate["id"] == id).expect("a decision per waiter");
    assert_eq!(decision["verdict"], "admit", "{id}");
    decision["reservedMegabytes"].as_f64().unwrap()
}

#[test]
fn the_rust_evaluator_grants_the_largest_fit_like_the_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let policy = policy();
    for (row, wanted) in fixture["cases"].as_array().unwrap().iter().zip(oracle()) {
        let decisions = decide(&fixture, row, &policy);
        for (entry, want) in row["waiters"].as_array().unwrap().iter().zip(wanted) {
            assert_eq!(reserved(&decisions, &entry["id"]), want, "{}: {}", row["name"], entry["id"]);
        }
    }
}

#[test]
fn two_elastic_roots_in_one_round_start_at_least_at_their_minimum() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let decisions = decide(&fixture, &fixture["pair"], &policy());
    assert_eq!(reserved(&decisions, &json!("firstAAAAAAAAAAAAAAAAAAA")), 2533.);
    let second = reserved(&decisions, &json!("secondAAAAAAAAAAAAAAAAAA"));
    assert!((768. ..=2533.).contains(&second));
}
