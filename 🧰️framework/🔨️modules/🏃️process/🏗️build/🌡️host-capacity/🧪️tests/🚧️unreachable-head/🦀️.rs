//! 🚧️ The Rust evaluator never lets a head of the line that no host state can serve hold the line, like the shared vectors, the independent Python oracle and the TypeScript evaluator.
//! The policy is the pinned one of the TypeScript suites (`../📌️policy/🟦️.ts`): floor 12.5 percent, head of the line after 60 s, no backfill allowance, no backfill horizon, no light lane.
//! @see ./🧫️fixtures/🔣️.json
//! @see ./🟦️.ts
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;
const HOLDER: &str = "holder0000000001";

fn policy() -> Value {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    policy["memory"]["floorBasisPoints"] = json!(1250);
    let wait = policy["wait"].as_object_mut().unwrap();
    for name in ["backfill", "backfillAllowanceMilliseconds", "backfillAssumedMilliseconds", "backfillFreezeMilliseconds"] { wait.remove(name); }
    wait.insert("headOfLineMilliseconds".into(), json!(60000));
    policy.as_object_mut().unwrap().remove("lightLane");
    policy
}

fn floor(policy: &Value, total: f64) -> f64 {
    let memory = &policy["memory"];
    let basis = memory["floorBasisPoints"].as_f64().unwrap();
    total.min((total * basis / 10000.).floor().clamp(memory["floorMinimumMegabytes"].as_f64().unwrap(), memory["floorMaximumMegabytes"].as_f64().unwrap()))
}

fn request(id: &str, megabytes: &Value, label: Option<String>) -> Value {
    let mut row = json!({"id": id, "operation": "command", "priority": "batch", "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": megabytes, "perJobMegabytes": 0, "cpuPerJob": 1});
    if let Some(label) = label { row["label"] = json!(label); }
    row
}

fn played(fixture: &Value, row: &Value, waited_seconds: f64) -> Vec<String> {
    let policy = policy();
    let waited = waited_seconds * 1000.;
    let total = fixture["totalMegabytes"].as_f64().unwrap();
    let ledger = if row["holder"] == "present" { vec![json!({"id": HOLDER, "operation": "command", "jobs": 1, "cpu": 1, "reservedMegabytes": fixture["holderReservedMegabytes"], "admittedAtMs": NOW - 3_600_000., "observedMegabytes": fixture["holderReservedMegabytes"], "pid": 1, "startMs": 1, "bootAtMs": 0})] } else { vec![] };
    let available = floor(&policy, total) + row["roomMegabytes"].as_f64().unwrap();
    let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": total, "availableMegabytes": available, "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &ledger);
    let head = request("head", &row["headMegabytes"], None);
    let mut head_waiter = json!({"request": head, "arrivedAtMs": NOW - waited, "pid": 1, "startMs": 1});
    if let Some(seconds) = row["unreachableSeconds"].as_f64() { head_waiter["unreachableSinceMs"] = json!(NOW - seconds * 1000.); }
    let mut queue = vec![head_waiter];
    for small in row["smalls"].as_array().unwrap() {
        queue.push(json!({"request": request(small["id"].as_str().unwrap(), &small["megabytes"], None), "arrivedAtMs": NOW - waited + 1000., "pid": 1, "startMs": 1}));
    }
    let evaluation = evaluate(&policy, &host, &ledger, &queue, NOW, &|| false).expect("evaluation");
    let mut ids: Vec<String> = evaluation["decisions"].as_array().unwrap().iter().filter(|decision| decision["verdict"] == "admit" && decision["id"] != "head").map(|decision| decision["id"].as_str().unwrap().to_owned()).collect();
    ids.sort();
    ids
}

fn sorted(list: &Value) -> Vec<String> {
    let mut ids: Vec<String> = list.as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
    ids.sort();
    ids
}

#[test]
fn the_rust_evaluator_lets_no_unreachable_head_hold_the_line_like_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        for waited in fixture["waitedSeconds"].as_array().unwrap() {
            assert_eq!(played(&fixture, row, waited.as_f64().unwrap()), sorted(&row["admitted"]), "{} after {} s", row["name"], waited);
        }
    }
}

#[test]
fn the_shared_vectors_are_what_the_independent_python_oracle_derives() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let script = format!("{}/../../../🧪️tests/🚧️unreachable-head/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let expected: Vec<Vec<Vec<String>>> = serde_json::from_slice(&done.stdout).unwrap();
    for (row, per_wait) in fixture["cases"].as_array().unwrap().iter().zip(expected) {
        for mut ids in per_wait { ids.sort(); assert_eq!(ids, sorted(&row["admitted"]), "{}", row["name"]); }
    }
}
