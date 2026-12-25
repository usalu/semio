//! 🧪️ Argument conversion against the language-neutral cases.

use super::*;

fn value(json: &serde_json::Value) -> DslValue {
    DslValue::Object(json.as_object().expect("object").iter().map(|(key, value)| (key.clone(), DslValue::String(value.as_str().expect("text").to_string()))).collect())
}

/// 🔁️ Every case converts to its SI arguments.
#[test]
fn typed_values_reach_the_command_in_si() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixtures");
    for case in cases.as_array().expect("cases") {
        let converted = in_si(Some(&value(&case["args"]))).expect("a unit argument converts");
        let expected = value(&case["si"]);
        let DslValue::Object(entries) = &expected else { panic!("object") };
        let DslValue::Object(actual) = &converted else { panic!("object") };
        assert_eq!(actual.len(), entries.len(), "{}", case["name"]);
        for (key, entry) in entries {
            assert_eq!(converted.get(key).and_then(DslValue::as_str), entry.as_str(), "{} · {key}", case["name"]);
        }
    }
}

/// 🤫️ SI arguments are left to the bridge untouched.
#[test]
fn si_arguments_are_not_rewritten() {
    assert!(in_si(None).is_none());
    assert!(in_si(Some(&DslValue::Object(vec![("value".into(), DslValue::String("4".into()))]))).is_none());
}
