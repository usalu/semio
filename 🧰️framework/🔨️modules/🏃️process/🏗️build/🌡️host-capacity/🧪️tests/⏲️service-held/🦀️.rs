//! ⏲️ Rust twin of the bounded wait: what a request can count on while long-lived services keep their memory, and when the time spent on them is up, equal the independent Python model (`expected.json` is its output).
//! @see ./🟦️.ts
//! @see ./🐍️.py
use semio_framework_capacity_decision::{floor, service_held::{blocked, hold, Clock}};
use serde_json::{json, Value};

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }
fn expected() -> Value { serde_json::from_str(include_str!("expected.json")).unwrap() }
fn shipped() -> Value { serde_json::from_str::<Value>(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap()["hostCapacity"].clone() }

fn grant(row: &Value) -> Value { let mut out = row.clone(); out["jobs"] = row["jobs"].as_u64().unwrap_or(1).into(); out }

fn host(total: u64, foreign: u64, grants: &[Value]) -> Value {
    let used: u64 = grants.iter().map(|row| row["observedMegabytes"].as_u64().unwrap()).sum();
    json!({"totalMegabytes":total,"availableMegabytes":total - foreign - used})
}

fn foreign(spec: &Value, second: u64) -> u64 {
    let mut value = spec["baseMegabytes"].as_u64().unwrap();
    let peaks = &spec["peaks"];
    if let (Some(first), Some(every), Some(length)) = (peaks["firstSecond"].as_u64(), peaks["everySeconds"].as_u64(), peaks["lengthSeconds"].as_u64()) {
        if second >= first && (second - first) % every < length { value = peaks["megabytes"].as_u64().unwrap(); }
    }
    if spec["settle"]["fromSecond"].as_u64().is_some_and(|from| second >= from) { value = spec["settle"]["megabytes"].as_u64().unwrap(); }
    value
}

#[test]
fn the_shipped_policy_declares_what_the_model_assumes() {
    let (model, policy) = (fixture(), shipped());
    for key in ["floorBasisPoints", "floorMinimumMegabytes", "floorMaximumMegabytes", "budgetBasisPoints"] { assert_eq!(policy["memory"][key], model["policy"]["memory"][key], "{key}"); }
    for key in ["heartbeatMilliseconds", "unreachableMilliseconds", "serviceHeldMilliseconds", "longLivedOperations"] { assert_eq!(policy["wait"][key], model["policy"]["wait"][key], "{key}"); }
}

#[test]
fn what_could_free_up_without_the_services_equals_the_oracle() {
    let (model, answers, policy) = (fixture(), expected(), shipped());
    for (case, answer) in model["holds"].as_array().unwrap().iter().zip(answers["holds"].as_array().unwrap()) {
        let grants: Vec<Value> = case["grants"].as_array().unwrap().iter().map(grant).collect();
        let sample = host(case["totalMegabytes"].as_u64().unwrap(), case["foreignMegabytes"].as_u64().unwrap(), &grants);
        let level = floor(&policy, case["totalMegabytes"].as_f64().unwrap());
        let found = hold(&policy, &sample, &grants, level);
        assert_eq!(level, answer["floor"].as_f64().unwrap(), "{}", case["name"]);
        assert_eq!(found.soon, answer["soon"].as_f64().unwrap(), "{}", case["name"]);
        assert_eq!(found.held, answer["held"].as_f64().unwrap(), "{}", case["name"]);
        assert_eq!(blocked(&found, case["least"].as_f64().unwrap()), answer["blocked"] == true, "{}", case["name"]);
        let holders: Vec<Value> = found.holders.iter().map(|row| json!({"label":row.label,"jobs":row.jobs,"megabytes":row.megabytes as u64})).collect();
        assert_eq!(Value::Array(holders), answer["holders"], "{}", case["name"]);
    }
}

#[test]
fn the_time_spent_on_services_is_summed_over_the_whole_wait_and_equals_the_oracle() {
    let (model, answers, policy) = (fixture(), expected(), shipped());
    let (limit, cap) = (policy["wait"]["serviceHeldMilliseconds"].as_u64().unwrap(), policy["wait"]["heartbeatMilliseconds"].as_u64().unwrap());
    for scenario in model["scenarios"].as_array().unwrap() {
        let (name, total, least) = (scenario["name"].as_str().unwrap(), scenario["totalMegabytes"].as_u64().unwrap(), scenario["least"].as_f64().unwrap());
        let answer = &answers["scenarios"][name]["bounded"];
        let level = floor(&policy, total as f64);
        let (mut clock, mut refused) = (Clock::default(), None);
        for second in (0..scenario["horizonSeconds"].as_u64().unwrap()).step_by(scenario["tickSeconds"].as_u64().unwrap() as usize) {
            let grants: Vec<Value> = scenario["grants"].as_array().unwrap().iter()
                .filter(|row| row["fromSecond"].as_u64().unwrap() <= second && row["toSecond"].as_u64().is_none_or(|to| second < to)).map(grant).collect();
            let sample = host(total, foreign(&scenario["foreign"], second), &grants);
            let budget = (total as f64 - level).max(0.);
            let room = (sample["availableMegabytes"].as_f64().unwrap() - level).min(budget - grants.iter().map(|row| row["reservedMegabytes"].as_f64().unwrap()).sum::<f64>());
            if least <= room { break; }
            let on_services = blocked(&hold(&policy, &sample, &grants, level), least);
            let spent = clock.advance(on_services, second * 1000, cap);
            if on_services && spent >= limit { refused = Some(second); break; }
        }
        match answer["rule"].as_str() {
            Some("service-held") => assert_eq!(refused, answer["refusedAtSecond"].as_u64(), "{name}"),
            Some(_) => assert!(refused.is_none_or(|second| second >= answer["refusedAtSecond"].as_u64().unwrap()), "{name}: the service limit must not fire before the faster rule"),
            None => assert_eq!(refused, None, "{name}"),
        }
    }
}
