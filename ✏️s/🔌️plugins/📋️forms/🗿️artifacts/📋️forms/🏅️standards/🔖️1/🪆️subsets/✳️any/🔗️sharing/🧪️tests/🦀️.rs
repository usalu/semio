//! 🧪️ Shared forms against the fixtures TypeScript reads too.

use super::{envelope, open, SharedForm};
use semio_framework_value::DslValue;

fn parsed(text: &str) -> DslValue {
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture JSON"))
}

#[test]
fn links_open_exactly_as_the_shared_fixtures_say() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixtures");
    for case in cases.as_array().expect("cases") {
        let opened = open(case["payload"].as_str().expect("payload"), &case["parameters"].to_string());
        if case["refused"].as_bool() == Some(true) {
            assert!(opened.is_none(), "{}", case["name"]);
            continue;
        }
        let expected: SharedForm = semio_framework_value::FromValue::from_value(parsed(&serde_json::json!({ "title": case["title"], "definition": case["definition"] }).to_string())).expect("expected form");
        assert_eq!(opened, Some(expected), "{}", case["name"]);
    }
}

#[test]
fn an_envelope_opens_again() {
    let form = open(r#"{"title":"T","definition":{"steps":[]}}"#, "").expect("empty form");
    let envelope: serde_json::Value = serde_json::from_str(&envelope(form.title.clone(), form.definition.clone())).expect("envelope");
    assert_eq!(envelope["mode"], "fill");
    assert_eq!(open(envelope["payload"].as_str().expect("payload"), ""), Some(form));
}
