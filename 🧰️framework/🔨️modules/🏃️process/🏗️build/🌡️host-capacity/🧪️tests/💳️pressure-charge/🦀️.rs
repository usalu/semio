//! 💳️ The Rust admission reads the g1-server host like the TypeScript one: the pressure charge stops at `maximumBasisPoints` of the physical memory, so 19.2 GB of parked swap never reads as no memory at all.
//! @see ./🔣️.json
use semio_framework_capacity_decision::{admission_host, evaluate, with_unmanaged};
use serde_json::{json, Value};

#[test]
fn the_charge_stops_at_the_declared_share_of_the_memory() {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let vectors: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let policy = &build["hostCapacity"];
    assert_eq!(policy["memory"]["pressureCharge"]["maximumBasisPoints"], 750);
    let row = vectors["hosts"].as_array().unwrap().iter().find(|row| row["name"].as_str().unwrap().starts_with("g1-server")).unwrap();
    let seen = admission_host(policy, &row["host"]);
    assert_eq!(seen["availableMegabytes"].as_f64().unwrap(), 11400. - (32768_f64 * 750. / 10000.).floor());
    assert_eq!(seen["availableMegabytes"].as_f64().unwrap(), 8943.);
}

#[test]
fn an_idle_host_admits_the_waiter_that_fits_the_raw_memory_when_only_the_charge_made_it_wait() {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let vectors: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    policy.as_object_mut().unwrap().remove("lightLane");
    policy["memory"]["pressureCharge"].as_object_mut().unwrap().remove("maximumBasisPoints");
    let now = 1_800_000_000_000_f64;
    for row in vectors["guarantee"]["cases"].as_array().unwrap() {
        let mut sample = json!({"version": 1, "atMs": now, "platform": "linux", "openFiles": 100, "openFilesMaximum": 245760,"attachedImages": null, "swapOutMegabytesPerSecond": 0});
        for (key, value) in row["host"].as_object().unwrap() { sample[key] = value.clone(); }
        let ledger: Vec<Value> = row["grants"].as_array().cloned().unwrap_or_default().iter().enumerate().map(|(at, grant)| json!({"id": format!("grant{at}xxxxxxxx"), "operation": "command", "jobs": 1, "cpu": 1, "reservedMegabytes": grant["observedMegabytes"], "observedMegabytes": grant["observedMegabytes"], "admittedAtMs": now - 3_600_000., "pid": 1, "startMs": 1, "bootAtMs": 0})).collect();
        let waiter = json!({"request": {"id": "guarantee-waiter", "operation": "command", "priority": "batch", "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": 0, "perJobMegabytes": row["needMegabytes"], "cpuPerJob": 1}, "arrivedAtMs": now - 1_200_000., "pid": 2, "startMs": 1});
        let evaluation = evaluate(&policy, &with_unmanaged(&sample, &ledger), &ledger, &[waiter], now, &|| false).expect("evaluation");
        let decision = &evaluation["decisions"][0];
        assert_eq!(decision["verdict"], row["expected"]["verdict"], "{}", row["name"]);
        assert_eq!(decision["reason"], row["expected"]["reason"], "{}", row["name"]);
        assert_eq!(decision["reservedMegabytes"].as_f64(), row["expected"]["reservedMegabytes"].as_f64(), "{}", row["name"]);
    }
}

#[test]
fn the_charge_takes_back_only_what_the_sampler_credited() {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let vectors: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in vectors["uncredited"]["cases"].as_array().unwrap() {
        let mut host = vectors["uncredited"]["host"].clone();
        host["platform"] = row["platform"].clone();
        assert_eq!(admission_host(&build["hostCapacity"], &host)["availableMegabytes"].as_f64(), row["availableMegabytes"].as_f64(), "{}", row["platform"]);
    }
}
