//! 💤️ The Rust evaluator books no cores for idle grants, exactly like the TypeScript evaluator and the hand-computed fixture.
//! @see ./🔣️.json
//! @see ./🟦️.ts
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};

const NOW: f64 = 1_000_000_000.;

#[test]
fn idle_holders_book_no_cores_and_busy_holders_do() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    policy["load"]["perCoreCeiling"] = fixture["perCoreCeiling"].clone();
    for row in fixture["cases"].as_array().unwrap() {
        let idle = row["observedMegabytes"] == 0;
        let ledger: Vec<Value> = (0..fixture["holders"].as_u64().unwrap()).map(|at| {
            let mut grant = json!({"id": format!("holder{at}xxxxxxx"), "operation": "command", "jobs": fixture["holderCpu"], "cpu": fixture["holderCpu"], "reservedMegabytes": fixture["holderReservedMegabytes"],
                "admittedAtMs": NOW - fixture["idleAgeMilliseconds"].as_f64().unwrap(), "observedMegabytes": row["observedMegabytes"], "pid": at + 10, "startMs": 1, "bootAtMs": 0});
            if idle { grant["lowSinceMs"] = json!(NOW - fixture["idleAgeMilliseconds"].as_f64().unwrap()); }
            grant
        }).collect();
        let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": fixture["cores"], "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": fixture["availableMegabytes"], "pressure": "normal",
            "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": fixture["busyCores"], "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &ledger);
        let waiters = vec![json!({"request": fixture["request"], "arrivedAtMs": NOW - 1000., "pid": 1, "startMs": 1})];
        let evaluation = evaluate(&policy, &host, &ledger, &waiters, NOW, &|| false).expect("evaluation");
        let decision = evaluation["decisions"].as_array().unwrap().iter().find(|row| row["id"] == fixture["request"]["id"]).unwrap();
        assert_eq!(decision["verdict"], "admit", "{}", row["name"]);
        assert_eq!(decision["jobs"], row["expectedJobs"], "{}", row["name"]);
    }
}
