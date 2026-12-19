//! 🎟️ The Rust evaluator lends an idle light lane like the independent Python oracle: the head whose least need fits only with the lane borrows it (reason `lane-loan`), a small request waits behind a running borrower (reason `queue-order`), a policy without a lane decides as before.
//! @see ./🐍️.py
//! @see ./🧫️fixtures/🔣️.json
//! @see ../../📏️decision/🛤️light-lane/🦀️.rs (`lend_lane`)
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;

fn policy(fixture: &Value, row: &Value) -> Value {
    let lane = row["lane"] == true;
    let topology = &row["topology"];
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    policy["memory"]["floorBasisPoints"] = if topology.is_null() { fixture["floorBasisPoints"].clone() } else { topology["floorBasisPoints"].clone() };
    policy["wait"]["headOfLineMilliseconds"] = json!(fixture["headOfLineSeconds"].as_f64().unwrap() * 1000.);
    if lane { policy["lightLane"] = if topology.is_null() { fixture["lane"].clone() } else { topology["lane"].clone() }; } else { policy.as_object_mut().unwrap().remove("lightLane"); }
    policy
}

fn oracle() -> Value {
    let script = format!("{}/../../../🧪️tests/🎟️lane-loan/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    serde_json::from_slice(&done.stdout).unwrap()
}

fn decide(fixture: &Value, row: &Value) -> Value {
    let ledger: Vec<Value> = row["grants"].as_array().unwrap().iter().enumerate().map(|(at, grant)| {
        let mut value = json!({"id": format!("grant{at}xxxxxxxx"), "operation": grant.get("operation").cloned().unwrap_or(json!("command")), "jobs": 1, "cpu": 1, "reservedMegabytes": grant["reservedMegabytes"], "admittedAtMs": NOW - fixture["grantAgeSeconds"].as_f64().unwrap() * 1000., "observedMegabytes": grant["reservedMegabytes"], "pid": 1000, "startMs": 1, "bootAtMs": 0});
        if grant["loan"] == true { value["admission"] = json!({"reason": "lane-loan", "rule": "room", "availableMegabytes": 0, "spareMegabytes": 0, "ahead": 0}); }
        value
    }).collect();
    let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": if row["topology"].is_null() { fixture["totalMegabytes"].clone() } else { row["topology"]["totalMegabytes"].clone() }, "availableMegabytes": row["availableMegabytes"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &ledger);
    let waiters: Vec<Value> = row["waiters"].as_array().unwrap().iter().enumerate().map(|(at, entry)| {
        let request = json!({"id": entry["id"], "operation": "command", "priority": if entry["lent"] == true { "lent" } else { "batch" }, "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": entry["megabytes"], "perJobMegabytes": 0, "cpuPerJob": 1});
        json!({"request": request, "arrivedAtMs": NOW - entry["waitedSeconds"].as_f64().unwrap() * 1000., "pid": at + 1, "startMs": 1})
    }).collect();
    evaluate(&policy(fixture, row), &host, &ledger, &waiters, NOW, &|| false).expect("evaluation")
}

fn ids(evaluation: &Value, reason: &str) -> Vec<String> {
    evaluation["decisions"].as_array().unwrap().iter().filter(|row| row["reason"] == reason).map(|row| row["id"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn the_rust_evaluator_lends_the_idle_lane_like_the_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let expected = oracle();
    for (row, want) in fixture["cases"].as_array().unwrap().iter().zip(expected.as_array().unwrap()) {
        let evaluation = decide(&fixture, row);
        let borrowers = ids(&evaluation, "lane-loan");
        let borrower: Vec<String> = want["borrower"].as_str().map(str::to_owned).into_iter().collect();
        assert_eq!(borrowers, borrower, "{}", row["name"]);
        for row in evaluation["decisions"].as_array().unwrap().iter().filter(|row| row["reason"] == "lane-loan") {
            assert_eq!(row["verdict"], "admit");
            assert_ne!(row["trace"]["rule"], "lane-loan");
        }
        let schema: Value = serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).unwrap();
        let listed: Vec<&str> = schema["definitions"]["Rule"]["enum"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        for row in evaluation["decisions"].as_array().unwrap().iter().filter(|row| row["verdict"] == "admit" && row["trace"].is_object()) {
            let rule = row["trace"]["rule"].as_str().expect("every trace names its rule");
            assert!(listed.contains(&rule), "{}: the rule {rule} is not in the schema `Rule`", row["id"]);
        }
        let lent: Vec<&str> = row["waiters"].as_array().unwrap().iter().filter(|entry| entry["lent"] == true).map(|entry| entry["id"].as_str().unwrap()).collect();
        let mut lent_admitted: Vec<String> = evaluation["decisions"].as_array().unwrap().iter().filter(|each| each["verdict"] == "admit" && lent.contains(&each["id"].as_str().unwrap())).map(|each| each["id"].as_str().unwrap().to_owned()).collect();
        lent_admitted.sort();
        let wanted_lent: Vec<String> = want["lentAdmits"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        assert_eq!(lent_admitted, wanted_lent, "{}", row["name"]);
        let mut queued = ids(&evaluation, "queue-order");
        queued.retain(|id| !lent.contains(&id.as_str()));
        queued.sort();
        let wanted: Vec<String> = want["queueOrder"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        assert_eq!(queued, wanted, "{}", row["name"]);
    }
}

#[test]
fn a_running_lane_borrower_does_not_take_the_lane_out_of_the_main_loop_a_second_time() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/withheld.json")).unwrap();
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let policy = build["hostCapacity"].clone();
    let borrower = json!({"id": "borrowerxxxxxx", "operation": "command", "jobs": 1, "cpu": 1, "reservedMegabytes": fixture["borrowerMegabytes"], "admittedAtMs": NOW - 5000., "observedMegabytes": fixture["borrowerMegabytes"], "priority": "batch", "pid": 1, "startMs": 1, "bootAtMs": 0, "admission": {"reason": "lane-loan", "rule": "room", "availableMegabytes": 0, "spareMegabytes": 0, "ahead": 0}});
    let ledger = vec![borrower];
    let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": fixture["availableMegabytes"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &ledger);
    let request = json!({"id": "quietxxxxxxxxxx", "operation": "run", "priority": "batch", "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": fixture["waiterMegabytes"], "perJobMegabytes": 0, "cpuPerJob": 1, "quiet": true});
    let waiters = vec![json!({"request": request, "arrivedAtMs": NOW - 1000., "pid": 2, "startMs": 1})];
    let evaluation = evaluate(&policy, &host, &ledger, &waiters, NOW, &|| false).expect("evaluation");
    assert_eq!(evaluation["decisions"][0]["verdict"], fixture["expect"]["verdict"]);
    assert_eq!(evaluation["decisions"][0]["reason"], fixture["expect"]["reason"]);
    assert_eq!(evaluation["headroomMegabytes"], fixture["expect"]["headroomMegabytes"]);
    assert_eq!(evaluation.get("laneMegabytes").cloned().unwrap_or(json!(0)), fixture["expect"]["laneWithheldMegabytes"]);
}
