//! ☑️ Selects every question of the form.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::forms::support::{FORMS_INTERACTION_FIELDS, FORMS_INTERACTION_GRANULARITY_FIELD};
use semio_plugin::InteractionWrite;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "select-all-blocks")]
pub struct SelectAllBlocks {}

pub fn handle(payload: &SelectAllBlocks, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    plan(payload, doc.snapshot, &[])
}

/// 🧭️ Selection is framework state, so this writes interaction and no document event.
pub fn plan(_payload: &SelectAllBlocks, snapshot: &FormsSnapshot, _selected: &[String]) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let chosen = snapshot.definition.steps.iter().flat_map(|step| &step.blocks).map(|question| question.id.clone());
    Ok(Emit { interaction_writes: vec![InteractionWrite::replace(FORMS_INTERACTION_FIELDS, FORMS_INTERACTION_GRANULARITY_FIELD, chosen)], ..Default::default() })
}
