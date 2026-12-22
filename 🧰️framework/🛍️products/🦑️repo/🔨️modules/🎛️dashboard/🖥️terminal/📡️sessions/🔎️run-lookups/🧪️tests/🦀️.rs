//! 🔎️ What a task keeps of its run across daemon updates, and how often a run is looked up.

use super::*;
use crate::sessions::Sessions;
use serde_json::Value;

fn session(row: &Value) -> SessionInfo {
    SessionInfo {
        session_id: "task".into(), status: SessionStatus::Running, incarnation: row["incarnation"].as_str().unwrap().into(),
        started_ms: row["startedMs"].as_u64().unwrap(), run_id: row["runId"].as_str().map(str::to_owned), ..Default::default()
    }
}

#[test]
fn a_task_keeps_its_run_only_while_it_is_the_same_process() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["updates"].as_array().unwrap() {
        let mut sessions = Sessions::default();
        sessions.insert("task".into(), session(&row["previous"]));
        sessions.insert("task".into(), session(&row["next"]));
        assert_eq!(sessions.get("task").unwrap().run_id.as_deref(), row["expected"].as_str(), "{row}");
    }
}

#[test]
fn a_run_is_looked_up_a_bounded_number_of_times_per_incarnation() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut lookups = RunLookups::default();
    let mut task = session(&fixture["updates"][0]["next"]);
    let mut now = Instant::now();
    assert!(lookups.due(&task, now));
    assert!(!lookups.due(&task, now));
    let attempts = 1 + std::iter::from_fn(|| { now += Duration::from_secs(60); lookups.due(&task, now).then_some(()) }).count();
    assert_eq!(attempts as u64, fixture["attempts"].as_u64().unwrap());
    task.incarnation = "instance-9-9-9".into();
    assert!(lookups.due(&task, now));
}
