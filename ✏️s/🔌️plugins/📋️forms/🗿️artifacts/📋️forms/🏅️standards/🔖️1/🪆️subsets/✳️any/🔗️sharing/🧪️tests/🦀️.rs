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

#[test]
fn exact_integers_survive_shared_link_and_answer_file() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️precision.json")).expect("fixture");
    let payload = fixture["payload"].as_str().expect("payload");
    let form = open(payload, "").expect("form");
    assert_eq!(form.definition.steps[0].blocks[0].default, Some(DslValue::uint(9_007_199_254_740_993)));
    let encoded: serde_json::Value = serde_json::from_str(&envelope(form.title.clone(), form.definition.clone())).expect("envelope");
    let reopened = open(encoded["payload"].as_str().expect("payload"), "").expect("reopen");
    assert_eq!(reopened, form);
    let prefilled = open(payload, &fixture["parameters"].to_string()).expect("prefilled");
    assert_eq!(prefilled.definition.steps[0].blocks[0].default, Some(DslValue::uint(9_007_199_254_740_993)));
    let answers = semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::answer_file(fixture["answer"].as_str().expect("answer")).expect("answer file").expect("responses");
    assert_eq!(answers[0].answers[0].value, DslValue::uint(9_007_199_254_740_993));
}

#[test]
fn response_identity_treats_signed_and_unsigned_values_as_the_same() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️merge-equivalence.json")).expect("fixture");
    let responses = semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::answer_file(fixture["file"].as_str().expect("file")).expect("answer file").expect("responses");
    let mut held = responses[0].clone();
    held.answers[0].value = DslValue::int(fixture["signed"].as_str().unwrap().parse().unwrap());
    assert_eq!(held, responses[0]);
    held.definition_version = fixture["changedVersion"].as_str().unwrap().into();
    assert_ne!(held, responses[0]);
}

#[test]
fn response_identity_distinguishes_signed_float_zero() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️merge-equivalence.json")).expect("fixture");
    let responses = semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::answer_file(fixture["negativeZeroFile"].as_str().expect("file")).expect("answer file").expect("responses");
    let mut held = responses[0].clone();
    assert_eq!(held.answers[0].value, DslValue::float(-0.0));
    held.answers[0].value = DslValue::float(0.0);
    assert_ne!(held, responses[0]);
}
