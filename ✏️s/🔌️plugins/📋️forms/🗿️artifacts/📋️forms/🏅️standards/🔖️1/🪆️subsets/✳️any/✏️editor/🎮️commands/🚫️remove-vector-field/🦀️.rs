//! 📐️ 📐️ Forms play app commands command — `remove-vector-field`.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::editor::forms::support::forms_fault;
use crate::mutations::update_block_operations;
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Shell
fn remove_vector_field(spec: &FormsSnapshot, question_id: &str, field_key: &str) -> Option<Vec<FormMutation>> {
    update_block_operations(spec, question_id, |question| {
        let mut fields = question.fields.take().unwrap_or_default();
        fields.retain(|entry| entry.key != field_key);
        question.fields = Some(fields);
    })
}
//#endregion 🔖️Shell

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "remove-vector-field")]
pub struct RemoveVectorField {
    pub question_id: String,
    pub field_key: String,
}

pub fn handle(payload: &RemoveVectorField, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let location = crate::schema::locate_question(doc.snapshot, &payload.question_id).ok_or_else(|| forms_fault("forms.vector.missing"))?;
    if !location.question.fields.iter().flatten().any(|entry| entry.key == payload.field_key) { return Err(forms_fault("forms.vector.missing")); }
    match remove_vector_field(doc.snapshot, &payload.question_id, &payload.field_key) {
        Some(operations) => Ok(Emit::mutations(operations)),
        None => Err(forms_fault("forms.vector.missing")),
    }
}
