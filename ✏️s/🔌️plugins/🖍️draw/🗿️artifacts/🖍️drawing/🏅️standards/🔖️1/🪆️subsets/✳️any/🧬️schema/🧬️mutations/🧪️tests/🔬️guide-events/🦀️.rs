//! 🧪️ The guide events against the cases shared with TypeScript.
use super::*;
use semio_framework_test_fixtures::{fixture_path, fixture_text};
use serde_json::{json, Value};

#[test]
fn guide_events_match_shared_cases() {
    let fixture: Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️guide-events/🔣️.json")).unwrap();
    let base: DrawingSnapshot = serde_json::from_value(json!({ "schema": "drawing.document", "id": "guides", "layers": [], "guides": fixture["guides"] })).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mutation: DrawingMutation = serde_json::from_value(case["mutation"].clone()).unwrap();
        let outcome = <DrawingMutation as protocol::ColdMutation<DrawingSnapshot>>::diff(&mutation, &base);
        assert_eq!(!outcome.messages().is_empty(), !case["code"].is_null(), "{}", case["name"]);
        let entries = serde_json::to_value(outcome.diff()).unwrap()["guides"]["entries"].clone();
        assert_eq!(entries, case["entries"], "{}", case["name"]);
        let inverse = inverse_drawing_mutation(&base, &mutation).unwrap();
        assert_eq!(serde_json::to_value(&inverse).unwrap(), case["inverse"], "{}", case["name"]);
        if case["code"].is_null() {
            let mut document = protocol::apply_diff_cold(outcome.diff(), &base).unwrap();
            for step in &inverse {
                let undo = <DrawingMutation as protocol::ColdMutation<DrawingSnapshot>>::diff(step, &document);
                document = protocol::apply_diff_cold(undo.diff(), &document).unwrap();
            }
            assert_eq!(document, base, "{}", case["name"]);
        }
    }
}
