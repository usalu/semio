//! 🔓️ The Rust evaluator never parks the follow-up of a lane-loan borrower's own process and parks the small requests of other processes for at most `wait.agingMilliseconds`, like the independent Python oracle and the TypeScript evaluator.
//! @see ./🐍️.py
//! @see ./🧫️fixtures/🔣️.json
//! @see ../../📏️decision/🛤️light-lane/🦀️.rs (`light_lane`, `lend_lane`)
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;

fn policy() -> Value {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    policy["lightLane"] = json!({"megabytes": 2048, "maximumRequestMegabytes": 1024});
    policy
}

fn scaled() -> Value {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    build["hostCapacity"].clone()
}

fn oracle() -> Vec<Vec<String>> {
    let script = format!("{}/../../../🧪️tests/🔓️loan-hold/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    serde_json::from_slice(&done.stdout).unwrap()
}

fn decide(fixture: &Value, row: &Value, policy: &Value) -> Vec<Value> {
    let mut borrower = fixture["borrower"].clone();
    if let Some(over) = row["borrower"].as_object() { for (key, value) in over { borrower[key] = value.clone(); } }
    let policy = &if row["scaled"] == true { scaled() } else { policy.clone() };
    let mut grant = json!({"id": borrower["id"], "operation": "command", "jobs": 1, "cpu": 1, "reservedMegabytes": borrower["reservedMegabytes"], "admittedAtMs": NOW - borrower["ageSeconds"].as_f64().unwrap() * 1000., "observedMegabytes": borrower["observedMegabytes"], "pid": borrower["pid"], "startMs": 1, "bootAtMs": 0});
    if row["loan"] == true { grant["admission"] = json!({"reason": "lane-loan", "rule": "room", "availableMegabytes": 0, "spareMegabytes": 0, "ahead": 0}); }
    let ledger = vec![grant];
    let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": row["availableMegabytes"].as_f64().map_or(fixture["availableMegabytes"].clone(), |value| json!(value)), "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &ledger);
    let waiters: Vec<Value> = row["waiters"].as_array().unwrap().iter().map(|entry| {
        let mut request = json!({"id": entry["id"], "operation": entry["operation"], "priority": entry["priority"], "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": entry["megabytes"], "perJobMegabytes": 0, "cpuPerJob": 1});
        if entry["minimumMegabytes"].is_number() { request["minimumMegabytes"] = entry["minimumMegabytes"].clone(); }
        json!({"request": request, "arrivedAtMs": NOW - entry["waitedSeconds"].as_f64().unwrap() * 1000., "pid": entry["pid"], "startMs": 1})
    }).collect();
    evaluate(policy, &host, &ledger, &waiters, NOW, &|| false).expect("evaluation")["decisions"].as_array().unwrap().clone()
}

fn check(row: &Value, decisions: &[Value], wanted: &[String]) {
    for (entry, want) in row["waiters"].as_array().unwrap().iter().zip(wanted) {
        let decision = decisions.iter().find(|candidate| candidate["id"] == entry["id"]).expect("a decision per waiter");
        let label = format!("{}: {}", row["name"], entry["id"]);
        let (verdict, reason) = (decision["verdict"].as_str().unwrap(), decision["reason"].as_str().unwrap());
        match want.as_str() {
            "light-lane" => assert_eq!((verdict, reason), ("admit", "light-lane"), "{label}"),
            "queue-order" => assert_eq!((verdict, reason), ("wait", "queue-order"), "{label}"),
            "admit" => { assert_eq!(verdict, "admit", "{label}"); assert_ne!(reason, "queue-order", "{label}"); }
            _ => assert_eq!((verdict, reason), ("wait", "memory"), "{label}"),
        }
    }
}

#[test]
fn the_rust_evaluator_never_parks_the_own_follow_up_and_bounds_the_loan_hold_like_the_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let policy = policy();
    for (row, wanted) in fixture["cases"].as_array().unwrap().iter().zip(oracle()) {
        check(row, &decide(&fixture, row, &policy), &wanted);
    }
}

#[test]
fn the_loan_hold_is_bounded_once_every_request_waited_the_aging_bound() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let policy = policy();
    let aging = policy["wait"]["agingMilliseconds"].as_f64().unwrap() / 1000.;
    for row in fixture["cases"].as_array().unwrap() {
        let mut aged = row.clone();
        for entry in aged["waiters"].as_array_mut().unwrap() { entry["waitedSeconds"] = json!(entry["waitedSeconds"].as_f64().unwrap().max(aging)); }
        let parked: Vec<Value> = decide(&fixture, &aged, &policy).into_iter().filter(|decision| decision["reason"] == "queue-order").collect();
        assert!(parked.is_empty(), "{}", row["name"]);
    }
}
