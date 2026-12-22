//! 🛤️ The Rust evaluator decides the light lane vectors like the independent Python oracle and like the TypeScript evaluator: a small request starts at once on a saturated host, a heavy request never takes the lane, a policy without a lane decides as before.
//! @see ./🐍️.py
//! @see ./🧫️fixtures/🔣️.json
use semio_framework_capacity_decision::{evaluate, evaluate_with_charges, with_unmanaged};
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;

fn policy(fixture: &Value, lane: bool) -> Value {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    policy["memory"]["floorBasisPoints"] = json!(1250);
    let wait = policy["wait"].as_object_mut().unwrap();
    for name in ["backfillAllowanceMilliseconds", "backfillAssumedMilliseconds", "backfillFreezeMilliseconds"] { wait.remove(name); }
    wait.insert("headOfLineMilliseconds".into(), json!(60000));
    if lane { policy["lightLane"] = fixture["lane"].clone(); } else { policy.as_object_mut().unwrap().remove("lightLane"); }
    policy
}

fn oracle() -> Value {
    let script = format!("{}/../../../🧪️tests/🛤️light-lane/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    serde_json::from_slice(&done.stdout).unwrap()
}

fn decide_in(fixture: &Value, row: &Value, charges:bool) -> Value {
    let ledger: Vec<Value> = row["grants"].as_array().unwrap().iter().enumerate().map(|(at, grant)| {
        let mut value = json!({"id": format!("grant{at}xxxxxxxx"), "operation": "command", "jobs": 1, "cpu": 1, "reservedMegabytes": grant["reservedMegabytes"], "admittedAtMs": NOW - fixture["grantAgeSeconds"].as_f64().unwrap() * 1000., "observedMegabytes": grant["reservedMegabytes"], "pid": 1, "startMs": 1, "bootAtMs": 0});
        if grant["nested"] == true { value["nestedIn"] = json!("grant0xxxxxxxx"); }
        value
    }).collect();
    let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": row["availableMegabytes"], "pressure": row["pressure"], "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &ledger);
    let waiters: Vec<Value> = row["waiters"].as_array().unwrap().iter().enumerate().map(|(at, entry)| {
        let mut request = json!({"id": entry["id"], "operation": "command", "priority": "batch", "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": entry["megabytes"], "perJobMegabytes": 0, "cpuPerJob": 1});
        if entry["elastic"] == true { request["elastic"] = json!(true); }
        json!({"request": request, "arrivedAtMs": NOW - entry["waitedSeconds"].as_f64().unwrap() * 1000., "pid": at + 1, "startMs": 1})
    }).collect();
    let evaluate=if charges {evaluate_with_charges}else{evaluate};
    evaluate(&policy(fixture, row["lane"] == true), &host, &ledger, &waiters, NOW, &|| false).expect("evaluation")
}

fn decide(fixture: &Value, row: &Value) -> Value { decide_in(fixture,row,false) }

#[test]
fn charge_detail_excludes_the_prospective_lane_grant() {
    let fixture:Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let mut lanes=0;
    for row in fixture["cases"].as_array().unwrap() {
        let mut detailed=decide_in(&fixture,row,true);
        let charges=detailed.as_object_mut().unwrap().remove("grantCharges").unwrap();
        assert_eq!(detailed,decide(&fixture,row));
        lanes+=ids(&detailed,true).len();
        let roots=row["grants"].as_array().unwrap().iter().filter(|grant|grant["nested"]!=true).count();
        assert_eq!(charges["rows"].as_array().unwrap().len(),roots);
        assert!(charges["rows"].as_array().unwrap().iter().all(|row|row["basis"]=="grant"));
    }
    assert!(lanes>0);
}

fn ids(evaluation: &Value, only_lane: bool) -> Vec<String> {
    let mut ids: Vec<String> = evaluation["decisions"].as_array().unwrap().iter()
        .filter(|row| row["verdict"] == "admit" && (!only_lane || row["reason"] == "light-lane")).map(|row| row["id"].as_str().unwrap().to_owned()).collect();
    ids.sort();
    ids
}

#[test]
fn the_rust_evaluator_runs_the_light_lane_like_the_oracle_and_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let expected = oracle();
    for (row, want) in fixture["cases"].as_array().unwrap().iter().zip(expected.as_array().unwrap()) {
        let evaluation = decide(&fixture, row);
        let lane: Vec<String> = want["laneAdmits"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        assert_eq!(ids(&evaluation, true), lane, "{}", row["name"]);
        let mut all: Vec<String> = row["admitted"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        all.sort();
        assert_eq!(ids(&evaluation, false), all, "{}", row["name"]);
        let mut loans = Vec::new();
        for decision in evaluation["decisions"].as_array().unwrap().iter().filter(|decision| decision["reason"] == "lane-loan") {
            assert_eq!(decision["verdict"], "admit", "{}", row["name"]);
            assert_ne!(decision["trace"]["rule"], "lane-loan", "{}", row["name"]);
            loans.push(decision["id"].as_str().unwrap());
        }
        loans.sort_unstable();
        let mut expected_loans: Vec<&str> = row["loanAdmits"].as_array().into_iter().flatten().map(|id| id.as_str().unwrap()).collect();
        expected_loans.sort_unstable();
        assert_eq!(loans, expected_loans, "{}", row["name"]);
    }
}
