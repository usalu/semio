use super::*;
use serde_json::json;

fn empty() -> Value {
    json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]})
}

#[test]
fn native_scheduler_fold_and_snapshot_match_the_neutral_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../📸️native-status/🔣️.json")).unwrap();
    let mut state = empty();
    for event in fixture["events"].as_array().unwrap() { store::apply(policy(), &mut state, event).unwrap(); }
    let snapshot = snapshot::project(&state, number(&fixture["now"]), number(&fixture["budget"])).unwrap();
    let keys = |field: &str| Value::Array(snapshot[field].as_array().unwrap().iter().map(|job| job["jobId"].clone()).collect());
    let running = &snapshot["running"][0];
    let expected = &fixture["expected"];
    assert_eq!(keys("queued"), expected["queued"]);
    assert_eq!(keys("finished"), expected["recorded"]);
    for field in ["agents", "waitedMs", "runMs"] { assert_eq!(running[field], expected[field]); }
    assert_eq!(running["progress"]["done"], 2);
    assert_eq!(running["stopping"], true);
    assert_eq!(snapshot["reservedMegabytes"], expected["reservedMegabytes"]);
    assert_eq!(snapshot::format(&snapshot, "en").unwrap()[0], expected["en"]);
}

#[test]
fn native_scheduler_returns_the_full_authored_queue_and_recent_finished_window() {
    let mut state = empty();
    for index in 0..number(&policy()["maxQueued"]) {
        let id = index.to_string();
        let request = json!({"type":"submitted","at":1,"jobId":id,"request":{"id":id,"agent":"a","workspace":"w","key":id,
            "class":"plan","priority":"agent","depth":0,"estimate":{"class":"plan","floorMegabytes":1,"limitMegabytes":1}}});
        store::apply(policy(), &mut state, &request).unwrap();
    }
    state["finished"] = Value::Array((0..number(&policy()["maxFinished"])).map(|job| json!({"jobId":job})).collect());
    let snapshot = snapshot::project(&state, 1, 4096).unwrap();
    let waiting = snapshot["queued"].as_array().unwrap();
    assert_eq!(waiting.len() as u64, number(&policy()["maxQueued"]));
    assert_eq!(number(&waiting.last().unwrap()["position"]), number(&policy()["maxQueued"]));
    assert_eq!(snapshot["finished"].as_array().unwrap().len() as u64, number(&store_protocol()["finishedRows"]));
}
