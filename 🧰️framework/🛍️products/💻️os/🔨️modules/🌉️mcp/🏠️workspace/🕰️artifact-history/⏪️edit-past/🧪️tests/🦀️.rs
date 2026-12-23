//! 🔬️ The `editPast` drive over the language-agnostic fixture: which verbs run for which answers of the guest.

use super::*;

struct Scripted {
    sessions: std::collections::VecDeque<Value>,
    ran: Vec<String>,
}

impl PastEditGuest for Scripted {
    fn verb(&mut self, verb: &str, _input: Value) -> Result<(), GatewayError> {
        self.ran.push(verb.trim_start_matches("historyEdit").to_string());
        Ok(())
    }

    fn session(&mut self) -> Result<Value, GatewayError> {
        Ok(self.sessions.pop_front().unwrap_or(Value::Null))
    }
}

#[test]
fn the_verbs_run_as_the_fixture_says_and_every_refusal_closes_the_session() {
    let cases: Value = serde_json::from_str(include_str!("🧫️fixtures/edit-past.json")).expect("fixture");
    for case in cases.as_array().expect("cases") {
        let mut guest = Scripted { sessions: case["sessions"].as_array().expect("sessions").iter().cloned().collect(), ran: Vec::new() };
        let inputs = [json!({ "path": "/dx", "value": 2 })];
        let reason = drive(&mut guest, &PastEdit { mutation_id: "m-1", inputs: &inputs, name: "Moved" }).expect("drive");
        assert_eq!(json!(guest.ran), case["ran"], "{}", case["id"]);
        assert_eq!(reason.map_or(Value::Null, |reason| reason["code"].clone()), case["reason"], "{}", case["id"]);
    }
}

#[test]
fn an_edit_is_named_by_the_entry_that_wrote_it() {
    let entries = [json!({ "editId": "e-1", "mutations": [{ "mutationId": "m-1", "opIndex": 0 }, { "mutationId": "m-2", "opIndex": 1 }] })];
    assert_eq!(mutation_of(&entries, "e-1", 1).expect("listed"), "m-2");
    assert!(mutation_of(&entries, "e-1", 2).is_err());
    assert!(mutation_of(&entries, "e-2", 0).is_err());
}
