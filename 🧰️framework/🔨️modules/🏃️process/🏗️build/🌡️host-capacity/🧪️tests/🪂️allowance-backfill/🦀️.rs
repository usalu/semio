//! 🪂️ The Rust evaluator decides the backfill allowance vectors (the live queue of 2026-12-09, the freeze bound, the sweeps) like the independent Python oracle and like the TypeScript evaluator.
//! @see ./🐍️.py
//! @see ./🧫️fixtures/🔣️.json
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;

fn shipped_policy() -> Value {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    policy["memory"]["floorBasisPoints"] = json!(1250);
    policy["wait"]["headOfLineMilliseconds"] = json!(60000);
    policy.as_object_mut().unwrap().remove("lightLane");
    let wait = policy["wait"].as_object_mut().unwrap();
    wait.remove("backfill");
    wait.insert("backfillAllowanceMilliseconds".into(), json!(600000));
    wait.insert("backfillFreezeMilliseconds".into(), json!(900000));
    policy
}

fn oracle() -> Value {
    let script = format!("{}/../../../🧪️tests/🪂️allowance-backfill/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    serde_json::from_slice(&done.stdout).unwrap()
}

fn admitted(policy: &Value, fixture: &Value, row: &Value) -> (Vec<u64>, bool) {
    let ledger: Vec<Value> = fixture["grants"].as_array().unwrap().iter().enumerate().map(|(at, megabytes)| json!({
        "id": format!("grant{at}xxxxxxxx"), "operation": "command", "jobs": 1, "cpu": 1, "reservedMegabytes": megabytes, "admittedAtMs": NOW - 900_000., "observedMegabytes": megabytes, "pid": 1, "startMs": 1, "bootAtMs": 0})).collect();
    let available = fixture["availableBySpare"][row["spareMegabytes"].as_u64().unwrap().to_string()].as_u64().unwrap();
    let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": available, "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &ledger);
    let request = |id: &str, megabytes: u64, extra: Option<u64>| {
        let mut request = json!({"operation": "command", "minimumJobs": 1, "cpuPerJob": 1, "id": id, "priority": "batch", "preferredJobs": 1, "fixedMegabytes": megabytes, "perJobMegabytes": 0});
        if let Some(seconds) = extra { request["expectedMilliseconds"] = json!(seconds * 1000); }
        request
    };
    let waited = row["headWaitedSeconds"].as_f64().unwrap();
    let mut waiters = vec![json!({"request": request("head", row["headMegabytes"].as_u64().unwrap(), None), "arrivedAtMs": NOW - waited * 1000., "pid": 1, "startMs": 1})];
    for (at, item) in row["stream"].as_array().unwrap().iter().enumerate() {
        waiters.push(json!({"request": request(&format!("later{at}xxxxxx"), item["megabytes"].as_u64().unwrap(), item["expectedSeconds"].as_u64()), "arrivedAtMs": NOW - (waited - 1. - at as f64) * 1000., "pid": 1, "startMs": 1}));
    }
    let evaluation = evaluate(policy, &host, &ledger, &waiters, NOW, &|| false).expect("evaluation");
    assert_eq!(evaluation["headroomMegabytes"], row["spareMegabytes"], "{}", row["name"]);
    let yes: Vec<&str> = evaluation["decisions"].as_array().unwrap().iter().filter(|row| row["verdict"] == "admit").map(|row| row["id"].as_str().unwrap()).collect();
    ((0..row["stream"].as_array().unwrap().len() as u64).filter(|at| yes.contains(&format!("later{at}xxxxxx").as_str())).collect(), yes.contains(&"head"))
}

#[test]
fn the_rust_evaluator_runs_the_allowed_requests_ahead_exactly_like_the_python_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let (policy, expected) = (shipped_policy(), oracle());
    let rows = fixture["cases"].as_array().unwrap();
    assert_eq!(rows.len(), expected["cases"].as_array().unwrap().len());
    for (row, want) in rows.iter().zip(expected["cases"].as_array().unwrap()) {
        let (ahead, head) = admitted(&policy, &fixture, row);
        assert_eq!(json!({"ahead": ahead, "head": head}), *want, "{}", row["name"]);
    }
}

#[test]
fn without_the_allowance_fields_only_the_far_head_bypass_runs_ahead_of_the_live_queue_head() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let mut policy = shipped_policy();
    for name in ["backfillAllowanceMilliseconds", "backfillAssumedMilliseconds", "backfillFreezeMilliseconds"] { policy["wait"].as_object_mut().unwrap().remove(name); }
    let (ahead, head) = admitted(&policy, &fixture, &fixture["cases"][0]);
    assert!(ahead.len() as u64 <= policy["wait"]["maximumBypasses"].as_u64().unwrap(), "at most maximumBypasses run ahead of a far head");
    assert_eq!((ahead, head), (vec![0], false));
    assert_eq!(admitted(&policy, &fixture, &fixture["cases"][1]), (vec![], false), "a near head keeps the line");
}

#[test]
fn the_queue_as_first_built_from_the_live_observation_equals_the_oracle_under_both_policies() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let (observed, expected) = (&fixture["asObserved"], oracle());
    for (at, row) in observed["cases"].as_array().unwrap().iter().enumerate() {
        let mut scene = fixture.clone();
        scene["grants"] = observed["grants"].clone();
        scene["availableBySpare"] = json!({ row["spareMegabytes"].as_u64().unwrap().to_string(): row["availableMegabytes"] });
        let mut classic = shipped_policy();
        for name in ["backfillAllowanceMilliseconds", "backfillAssumedMilliseconds", "backfillFreezeMilliseconds"] { classic["wait"].as_object_mut().unwrap().remove(name); }
        for (policy, key) in [(shipped_policy(), "allowance"), (classic, "classic")] {
            let (ahead, head) = admitted(&policy, &scene, row);
            assert_eq!(json!({"ahead": ahead, "head": head}), expected["observed"][at][key], "{} ({key})", row["name"]);
        }
    }
}
