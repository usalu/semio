//! 🛠️ The Rust evaluator decides the install class like the shared vectors and the TypeScript evaluator: an install request starts on reserved-but-unobserved memory and is served first, an ordinary request of the same size waits.
//! @see ./🧫️fixtures/🔣️.json
use semio_framework_capacity_decision::{evaluate, install_top, with_unmanaged};
use serde_json::{json, Value};
use std::process::Command;

const NOW: f64 = 1_000_000_000.;

fn policy() -> Value {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    policy["memory"]["floorBasisPoints"] = json!(1250);
    let wait = policy["wait"].as_object_mut().unwrap();
    for name in ["backfillAllowanceMilliseconds", "backfillAssumedMilliseconds", "backfillFreezeMilliseconds"] { wait.remove(name); }
    wait.insert("headOfLineMilliseconds".into(), json!(60000));
    policy.as_object_mut().unwrap().remove("lightLane");
    policy
}

fn queue(row: &Value) -> Vec<Value> {
    row["waiters"].as_array().unwrap().iter().enumerate().map(|(at, entry)| {
        let mut request = json!({"id": entry["id"], "operation": "command", "priority": "batch", "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": entry["megabytes"], "perJobMegabytes": 0, "cpuPerJob": 1});
        if entry["install"] == true { request["install"] = json!(true); }
        json!({"request": request, "arrivedAtMs": NOW - entry["waitedSeconds"].as_f64().unwrap() * 1000., "pid": at + 1, "startMs": 1})
    }).collect()
}

#[test]
fn the_rust_evaluator_serves_the_install_class_like_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let ledger: Vec<Value> = row["grants"].as_array().unwrap().iter().enumerate().map(|(at, grant)| { let mut row=json!({"id": format!("grant{at}xxxxxxxx"), "operation": "command", "jobs": 1, "cpu": 1, "reservedMegabytes": grant["reservedMegabytes"], "admittedAtMs": NOW - fixture["grantAgeSeconds"].as_f64().unwrap() * 1000., "observedMegabytes": null, "pid": 1, "startMs": 1, "bootAtMs": 0}); if grant["footprintUnknown"]==true {row["footprintUnknown"]=true.into();} row }).collect();
        let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": row["availableMegabytes"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &ledger);
        let evaluation = evaluate(&policy(), &host, &ledger, &queue(row), NOW, &|| false).expect("evaluation");
        let mut started: Vec<String> = evaluation["decisions"].as_array().unwrap().iter().filter(|decision| decision["verdict"] == "admit").map(|decision| decision["id"].as_str().unwrap().to_owned()).collect();
        started.sort();
        let mut want: Vec<String> = row["admitted"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        want.sort();
        assert_eq!(started, want, "{}", row["name"]);
    }
}

#[test]
fn the_shared_vectors_are_what_the_independent_python_oracle_derives() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let path = std::env::temp_dir().join(format!("semio-install-priority-policy-{}.json", std::process::id()));
    std::fs::write(&path, json!({"hostCapacity": policy()}).to_string()).unwrap();
    let script = format!("{}/../../../🧪️tests/🛠️install-priority/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script, path.to_str().unwrap()]).output().expect("python3");
    std::fs::remove_file(&path).ok();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let expected: Vec<Vec<String>> = serde_json::from_slice(&done.stdout).unwrap();
    for (row, want) in fixture["cases"].as_array().unwrap().iter().zip(expected) {
        let mut stored: Vec<String> = row["admitted"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        stored.sort();
        assert_eq!(stored, want, "{}", row["name"]);
    }
}

#[test]
fn an_install_request_becomes_top_and_nothing_else_changes() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let marked = install_top(&queue(&fixture["cases"][1]));
    assert_eq!(marked.iter().map(|row| row["request"]["priority"].as_str().unwrap()).collect::<Vec<_>>(), vec!["batch", "top"]);
}

#[test]
fn a_loaded_host_cuts_an_ordinary_request_but_never_the_install_request() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let row = &fixture["loadCase"];
    let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": row["cores"], "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": row["availableMegabytes"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": row["load"], "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &[]);
    let jobs = |install: bool| {
        let mut request = json!({"id": "x", "operation": "command", "priority": "batch", "minimumJobs": 1, "preferredJobs": row["jobs"], "fixedMegabytes": row["megabytes"], "perJobMegabytes": 0, "cpuPerJob": 1});
        if install { request["install"] = json!(true); }
        let queue = vec![json!({"request": request, "arrivedAtMs": NOW - 1000., "pid": 1, "startMs": 1})];
        let evaluation = evaluate(&policy(), &host, &[], &queue, NOW, &|| false).expect("evaluation");
        evaluation["decisions"].as_array().unwrap().iter().find(|decision| decision["verdict"] == "admit").map(|decision| decision["jobs"].as_i64().unwrap())
    };
    assert_eq!(jobs(false), row["ordinaryJobs"].as_i64());
    assert_eq!(jobs(true), row["installJobs"].as_i64());
}
