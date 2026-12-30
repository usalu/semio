use crate::standards::v1::subsets::any::io::text::snapshot::*;
use crate::{forms_children_from_steps, forms_steps, FormStep, FORMS_DOCUMENT_SCHEMA};
use semio_framework_test_fixtures::fixture_text;
use semio_os_store_test_support::assert_dsl_round_trip;

#[semio_framework_async_macros::async_test]
async fn snapshot_dsl_round_trips_with_composed_children() {
    let steps = vec![FormStep { id: "s1".into(), title: "Step".into(), description: None, blocks: Vec::new(), condition: None }];
    let (structure, results) = forms_children_from_steps(&steps);
    let snapshot = FormsSnapshot { schema: FORMS_DOCUMENT_SCHEMA.into(), id: "forms".into(), version: "1".into(), title: Some("T".into()), definition: Default::default(), responses: Vec::new(), structure, results };
    let printed = pack::snapshot::ArtifactDsl::print_dsl(&snapshot);
    let parsed = <FormsSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&printed).expect("parses");
    assert_eq!(parsed, snapshot);
}

/// 📚️ Templates use exactly the same import path as saved form documents.
#[semio_framework_async_macros::async_test]
async fn building_component_fixture_dsl_round_trips() {
    let spec = parse_dsl(BUILDING_COMPONENT_EXAMPLE_TEXT).expect("📋️building-component.forms parses");
    assert_eq!(spec.id, "building-component");
    assert_eq!(forms_steps(&spec).len(), 2);
    assert_dsl_round_trip(&spec);
}

#[semio_framework_async_macros::async_test]
async fn default_fixture_dsl_round_trips() {
    let spec = parse_dsl(DEFAULT_EXAMPLE_TEXT).expect("📋️default.forms parses");
    assert_eq!(spec.id, "default");
    assert_eq!(forms_steps(&spec).len(), 1);
    assert_dsl_round_trip(&spec);
    let expected: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🖼️assets/📇️contact/🔣️.json")).unwrap();
    let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&spec)).unwrap();
    assert_eq!(actual, expected);
}

#[semio_framework_async_macros::async_test]
async fn onboarding_fixture_dsl_round_trips() {
    let spec = parse_dsl(ONBOARDING_EXAMPLE_TEXT).expect("📋️onboarding.forms parses");
    assert_eq!(spec.id, "onboarding");
    assert_eq!(forms_steps(&spec).len(), 3);
    assert_dsl_round_trip(&spec);
}

const FIXTURE: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🔬️contract/🔤️text/🔣️.json");

/// 🧾️ The shared document with every field, read through the third-party JSON reader.
fn everything() -> FormsSnapshot {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    decode_form_snapshot_json(&fixture["document"].to_string()).unwrap()
}

#[semio_framework_async_macros::async_test]
async fn a_document_with_every_field_round_trips_with_quotes_line_breaks_and_unicode() {
    let document = everything();
    let printed = print_dsl(&document);
    let parsed = parse_dsl(&printed).unwrap_or_else(|error| panic!("{error}\n{printed}"));
    assert_eq!(parsed, document);
    assert_eq!(print_dsl(&parsed), printed);
}

#[semio_framework_async_macros::async_test]
async fn empty_optional_objects_stay_apart_from_absent_ones() {
    let mut document = everything();
    document.title = Some(String::new());
    document.definition.welcome = Some(Default::default());
    document.definition.thanks = Some(Default::default());
    document.definition.settings = Some(Default::default());
    document.responses.clear();
    for question in &mut document.definition.steps[0].blocks {
        question.options = question.options.as_ref().map(|_| Vec::new());
        question.fields = question.fields.as_ref().map(|_| Vec::new());
        question.rows = question.rows.as_ref().map(|_| Vec::new());
    }
    assert_eq!(parse_dsl(&print_dsl(&document)).unwrap(), document);
    document.title = None;
    document.definition.description = None;
    document.definition.welcome = None;
    document.definition.thanks = None;
    document.definition.settings = None;
    assert_eq!(parse_dsl(&print_dsl(&document)).unwrap(), document);
}

#[semio_framework_async_macros::async_test]
async fn refusals_name_line_and_column_of_the_saved_text() {
    let printed = print_dsl(&default_example_spec());
    let line_of = |text: &str, needle: &str| u32::try_from(text[..text.find(needle).unwrap()].matches('\n').count() + 1).unwrap();

    let broken = printed.replacen("kind=longText", "kind=longText ?", 1);
    let error = parse_dsl(&broken).unwrap_err();
    assert_eq!(error.span.line, line_of(&broken, "kind=longText ?"), "{error}");
    assert!(error.span.column > 1, "{error}");

    let repeated = printed.replacen("id=message", "id=name", 1);
    let error = parse_dsl(&repeated).unwrap_err();
    assert_eq!(error.span.line, line_of(&repeated, "id=name label=Message"), "{error}");
    let at = repeated.find("id=name label=Message").expect("the repeated entry");
    assert_eq!(error.span.column as usize, repeated[..at].rsplit('\n').next().unwrap_or_default().chars().count() + 1, "{error}");

    let foreign = printed.replacen("forms.form.dsl v1", "forms.form.dsl v2", 1);
    assert_eq!(parse_dsl(&foreign).unwrap_err().span.line, 1);
}

#[test]
fn exact_integers_round_trip_the_shared_json_wire_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🔣️json/🧪️tests/🔣️transport/🧫️fixtures/🔣️precision.json")).unwrap();
    let text = fixture["artifact"].as_str().unwrap();
    let document = decode_form_snapshot_json(text).unwrap();
    let encoded = encode_form_snapshot_json(&document);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&encoded).unwrap(), serde_json::from_str::<serde_json::Value>(text).unwrap());
    assert!(encoded.contains("9007199254740993"));
}
