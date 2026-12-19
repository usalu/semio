//! 🧗️ The Rust class ladder equals the shared vectors and the independent Python oracle (`🐍️.py`): classes, victim rank, class preemption, resume, serving charge and the heavy rule.
//! @see ./🧫️fixtures/🔣️.json
//! @see ./🟦️.ts
use semio_framework_capacity_decision::{evaluate, with_unmanaged, heavy_waiter, ladder_class, plan_class_preemption, resume_class_pause, serving_megabytes, victim_rank};
use serde_json::{json, Value};
use std::process::Command;

/// 🔢️ The value with every whole number written as an integer, so a computed 2.0 equals the 2 of the oracle.
fn whole(value: Value) -> Value {
    match value {
        Value::Number(number) => match number.as_f64() { Some(float) if float.fract() == 0. && float.abs() < 9e15 => json!(float as i64), _ => Value::Number(number) },
        Value::Array(rows) => Value::Array(rows.into_iter().map(whole).collect()),
        Value::Object(map) => Value::Object(map.into_iter().map(|(name, row)| (name, whole(row))).collect()),
        other => other,
    }
}

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn build() -> Value { serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap() }

fn policy() -> Value {
    let build = build();
    let mut policy = build["hostCapacity"].clone();
    policy
}

fn oracle() -> Value {
    let script = format!("{}/../../../🧪️tests/🧗️ladder/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    serde_json::from_slice(&done.stdout).unwrap()
}

#[test]
fn the_classes_and_the_victim_rank_equal_the_oracle() {
    let (fixture, expected) = (fixture(), oracle());
    for (at, row) in fixture["classes"].as_array().unwrap().iter().enumerate() {
        assert_eq!(whole(json!(ladder_class(row["priority"].as_str().unwrap()))), whole(expected["classes"][at].clone()), "{}", row["priority"]);
    }
    for (at, row) in fixture["victimRank"].as_array().unwrap().iter().enumerate() {
        assert_eq!(victim_rank(row["priority"].as_str(), row["operation"].as_str().unwrap()), expected["victimRank"][at].as_f64().unwrap(), "{}", row["operation"]);
    }
}

#[test]
fn the_class_preemption_and_the_resume_equal_the_oracle() {
    let (fixture, expected, policy) = (fixture(), oracle(), policy());
    let rule = &policy["wait"]["classPreempt"];
    for (at, row) in fixture["preempt"].as_array().unwrap().iter().enumerate() {
        assert_eq!(whole(plan_class_preemption(Some(rule), &row["facts"])), whole(expected["preempt"][at].clone()), "{}", row["name"]);
    }
    assert_eq!(whole(plan_class_preemption(None, &fixture["withoutRule"]["facts"])), whole(expected["withoutRule"].clone()));
    for (at, row) in fixture["resume"].as_array().unwrap().iter().enumerate() {
        assert_eq!(whole(resume_class_pause(rule, &row["facts"])), whole(expected["resume"][at].clone()), "{}", row["name"]);
    }
}

#[test]
fn the_serving_charge_and_the_heavy_rule_equal_the_oracle() {
    let (fixture, expected, policy) = (fixture(), oracle(), policy());
    for (at, row) in fixture["serving"].as_array().unwrap().iter().enumerate() {
        let source = &row["grant"];
        let mut grant = json!({"operation": "interactive-service", "reservedMegabytes": source["reserved"], "observedMegabytes": source.get("observed").cloned().unwrap_or(Value::Null)});
        if let Some(since) = source.get("servingSinceMs") { grant["servingSinceMs"] = since.clone(); }
        if let Some(booked) = source.get("rebuildBookedAtMs") { grant["rebuildBookedAtMs"] = booked.clone(); }
        let charged = serving_megabytes(&policy, &grant, source["nowMs"].as_f64().unwrap()).unwrap_or(source["reserved"].as_f64().unwrap());
        assert_eq!(whole(json!(charged)), whole(expected["serving"][at].clone()), "{}", row["name"]);
    }
    for (at, row) in fixture["heavy"].as_array().unwrap().iter().enumerate() {
        let source = &row["request"];
        let mut request = json!({"operation": source.get("operation").cloned().unwrap_or(json!("build")), "priority": source.get("priority").cloned().unwrap_or(json!("batch")), "preferredJobs": source["preferredJobs"], "fixedMegabytes": source["fixed"], "perJobMegabytes": source["perJob"]});
        if let Some(label) = source.get("label") { request["label"] = label.clone(); }
        let mut waiter = json!({"request": request});
        if row.get("upgrade").is_some() { waiter["upgrade"] = json!(true); }
        assert_eq!(json!(heavy_waiter(&policy, row["cap"].as_f64().unwrap(), &waiter, row.get("reachable").and_then(Value::as_f64).unwrap_or(f64::INFINITY))), expected["heavy"][at], "{}", row["name"]);
    }
}

fn scenario_policy(without_heavy: bool) -> Value {
    let build = build();
    let mut policy = build["hostCapacity"].clone();
    policy.as_object_mut().unwrap().remove("lightLane");
    let wait = policy["wait"].as_object_mut().unwrap();
    for name in ["farHeadBasisPoints", "farHeadMilliseconds"] { wait.remove(name); }
    if without_heavy { policy["wait"].as_object_mut().unwrap().remove("heavyBasisPoints"); }
    policy
}

#[test]
fn every_scenario_of_the_decision_equals_the_oracle() {
    const NOW: f64 = 1_000_000_000.;
    let (fixture, expected) = (fixture(), oracle());
    for (at, row) in fixture["scenarios"].as_array().unwrap().iter().enumerate() {
        let policy = scenario_policy(row.get("withoutHeavy").is_some());
        let ledger: Vec<Value> = row["grants"].as_array().into_iter().flatten().map(|each| {
            let mut grant = json!({"id": each["id"], "operation": "build", "jobs": 1, "cpu": 1, "reservedMegabytes": each["reserved"], "admittedAtMs": NOW - each["ageSeconds"].as_f64().unwrap() * 1000., "observedMegabytes": each["observed"], "pid": 1, "startMs": 1, "bootAtMs": 0});
            if each["heavy"] == true { grant["heavy"] = json!(true); }
            grant
        }).collect();
        let host = with_unmanaged(&json!({"version": 1, "atMs": NOW, "platform": "darwin", "cores": 10, "totalMegabytes": fixture["total"], "availableMegabytes": row["available"], "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null}), &ledger);
        let queue: Vec<Value> = row["waiters"].as_array().unwrap().iter().enumerate().map(|(index, each)| {
            let class = each["class"].as_str().unwrap();
            let request = json!({"id": each["id"], "operation": "build", "priority": if class == "critical" { "top" } else { class }, "minimumJobs": each.get("minimumJobs").cloned().unwrap_or(json!(1)), "preferredJobs": each.get("preferredJobs").cloned().unwrap_or(json!(1)), "fixedMegabytes": each["fixed"], "perJobMegabytes": each.get("perJob").cloned().unwrap_or(json!(0)), "cpuPerJob": 1});
            json!({"request": request, "arrivedAtMs": NOW - 1000. + index as f64, "pid": 1, "startMs": 1})
        }).collect();
        let evaluation = evaluate(&policy, &host, &ledger, &queue, NOW, &|| false).expect("evaluation");
        let mut played = serde_json::Map::new();
        for decision in evaluation["decisions"].as_array().unwrap() {
            let outcome = if decision["verdict"] == "admit" { json!({"verdict": "admit", "jobs": decision["jobs"], "reservedMegabytes": decision["reservedMegabytes"]}) } else { json!({"verdict": "wait", "reason": decision["reason"]}) };
            played.insert(decision["id"].as_str().unwrap().to_owned(), outcome);
        }
        assert_eq!(whole(Value::Object(played)), whole(expected["scenarios"][at].clone()), "{}", row["name"]);
    }
}
