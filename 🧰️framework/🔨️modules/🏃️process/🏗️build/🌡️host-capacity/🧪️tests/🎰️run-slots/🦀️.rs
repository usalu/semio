//! 🧪️ The run slots of the Rust twin with the numbers of m08 (16 GB, floor 4096 MB, slots of 6144 MB): two trees at most, and none while the held footprints leave less than a slot.

use super::evaluate;
use serde_json::{json, Value};

fn policy() -> Value {
    let mut policy = serde_json::from_str::<Value>(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap()["hostCapacity"].clone();
    policy.as_object_mut().unwrap().remove("lightLane");
    policy
}

fn verdict(held: &[Value]) -> Value {
    let host = json!({"version":1,"atMs":1_000_000,"platform":"darwin","cores":16,"totalMegabytes":16384,"availableMegabytes":14000,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":0,"openFiles":1000,"openFilesMaximum":245760,"attachedImages":null});
    let waiter = json!({"request":{"id":"m08-run-1xxxxx","operation":"run","priority":"batch","minimumJobs":1,"preferredJobs":1,"fixedMegabytes":256,"perJobMegabytes":0,"cpuPerJob":1},"arrivedAtMs":999_001,"pid":1});
    evaluate(&policy(), &host, held, &[waiter], 1_000_000., &|| false).unwrap()["decisions"][0].clone()
}

fn tree(at: u32, observed: u32) -> Value {
    json!({"id":format!("m08-held-{at}xxxxx"),"operation":"run","jobs":1,"cpu":1,"reservedMegabytes":1920,"admittedAtMs":0,"observedMegabytes":observed,"pid":1,"bootAtMs":0})
}

#[test]
fn a_16_gb_host_admits_at_most_what_its_trees_leave_room_for() {
    assert_eq!(verdict(&[])["verdict"], "admit");
    assert_eq!(verdict(&[tree(1, 3700)])["verdict"], "admit");
    let full = verdict(&[tree(1, 3700), tree(2, 3700)]);
    assert_eq!((full["verdict"].as_str(), full["reason"].as_str()), (Some("wait"), Some("run-slots")));
    let grown = verdict(&[tree(1, 9000)]);
    assert_eq!((grown["verdict"].as_str(), grown["reason"].as_str()), (Some("wait"), Some("run-slots")));
}
