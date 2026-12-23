//! 📥️ Import a validated Forms design through undoable document events.

use super::import_form::plan::design_operations;
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

/// 📝️ Replaces authored content while retaining the current document identity and saved answers.
pub fn replace_design_operations(current: &FormsSnapshot, next: &FormsSnapshot) -> Vec<FormMutation> {
    design_operations(current, &next.title, &next.definition)
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "spec-json")]
pub struct SetSpecJson {
    pub json: String,
}

pub fn handle(payload: &SetSpecJson, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let next: FormsSnapshot = semio_framework_pack_json::from_json_str(&payload.json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| Fault::from(format!("forms.import.invalid: {}",error.into_message())))?;
    Ok(Emit { artifact_mutations: replace_design_operations(doc.snapshot, &next), ..Default::default() })
}
