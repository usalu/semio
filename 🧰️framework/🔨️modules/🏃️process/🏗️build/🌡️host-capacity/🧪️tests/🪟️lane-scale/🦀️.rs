//! 🪟 The Rust evaluator scales the light lane with the host like the independent Python oracle and the TypeScript evaluator: 1024 MB at 16 GB, 2048 MB at 32 and 64 GB, and a run of 2048 MB waits for exactly floor, lane and its own need.
//! @see ./🐍️.py
//! @see ./🔣️.json
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;

#[test]
fn a_run_waits_for_floor_the_host_scaled_lane_and_its_own_need() {
    let vectors: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let policy = build["hostCapacity"].clone();
    let script = format!("{}/../../../🧪️tests/🪟️lane-scale/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let rows: Vec<Value> = serde_json::from_slice(&done.stdout).unwrap();
    assert_eq!(rows.len(), vectors["hosts"].as_array().unwrap().len() * vectors["edges"].as_array().unwrap().len());
    for row in rows {
        let running = vec![json!({"id": "runningxxxxxx", "operation": vectors["running"]["operation"], "jobs": 1, "cpu": 1, "reservedMegabytes": vectors["running"]["megabytes"], "admittedAtMs": NOW - 5000., "observedMegabytes": vectors["running"]["megabytes"], "priority": "batch", "pid": 1, "startMs": 1, "bootAtMs": 0})];
        let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": row["total"], "availableMegabytes": row["available"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &running);
        let request = json!({"id": "readinessxxxxxx", "operation": vectors["request"]["operation"], "priority": "batch", "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": vectors["request"]["megabytes"], "perJobMegabytes": 0, "cpuPerJob": 1});
        let waiters = vec![json!({"request": request, "arrivedAtMs": NOW - 1000., "pid": 2, "startMs": 1})];
        let evaluation = evaluate(&policy, &host, &running, &waiters, NOW, &|| false).expect("evaluation");
        assert_eq!(evaluation["decisions"][0]["verdict"], row["verdict"], "{row}");
        if row["verdict"] == "wait" { assert_eq!(evaluation["laneMegabytes"], row["lane"], "{row}"); }
    }
}
