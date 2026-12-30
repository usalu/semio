//! 🔬️ The shared sweep cases; `serde_json` reads them independently of the value codec.

use super::*;
use semio_framework_test_fixtures::fixture_text;

fn value(json: &serde_json::Value) -> DslValue {
    match json {
        serde_json::Value::Null => DslValue::Null,
        serde_json::Value::Bool(flag) => DslValue::Bool(*flag),
        serde_json::Value::Number(number) => DslValue::float(number.as_f64().expect("a finite number")),
        serde_json::Value::String(text) => DslValue::String(text.clone()),
        serde_json::Value::Array(items) => DslValue::Array(items.iter().map(value).collect()),
        serde_json::Value::Object(members) => DslValue::object(members.iter().map(|(key, member)| (key.clone(), value(member))).collect::<Vec<_>>()),
    }
}

#[test]
fn swept_rows_join_into_one_dispatch() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🧹️row-action-sweep/🧪️tests/🧫️fixtures/🔣️.json")).expect("the shared sweep cases");
    for case in fixture["cases"].as_array().expect("cases") {
        let rows = case["rows"].as_array().expect("rows").iter().map(value).collect::<Vec<_>>();
        let expected = (!case["merged"].is_null()).then(|| value(&case["merged"]));
        assert_eq!(merge_swept_args(&rows), expected, "{}", case["name"]);
    }
}
