//! 🧪️ The shared scoring vectors.

use super::{question_results, score, FormsQuestionResult, FormsScore};
use crate::schema::definition::FormsDefinition;
use crate::schema::response::FormsAnswer;
use semio_framework_test_fixtures::fixture_text;

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("🧫️fixtures/🔣️.json")).unwrap();
    let definition: FormsDefinition = decode(&fixture["definition"]);
    for case in fixture["cases"].as_array().unwrap() {
        let answers: Vec<FormsAnswer> = case["answers"].as_object().unwrap().iter().map(|(id, value)| FormsAnswer { question_id: id.clone(), label: id.clone(), kind: "text".into(), value: decode(value) }).collect();
        let expected: FormsScore = decode(&case["expected"]);
        assert_eq!(score(&definition, &answers), Some(expected), "{}", case["name"]);
        let results: Vec<FormsQuestionResult> = case["results"].as_array().unwrap().iter().map(decode).collect();
        assert_eq!(question_results(&definition, &answers), results, "{}", case["name"]);
    }
    assert_eq!(score(&definition, &[]), None);
}
