//! 📐️ 📐️ Forms play app commands command — `patch-vector-field`.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::editor::forms::support::forms_fault;
use crate::editor::forms::support::parse_value_json;
use crate::mutations::update_block_operations;
use crate::{op::FormMutation, FormsSnapshot};
use semio_framework_pack_json::Value;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Shell
pub fn patch_vector_field(spec: &FormsSnapshot, question_id: &str, field_key: &str, field: &str, raw_value: &Value) -> Option<Vec<FormMutation>> {
    update_block_operations(spec, question_id, |question| {
        let mut fields = question.fields.take().unwrap_or_default();
        if let Some(entry) = fields.iter_mut().find(|item| item.key == field_key) {
            match field {
                "label" => entry.label = raw_value.as_str().map(str::to_string),
                "value" => entry.value = raw_value.as_f64(),
                _ => {}
            }
        }
        question.fields = Some(fields);
    })
}
//#endregion 🔖️Shell

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patch-vector-field")]
pub struct PatchVectorField {
    pub question_id: String,
    pub field_key: String,
    pub field: String,
    pub value_json: String,
}

pub fn handle(payload: &PatchVectorField, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let raw_value = parse_value_json(&payload.value_json);
    if !matches!(payload.field.as_str(), "label" | "value") { return Err(forms_fault("forms.patch.unknown-field")); }
    let location = crate::schema::locate_question(doc.snapshot, &payload.question_id).ok_or_else(|| forms_fault("forms.vector.missing"))?;
    if !location.question.fields.iter().flatten().any(|entry| entry.key == payload.field_key) { return Err(forms_fault("forms.vector.missing")); }
    match patch_vector_field(doc.snapshot, &payload.question_id, &payload.field_key, &payload.field, &raw_value) {
        Some(operations) => Ok(Emit::mutations(operations)),
        None => Err(forms_fault("forms.vector.missing")),
    }
}

//#region 🧪️Tests

//#endregion 🧪️Tests
