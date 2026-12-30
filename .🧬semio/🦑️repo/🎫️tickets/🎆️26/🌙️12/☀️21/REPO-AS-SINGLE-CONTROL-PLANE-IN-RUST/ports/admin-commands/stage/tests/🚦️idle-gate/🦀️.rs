use super::{scheduled, warden_holds};
use serde_json::{json, Value};

#[test]
fn the_warden_holds_like_typescript_and_the_scheduler_jobs_keep_their_agents() {
    let cases: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let answers: Value = serde_json::from_str(include_str!("📌️answers.json")).unwrap();
    let smallest = answers["smallest"].as_u64().unwrap();
    let found: Vec<bool> = cases["states"].as_array().unwrap().iter().map(|state| warden_holds((!state.is_null()).then_some(state), smallest)).collect();
    assert_eq!(json!(found), answers["holds"]);
    assert_eq!(scheduled(&cases["scheduler"]), json!({ "running": [{ "priority": "normal", "agents": ["a", "compile-health"] }], "queued": [{ "priority": "background", "agents": [] }] }));
}
