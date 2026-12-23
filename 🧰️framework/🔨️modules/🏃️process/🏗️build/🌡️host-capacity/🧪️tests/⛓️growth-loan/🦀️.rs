//! ⛓️ The Rust evaluator breaks the wait-for cycle of a shared build directory like the independent Python oracle and like the TypeScript evaluator: a growth that waited `wait.deadlockMilliseconds` is served from the observed memory of the blocked holders.
//! @see ./🐍️.py
//! @see ./🧫️fixtures/🔣️.json
//! @see ./🟦️.ts
use semio_framework_capacity_decision::{evaluate, wait_for_cycles, with_unmanaged};
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;

fn policy() -> Value {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    policy.as_object_mut().unwrap().remove("lightLane");
    policy
}

fn oracle() -> Value {
    let script = format!("{}/../../../🧪️tests/⛓️growth-loan/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    serde_json::from_slice(&done.stdout).unwrap()
}

fn grant(id: String, pid: u64, reserved: u64, observed: u64, peak: Option<u64>, low: &Value) -> Value {
    let mut row = json!({"id": id, "operation": "cargo", "jobs": 1, "cpu": 1, "reservedMegabytes": reserved, "observedMegabytes": observed, "admittedAtMs": NOW - 1_900_000., "pid": pid, "startMs": 1, "bootAtMs": 0});
    if let Some(peak) = peak { row["unitPeakMegabytes"] = json!(peak); }
    if let Some(seconds) = low.as_f64() { row["lowSinceMs"] = json!(NOW - seconds * 1000.); }
    row
}

#[test]
fn the_rust_evaluator_serves_a_stalled_growth_from_its_blocked_holders_like_the_python_oracle_and_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let expected = oracle();
    let policy = policy();
    for (at, row) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let parent = &row["parent"];
        let mut ledger = vec![grant("parent".into(), 10, parent["reserved"].as_u64().unwrap(), parent["observed"].as_u64().unwrap(), None, &parent["lowSeconds"])];
        for (index, holder) in row["holders"].as_array().unwrap().iter().enumerate() {
            ledger.push(grant(format!("holder{index}xxxx"), 20 + index as u64, holder["reserved"].as_u64().unwrap(), holder["observed"].as_u64().unwrap(), holder["unitPeak"].as_u64(), &holder["lowSeconds"]));
        }
        let mut request = json!({"id": "growthxx", "operation": "cargo", "priority": "batch", "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": row.get("growthMegabytes").unwrap_or(&fixture["growthMegabytes"]), "perJobMegabytes": 0, "cpuPerJob": 1});
        if row["growth"] == true { request["label"] = json!("unit-growth:parent"); }
        let waiters = vec![json!({"request": request, "arrivedAtMs": NOW - row["waitedSeconds"].as_f64().unwrap() * 1000., "pid": 99, "startMs": 1})];
        let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": fixture["availableMegabytes"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 1, "openFiles": 0, "openFilesMaximum": 1,"attachedImages": null}), &ledger);
        let evaluation = evaluate(&policy, &host, &ledger, &waiters, NOW, &|| false).expect("evaluation");
        let verdict = evaluation["decisions"].as_array().unwrap().iter().find(|each| each["id"] == "growthxx").unwrap()["verdict"].clone();
        assert_eq!(verdict, row["expected"]["verdict"], "{}", row["name"]);
        assert_eq!(expected[at]["lent"], row["expected"]["lent"], "{} (oracle)", row["name"]);
        let cycles = wait_for_cycles(&policy, &ledger, &waiters, NOW as u64);
        let named: Vec<Value> = cycles.iter().flat_map(|cycle| cycle["blocked"].as_array().unwrap().iter().map(|grant| grant["id"].clone())).collect();
        assert_eq!(Value::Array(named), row["expected"]["lent"], "{} (detector)", row["name"]);
    }
}

#[test]
fn of_the_runs_that_wait_only_for_growth_one_keeps_its_booking() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let policy = policy();
    for row in fixture["rivals"].as_array().unwrap() {
        let runs = row["runs"].as_array().unwrap();
        let ledger: Vec<Value> = runs.iter().enumerate().map(|(at, run)| grant(run["id"].as_str().unwrap().to_owned(), 10 + at as u64, run["reserved"].as_u64().unwrap(), run["observed"].as_u64().unwrap(), None, &run["lowSeconds"])).collect();
        let waiters: Vec<Value> = runs.iter().enumerate().map(|(at, run)| {
            let id = run["id"].as_str().unwrap();
            json!({"request": {"id": format!("growth-{id}"), "operation": "cargo-growth", "priority": run["priority"], "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": run["growthMegabytes"], "perJobMegabytes": 0, "cpuPerJob": 1, "label": format!("unit-growth:{id}")}, "arrivedAtMs": NOW - run["waitedSeconds"].as_f64().unwrap() * 1000., "pid": 90 + at, "startMs": 1})
        }).collect();
        let named: std::collections::BTreeSet<String> = wait_for_cycles(&policy, &ledger, &waiters, NOW as u64).iter().flat_map(|cycle| cycle["blocked"].as_array().unwrap().iter().map(|grant| grant["id"].as_str().unwrap().to_owned())).collect();
        for id in row["expected"]["lent"].as_array().unwrap() { assert!(named.contains(id.as_str().unwrap()), "{}", row["name"]); }
    }
}
