//! 🎢️ Rust twin of the ramp slots and of the charge of a never measured grant: both equal the independent Python model (`expected.json` is its output).
//! @see ./🟦️.ts
use semio_framework_capacity_decision::{committed_megabytes, evaluate};
use serde_json::{json, Value};

fn shipped() -> Value {
    serde_json::from_str::<Value>(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap()["hostCapacity"].clone()
}

#[test]
fn a_grant_that_was_never_measured_is_charged_the_bound_of_the_unobserved_rule() {
    let sample: Value = serde_json::from_str(include_str!("🧫️live-sample.json")).unwrap();
    let expected: Value = serde_json::from_str(include_str!("expected.json")).unwrap();
    let policy = shipped();
    let now = sample["host"]["atMs"].as_f64().unwrap();
    let measured = expected["unmeasured"].as_object().unwrap();
    assert!(measured.len() >= 3);
    for grant in sample["grants"].as_array().unwrap().iter().filter(|grant| measured.contains_key(grant["id"].as_str().unwrap())) {
        assert_eq!(committed_megabytes(&policy["memory"], 0., grant, now), measured[grant["id"].as_str().unwrap()].as_f64().unwrap(), "{}", grant["id"]);
    }
}

#[test]
fn a_request_that_asks_for_a_ramp_slot_is_served_while_the_memory_fits() {
    let mut policy = shipped();
    policy.as_object_mut().unwrap().remove("lightLane");
    let now = 1_000_000.;
    let host = json!({"version":1,"atMs":now,"platform":"darwin","cores":10,"totalMegabytes":32768,"availableMegabytes":30000,"unmanagedMegabytes":1000,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":1,"openFiles":0,"openFilesMaximum":1000,"attachedImages":null});
    let rampers: Vec<Value> = (0..3).map(|at| json!({"id":format!("ramper-{at}xxxxxxxx"),"operation":"cargo","jobs":1,"cpu":1,"reservedMegabytes":1500,"observedMegabytes":700,
        "admittedAtMs":now - 60000.,"rampMilliseconds":300000,"rampSlot":true,"pid":at + 1,"startMs":1,"bootAtMs":1})).collect();
    let waiter = json!({"request":{"id":"ramp-slot-asker","operation":"cargo","priority":"batch","minimumJobs":1,"preferredJobs":1,"fixedMegabytes":500,"perJobMegabytes":500,"cpuPerJob":1,"rampSlot":true},"arrivedAtMs":now - 1000.,"pid":9,"startMs":1});
    let served = evaluate(&policy, &host, &rampers, &[waiter.clone()], now, &|| false).unwrap();
    assert_eq!(served["decisions"][0]["verdict"], "admit");
    let mut single = policy.clone();
    single["gates"]["cargo"]["megabytes"] = json!(28672);
    let refused = evaluate(&single, &host, &rampers, &[waiter], now, &|| false).unwrap();
    assert_eq!((refused["decisions"][0]["verdict"].as_str(), refused["decisions"][0]["reason"].as_str()), (Some("wait"), Some("ramp")));
}
