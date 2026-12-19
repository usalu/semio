//! 🚫 The Rust evaluator refuses a request that can never fit at its first decision like the independent Python oracle and the TypeScript evaluator: the limit is the memory beside the floor and the interactive reserve within the budget; at the limit the request is admitted, one megabyte more waits with the reason `never`.
//! @see ./🐍️.py
//! @see ./🔣️.json
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;

#[test]
fn a_request_that_can_never_fit_is_refused_at_once() {
    let vectors: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let policy = build["hostCapacity"].clone();
    let script = format!("{}/../../../🧪️tests/🚫️never-fits/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let rows: Vec<Value> = serde_json::from_slice(&done.stdout).unwrap();
    assert_eq!(rows.len(), vectors["hosts"].as_array().unwrap().len() * 2);
    for row in rows {
        let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": row["total"], "availableMegabytes": row["total"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &[]);
        let request = json!({"id": "neverfitsxxxxxx", "operation": vectors["operation"], "priority": "batch", "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": row["megabytes"], "minimumMegabytes": row["megabytes"], "perJobMegabytes": 0, "cpuPerJob": 1});
        let waiters = vec![json!({"request": request, "arrivedAtMs": NOW - 1., "pid": 2, "startMs": 1})];
        let evaluation = evaluate(&policy, &host, &[], &waiters, NOW, &|| false).expect("evaluation");
        assert_eq!(evaluation["decisions"][0]["verdict"], row["verdict"], "{row}");
        if !row["reason"].is_null() { assert_eq!(evaluation["decisions"][0]["reason"], row["reason"], "{row}"); }
    }
}
