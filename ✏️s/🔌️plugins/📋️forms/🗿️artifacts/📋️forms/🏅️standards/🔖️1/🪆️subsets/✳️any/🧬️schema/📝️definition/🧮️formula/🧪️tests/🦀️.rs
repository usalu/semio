//! 🧪️ The shared formula vectors.

use super::{format, parse};
use crate::playbook::{effective_values, PlaybookExpr, PlaybookStep, PlaybookValues};
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::DslValue;

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let expr = parse(text).expect(text);
        assert_eq!(format(&expr).as_deref(), case["canonical"].as_str(), "{text}");
        assert_eq!(parse(&format(&expr).unwrap()).as_ref(), Some(&expr), "{text}");
        if !case["expr"].is_null() { assert_eq!(expr, decode::<PlaybookExpr>(&case["expr"]), "{text}"); }
        let mut steps: Vec<PlaybookStep> = fixture["steps"].as_array().unwrap().iter().map(decode).collect();
        let mut calculated = steps[0].blocks[0].clone();
        (calculated.id, calculated.kind, calculated.expression) = ("result".into(), "calculated".into(), Some(expr));
        steps[0].blocks.push(calculated);
        let mut values = PlaybookValues::new();
        for (key, value) in case["values"].as_object().unwrap() {
            values.insert(key.clone(), decode(value));
        }
        let effective = effective_values(&steps, &values);
        match effective.get("result") {
            None => assert!(case["result"].is_null(), "{text}"),
            Some(DslValue::String(result)) => assert_eq!(Some(result.as_str()), case["result"].as_str(), "{text}"),
            Some(result) => assert_eq!(result.as_f64(), case["result"].as_f64(), "{text}"),
        }
        values.retire_cold();
    }
    for error in fixture["errors"].as_array().unwrap() {
        assert!(parse(error.as_str().unwrap()).is_none(), "{error}");
    }
}
