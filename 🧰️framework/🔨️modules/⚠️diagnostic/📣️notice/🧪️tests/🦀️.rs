//! 📣️ Notice laws over the shared fixture.

use super::*;
use semio_framework_value::Number;

fn intrinsic(value: &serde_json::Value) -> DslValue {
    match value {
        serde_json::Value::Null => DslValue::Null,
        serde_json::Value::Bool(value) => DslValue::Bool(*value),
        serde_json::Value::Number(value) => DslValue::Number(value.as_u64().map_or_else(|| Number::Float(value.as_f64().unwrap()), Number::UInt)),
        serde_json::Value::String(value) => DslValue::String(value.clone()),
        serde_json::Value::Array(values) => DslValue::Array(values.iter().map(intrinsic).collect()),
        serde_json::Value::Object(values) => DslValue::Object(values.iter().map(|(key, value)| (key.clone(), intrinsic(value))).collect()),
    }
}

fn notices(value: &serde_json::Value) -> Vec<Notice> {
    value.as_array().unwrap().iter().map(|entry| Notice::from_value(intrinsic(entry)).unwrap()).collect()
}

#[test]
fn outputs_read_as_the_fixture_says() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let found = case["output"].get(NOTICES_KEY).map(|value| read_notices(&intrinsic(value))).unwrap_or_default();
        let expected: Vec<ItemNotice> = case["expected"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| ItemNotice { item: row["item"].as_array().unwrap().iter().map(|index| index.as_u64().unwrap() as usize).collect(), notice: Notice::from_value(intrinsic(&row["notice"])).unwrap() })
            .collect();
        assert_eq!(found, expected, "{}", case["id"]);
        for locale in ["en", "de"] {
            assert_eq!(notice_line(&found, locale).as_deref(), case["line"][locale].as_str(), "{}", case["id"]);
        }
        assert_eq!(notice_line(&found, "fr"), None);
    }
}

#[test]
fn written_notices_match_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["appends"].as_array().unwrap().iter().filter(|case| !case["after"].is_null()) {
        let all = [notices(&case["before"]), notices(&case["add"])].concat();
        let written = notices_value(&all);
        assert_eq!(read_notices(&written).into_iter().map(|found| found.notice).collect::<Vec<_>>(), all, "{}", case["id"]);
        assert_eq!(read_notices(&written), read_notices(&intrinsic(&case["after"])), "{}", case["id"]);
    }
}
