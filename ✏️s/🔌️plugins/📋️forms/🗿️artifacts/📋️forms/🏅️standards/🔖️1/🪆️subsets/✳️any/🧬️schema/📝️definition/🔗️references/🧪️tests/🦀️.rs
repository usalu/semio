//! 🧪️ The shared reference vectors.

use super::{reference_issues, ReferenceIssue, ReferenceTarget};
use crate::FormStep;
use semio_framework_test_fixtures::fixture_text;

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("🧫️fixtures/🔣️.json")).unwrap();
    let steps: Vec<FormStep> = fixture["steps"].as_array().unwrap().iter().map(decode).collect();
    for case in fixture["cases"].as_array().unwrap() {
        let target = &case["target"];
        let target = target["step"].as_str().map(ReferenceTarget::Step).unwrap_or_else(|| ReferenceTarget::Question(target["question"].as_str().unwrap()));
        let expected: Vec<ReferenceIssue> = case["issues"].as_array().unwrap().iter().map(decode).collect();
        assert_eq!(reference_issues(&steps, target), expected, "{case}");
    }
}
