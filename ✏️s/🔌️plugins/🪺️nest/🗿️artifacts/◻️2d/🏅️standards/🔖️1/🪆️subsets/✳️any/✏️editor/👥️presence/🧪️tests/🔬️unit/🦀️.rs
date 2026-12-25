//! 🧪️ Fixture law: every case applies to `after` and its inverse restores `before`.

use crate::editor::nest2d::presence::{Nest2dPresence, Nest2dPresenceMutation};

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture value decodes")
}

#[test]
fn every_fixture_case_applies_and_inverts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let before: Nest2dPresence = decode(&case["before"]);
        let mutation: Nest2dPresenceMutation = decode(&case["mutation"]);
        let after: Nest2dPresence = decode(&case["after"]);
        let applied = protocol::apply_mutation(&before, &mutation).unwrap().0;
        assert_eq!(applied, after, "{}", case["id"]);
        let restored = protocol::ColdMutation::inverse(&mutation, &before).unwrap().iter().fold(applied, |state, step| protocol::apply_mutation(&state, step).unwrap().0);
        assert_eq!(restored, before, "{}", case["id"]);
    }
}
