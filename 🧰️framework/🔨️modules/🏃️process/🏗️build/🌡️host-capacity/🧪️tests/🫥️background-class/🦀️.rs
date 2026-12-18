//! 🫥️ The Rust evaluator holds back the classes the schema names like the TypeScript evaluator and the independent Python oracle: a waiting `background` request never refuses the `lent` class, a waiting `batch` or `interactive` request does. The Rust evaluator answers `memory` where the TypeScript one answers `never` for a request no host could ever carry, so both count as one outcome here.
//! @see ./🐍️.py
//! @see ./🔣️.json
use semio_framework_capacity_decision::{evaluate, with_unmanaged};
use serde_json::{json, Value};

const NOW: u64 = 1_800_000_000_000;

fn normal(outcome: &str) -> String {
    if outcome == "never" { "memory".into() } else { outcome.into() }
}

#[test]
fn the_class_table_decides_every_stored_world_like_the_python_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let base: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let mut policy = base["policy"].clone();
    for (key, value) in fixture["policy"].as_object().unwrap() { policy["memory"][key] = value.clone(); }
    let waiter = |id: String, priority: &str, megabytes: &Value, at: u64| json!({"request":{"id":id,"operation":if priority == "lent" { "remote-execution" } else { "test" },"priority":priority,"minimumJobs":1,"preferredJobs":1,"fixedMegabytes":megabytes,"perJobMegabytes":0,"cpuPerJob":1},"arrivedAtMs":NOW - 10_000 + at,"pid":1,"startMs":1});
    let mut background = 0;
    for row in fixture["cases"].as_array().unwrap() {
        let ledger: Vec<Value> = row["grants"].as_array().unwrap().iter().enumerate().map(|(index, megabytes)| json!({"id":format!("grant-{index}"),"operation":"build","jobs":1,"cpu":0,"reservedMegabytes":megabytes,"admittedAtMs":NOW - 3_600_000,"observedMegabytes":megabytes,"priority":"interactive","pid":100,"startMs":1 + index,"bootAtMs":0})).collect();
        let locals = row["locals"].as_array().unwrap();
        let lents = row["lents"].as_array().unwrap();
        let mut queue: Vec<Value> = locals.iter().enumerate().map(|(index, pair)| waiter(format!("local-{index}"), pair[0].as_str().unwrap(), &pair[1], index as u64)).collect();
        for (index, megabytes) in lents.iter().enumerate() { queue.push(waiter(format!("lent-{index}"), "lent", megabytes, 100 + index as u64)); }
        let host = with_unmanaged(&json!({"version":1,"atMs":NOW,"platform":"darwin","cores":10,"totalMegabytes":row["totalMegabytes"],"availableMegabytes":row["availableMegabytes"],"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":null,"openFiles":1000,"openFilesMaximum":200000}), &ledger);
        let evaluation = evaluate(&policy, &host, &ledger, &queue, NOW as f64, &|| false).expect("an evaluation");
        let outcome = |id: String| {
            let decision = evaluation["decisions"].as_array().unwrap().iter().find(|each| each["id"] == id.as_str()).unwrap();
            if decision["verdict"] == "admit" { "admit".to_string() } else { normal(decision["reason"].as_str().unwrap()) }
        };
        let wanted = |name: &str| -> Vec<String> { row[name].as_array().unwrap().iter().map(|value| normal(value.as_str().unwrap())).collect() };
        assert_eq!((0..locals.len()).map(|index| outcome(format!("local-{index}"))).collect::<Vec<_>>(), wanted("local"), "{row}");
        assert_eq!((0..lents.len()).map(|index| outcome(format!("lent-{index}"))).collect::<Vec<_>>(), wanted("lent"), "{row}");
        if locals.iter().any(|pair| pair[0] == "background") && locals.iter().all(|pair| pair[0] == "background" || pair[0] == "speculative") {
            background += 1;
            assert!(!wanted("lent").contains(&"queue-order".to_string()), "{row}");
        }
    }
    assert!(background > 200, "{background}");
}
