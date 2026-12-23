//! 🧳️ The Rust evaluator decides every shared vector of the lent backfill like the independent Python oracle and the TypeScript evaluator: only the head of the waiting local requests and the lent units that run hold lent work back.
//! @see ./🐍️.py
//! @see ./🟦️.ts
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};

const NOW: f64 = 1_000_000_000.;

fn grant(megabytes: &Value, index: usize, priority: &str) -> Value {
    let operation = if priority == "lent" { "remote-execution" } else { "build" };
    json!({"id": format!("{priority}-grant-{index}"), "operation": operation, "jobs": 1, "cpu": 0, "reservedMegabytes": megabytes, "admittedAtMs": NOW - 3_600_000., "observedMegabytes": megabytes, "priority": priority, "pid": 1, "startMs": 1, "bootAtMs": 0})
}

fn waiter(id: String, megabytes: &Value, priority: &str, offset: usize) -> Value {
    json!({"request": {"id": id, "operation": "test", "priority": priority, "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": megabytes, "perJobMegabytes": 0, "cpuPerJob": 1}, "arrivedAtMs": NOW - 1000. + offset as f64, "pid": 1, "startMs": 1})
}

fn list(value: &Value) -> impl Iterator<Item = (usize, &Value)> {
    value.as_array().unwrap().iter().enumerate()
}

#[test]
fn every_lent_vector_equals_the_oracle() {
    let decision: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("./🔣️.json")).unwrap();
    let policy = &decision["policy"];
    for row in fixture["cases"].as_array().unwrap() {
        let ledger: Vec<Value> = list(&row["grants"]).map(|(index, megabytes)| grant(megabytes, index, "interactive")).chain(list(&row["running"]).map(|(index, megabytes)| grant(megabytes, index, "lent"))).collect();
        let queue: Vec<Value> = list(&row["locals"]).map(|(index, megabytes)| waiter(format!("local-{index}"), megabytes, "batch", index)).chain(list(&row["lents"]).map(|(index, megabytes)| waiter(format!("lent-{index}"), megabytes, "lent", 100 + index))).collect();
        let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": row["totalMegabytes"], "availableMegabytes": row["availableMegabytes"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": null, "openFiles": 1000, "openFilesMaximum": 200000, "attachedImages": null}), &ledger);
        let evaluation = evaluate(policy, &host, &ledger, &queue, NOW, &|| false).expect("evaluation");
        for (kind, expected) in [("local", &row["local"]), ("lent", &row["lent"])] {
            for (index, verdict) in list(expected) {
                let id = format!("{kind}-{index}");
                let answer = evaluation["decisions"].as_array().unwrap().iter().find(|decision| decision["id"] == id.as_str()).expect("decided");
                let outcome = if answer["verdict"] == "admit" { &answer["verdict"] } else { &answer["reason"] };
                assert_eq!(outcome, verdict, "{id} of {row}");
            }
        }
    }
}
