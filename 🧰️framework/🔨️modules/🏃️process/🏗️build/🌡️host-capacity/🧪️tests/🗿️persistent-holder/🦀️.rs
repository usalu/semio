//! 🗿️ The Rust evaluator decides persistent holders like the independent Python oracle and like the TypeScript evaluator: the memory of a grant of a persistent operation is not reachable for a head of the line.
//! @see ./🐍️.py
//! @see ./🧫️fixtures/🔣️.json
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;

fn policy(persistent: bool) -> Value {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    policy["memory"]["floorBasisPoints"] = json!(1250);
    policy["wait"]["headOfLineMilliseconds"] = json!(60000);
    for name in ["backfillAllowanceMilliseconds", "backfillAssumedMilliseconds", "backfillFreezeMilliseconds", "persistentOperations"] { policy["wait"].as_object_mut().unwrap().remove(name); }
    if persistent { policy["wait"]["persistentOperations"] = json!(["interactive-service"]); }
    policy.as_object_mut().unwrap().remove("lightLane");
    policy
}

fn oracle() -> Value {
    let script = format!("{}/../../../🧪️tests/🗿️persistent-holder/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    serde_json::from_slice(&done.stdout).unwrap()
}

fn played(policy: &Value, fixture: &Value, row: &Value) -> Value {
    let ledger: Vec<Value> = fixture["grants"].as_array().unwrap().iter().enumerate().map(|(at, grant)| json!({
        "id": format!("grant{at}xxxxxxxx"), "operation": grant["operation"], "jobs": 1, "cpu": 1, "reservedMegabytes": grant["megabytes"], "admittedAtMs": NOW - 900_000., "observedMegabytes": grant["megabytes"], "pid": 1, "startMs": 1, "bootAtMs": 0})).collect();
    let held: u64 = fixture["grants"].as_array().unwrap().iter().map(|grant| grant["megabytes"].as_u64().unwrap()).sum();
    let available = fixture["totalMegabytes"].as_u64().unwrap() - fixture["unmanagedMegabytes"].as_u64().unwrap() - held;
    let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": available, "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &ledger);
    let request = |id: &str, megabytes: u64| json!({"operation": "command", "minimumJobs": 1, "cpuPerJob": 1, "id": id, "priority": "batch", "preferredJobs": 1, "fixedMegabytes": megabytes, "perJobMegabytes": 0});
    let waited = row["headWaitedSeconds"].as_f64().unwrap();
    let head = row["headMegabytes"].as_u64().unwrap_or_else(|| fixture["headMegabytes"].as_u64().unwrap());
    let mut waiters = vec![json!({"request": request("head", head), "arrivedAtMs": NOW - waited * 1000., "pid": 1, "startMs": 1})];
    let stream = row["stream"].as_array().unwrap_or_else(|| fixture["stream"].as_array().unwrap());
    for (at, megabytes) in stream.iter().enumerate() {
        waiters.push(json!({"request": request(&format!("later{at}xxxxxx"), megabytes.as_u64().unwrap()), "arrivedAtMs": NOW - (waited - 1. - at as f64) * 1000., "pid": 1, "startMs": 1}));
    }
    let evaluation = evaluate(policy, &host, &ledger, &waiters, NOW, &|| false).expect("evaluation");
    let yes: Vec<&str> = evaluation["decisions"].as_array().unwrap().iter().filter(|row| row["verdict"] == "admit").map(|row| row["id"].as_str().unwrap()).collect();
    json!({"ahead": (0..stream.len()).filter(|at| yes.contains(&format!("later{at}xxxxxx").as_str())).collect::<Vec<_>>(), "head": yes.contains(&"head")})
}

#[test]
fn the_rust_evaluator_counts_persistent_holders_out_of_the_reachable_memory_exactly_like_the_python_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let expected = oracle();
    for (at, row) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        assert_eq!(played(&policy(true), &fixture, row), expected[at]["persistent"], "{} (persistent)", row["name"]);
        assert_eq!(played(&policy(false), &fixture, row), expected[at]["classic"], "{} (classic)", row["name"]);
    }
}
