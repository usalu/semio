//! 🧪️ Fixture law: every case applies to `after` and its inverse restores `before`.

use crate::editor::nest2d::transient::{Nest2dTransient, Nest2dTransientMutation};

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture value decodes")
}

#[test]
fn every_fixture_case_applies_and_inverts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let before: Nest2dTransient = decode(&case["before"]);
        let mutation: Nest2dTransientMutation = decode(&case["mutation"]);
        let after: Nest2dTransient = decode(&case["after"]);
        let applied = protocol::apply_mutation(&before, &mutation).unwrap().0;
        assert_eq!(applied, after, "{}", case["id"]);
        let restored = protocol::ColdMutation::inverse(&mutation, &before).unwrap().iter().fold(applied, |state, step| protocol::apply_mutation(&state, step).unwrap().0);
        assert_eq!(restored, before, "{}", case["id"]);
    }
}

#[test]
fn every_fixture_mutation_round_trips_through_its_text_and_binary_codecs() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mutation: Nest2dTransientMutation = decode(&case["mutation"]);
        assert_eq!(<Nest2dTransientMutation as protocol::OpText>::parse_op(&protocol::OpText::print_op(&mutation)).unwrap(), mutation, "{}", case["id"]);
        assert_eq!(<Nest2dTransientMutation as protocol::OpBinary>::decode_op(&protocol::OpBinary::encode_op(&mutation).unwrap()).unwrap(), mutation, "{}", case["id"]);
    }
}
