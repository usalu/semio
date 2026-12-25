//! 🧮️ The Rust evaluator admits the growth of the only running build as soon as it fits above the floor, like the TypeScript evaluator and the independent oracle.
//! @see ./🧫️fixtures/🔣️.json
//! @see ./🟦️.ts
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};

const NOW: f64 = 1_000_000_000.;
const HOLDER: &str = "holder0000000001";

#[test]
fn the_rust_evaluator_admits_the_growth_that_fits_above_the_floor_like_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let policy = build["hostCapacity"].clone();
    for row in fixture["cases"].as_array().unwrap() {
        let ledger = vec![json!({"id": HOLDER, "operation": "cargo", "jobs": 1, "cpu": 1, "reservedMegabytes": fixture["reservedMegabytes"], "admittedAtMs": NOW - 30_000., "observedMegabytes": row["observedMegabytes"], "priority": "batch", "pid": 1, "startMs": 1, "bootAtMs": 0})];
        let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": row["availableMegabytes"], "compressedMegabytes": fixture["compressedMegabytes"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760, "attachedImages": null}), &ledger);
        let queue = vec![json!({"request": {"id": "growth0000000001", "operation": "command", "label": format!("unit-growth:{HOLDER}"), "priority": "batch", "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": fixture["growthMegabytes"], "perJobMegabytes": 0, "cpuPerJob": 1}, "arrivedAtMs": NOW - 1000., "pid": 1, "startMs": 1})];
        let evaluation = evaluate(&policy, &host, &ledger, &queue, NOW, &|| false).expect("evaluation");
        let admitted = evaluation["decisions"].as_array().unwrap().iter().any(|decision| decision["id"] == "growth0000000001" && decision["verdict"] == "admit");
        assert_eq!(admitted, row["admitted"].as_bool().unwrap(), "{}", row["name"]);
    }
}
