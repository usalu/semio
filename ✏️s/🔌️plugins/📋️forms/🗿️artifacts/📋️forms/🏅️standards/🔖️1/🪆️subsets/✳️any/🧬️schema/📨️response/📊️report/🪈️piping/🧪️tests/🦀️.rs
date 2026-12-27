//! 🧪️ The shared piping vectors.

use super::{piped, placeholders, preview, PipeAnchor, ReportWords};
use crate::playbook::PlaybookValues;
use crate::schema::definition::FormsDefinition;
use semio_framework_test_fixtures::fixture_text;
const _: &[u8] = include_bytes!("🧫️fixtures/🔣️.json");
use semio_framework_value::DslValue;

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../📨️response/📊️report/🪈️piping/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let definition: FormsDefinition = decode(&fixture["definition"]);
    let mut values = PlaybookValues::new();
    for (key, value) in fixture["values"].as_object().unwrap() {
        values.insert(key.clone(), decode(value));
    }
    let words = ReportWords { yes: "Yes", no: "No", signature: "Signed", day_first: true };
    for case in fixture["cases"].as_array().unwrap() {
        let anchor = &case["anchor"];
        let anchor = anchor["step"].as_str().map(PipeAnchor::Step).or_else(|| anchor["question"].as_str().map(PipeAnchor::Question)).unwrap_or(PipeAnchor::End);
        let template = case["template"].as_str().unwrap();
        assert_eq!(piped(&definition, anchor, template, &values, &words), case["expected"].as_str().unwrap(), "{template}");
        let expected: Vec<&str> = case["placeholders"].as_array().unwrap().iter().filter_map(serde_json::Value::as_str).collect();
        assert_eq!(placeholders(template), expected, "{template}");
    }
    for case in fixture["previews"].as_array().unwrap() {
        assert_eq!(preview(&definition, case["template"].as_str().unwrap()), case["expected"].as_str().unwrap());
    }
    values.insert("name".to_string(), DslValue::String("ö".repeat(250)));
    assert_eq!(piped(&definition, PipeAnchor::End, "{{name}}", &values, &words).chars().count(), 200);
    values.retire_cold();
}
