//! ⏳️ Rust twin of the wait estimate: the estimate, its basis and the grant it waits for equal the independent Python model (`expected.json` is its output).
//! @see ./🟦️.ts
use semio_framework_capacity_decision::wait_reports;
use serde_json::{json, Value};

#[test]
fn the_estimate_of_a_waiting_request_equals_the_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures.json")).unwrap();
    let expected: Value = serde_json::from_str(include_str!("expected.json")).unwrap();
    let policy = serde_json::from_str::<Value>(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap()["hostCapacity"].clone();
    let now = fixture["nowMs"].as_f64().unwrap();
    let grants: Vec<Value> = fixture["grants"].as_array().unwrap().iter().map(|row| {
        let mut grant = json!({"operation":"cargo","jobs":1,"reservedMegabytes":row["observedMegabytes"],"startMs":1,"bootAtMs":1});
        for (key, value) in row.as_object().unwrap() { grant[key] = value.clone(); }
        grant
    }).collect();
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let id = format!("ask-{index}xxxxxxxxxx");
        let waiter = json!({"request":{"id":id,"operation":"cargo","priority":"batch","minimumJobs":1,"preferredJobs":1,"fixedMegabytes":case["need"],"perJobMegabytes":0,"cpuPerJob":1},"arrivedAtMs":now - 60000.,"pid":99,"startMs":1});
        let ahead: Vec<Value> = case["aheadMegabytes"].as_array().cloned().unwrap_or_default();
        let evaluation = json!({"floorMegabytes":4096,"unrealizedMegabytes":0,"headroomMegabytes":case["headroom"],"binding":"available","loadRoom":null,"reachableMegabytes":0,
            "decisions":ahead.iter().enumerate().map(|(at, megabytes)| json!({"id":format!("ahead-{at}xxxxxxxxxx"),"verdict":"admit","jobs":1,"reservedMegabytes":megabytes,"reason":"fits"})).chain([json!({"id":id,"verdict":"wait","jobs":0,"reservedMegabytes":0,"reason":case["reason"]})]).collect::<Vec<Value>>()});
        let reports = wait_reports(&policy, &json!({"totalMegabytes":32768}), &grants, &[waiter], &evaluation, now);
        let (report, answer) = (&reports[0], &expected[index]);
        assert_eq!(report["etaMilliseconds"], answer["eta"], "{}", case["name"]);
        assert_eq!(report["basis"], answer["basis"], "{}", case["name"]);
        let by = answer["by"].as_str().map(|id| fixture["grants"].as_array().unwrap().iter().find(|row| row["id"] == id).and_then(|row| row["label"].as_str()).map_or_else(|| format!("cargo {}", &id[..6]), str::to_owned));
        assert_eq!(report["releasedBy"]["label"].as_str().map(str::to_owned), by, "{}", case["name"]);
        assert_eq!(report["waitedMilliseconds"], 60000);
    }
}
