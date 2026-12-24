//! 🎛️ The `field` argument `patchFlowWidgets` publishes admits exactly the forms of `🧫️fixtures/🎛️patch-field-forms.json`.

use semio_framework_test_fixtures::fixture_text;
use serde_json::Value;

#[test]
fn published_field_schema_admits_every_form_the_command_reads() {
    let fixture: Value = serde_json::from_str(&fixture_text!("../../🧫️fixtures/🎛️patch-field-forms.json")).expect("fixture");
    let app = crate::editor::flow::create_flow_app();
    let argument = app.commands.iter().find(|command| command.id == "patchFlowWidgets").and_then(|command| command.args.iter().find(|arg| arg.id == "field")).expect("patchFlowWidgets field");
    let schema = semio_framework_pack_json::to_json_string(&argument.json_schema(semio_framework::Terminology::Native, semio_framework::Locale::En));
    let validator = semio_framework_schema::OwnedJsonSchemaValidator::compile(&schema).expect("published schema compiles");
    let admits = |field: &Value| validator.validate_json(&field.to_string()).is_ok();
    for field in fixture["accepted"].as_array().expect("accepted") {
        assert!(admits(field), "{field} is refused by {schema}");
    }
    for field in fixture["rejected"].as_array().expect("rejected") {
        assert!(!admits(field), "{field} is admitted by {schema}");
    }
}
