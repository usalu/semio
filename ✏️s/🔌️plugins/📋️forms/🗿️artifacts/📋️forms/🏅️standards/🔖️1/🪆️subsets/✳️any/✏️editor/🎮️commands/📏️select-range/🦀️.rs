//! 📏️ Selects every question between two, in document order.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::forms::support::{forms_fault, FORMS_INTERACTION_FIELDS, FORMS_INTERACTION_GRANULARITY_FIELD};
use semio_plugin::InteractionWrite;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "select-range")]
pub struct SelectRange {
    #[value(default)]
    pub from_id: String,
    #[value(default)]
    pub to_id: String,
}

pub fn handle(payload: &SelectRange, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    plan(payload, doc.snapshot, &[])
}

/// 🧭️ Selection is framework state, so this writes interaction and no document event.
pub fn plan(payload: &SelectRange, snapshot: &FormsSnapshot, _selected: &[String]) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let ids: Vec<&str> = snapshot.definition.steps.iter().flat_map(|step| &step.blocks).map(|question| question.id.as_str()).collect();
    let position = |wanted: &str| ids.iter().position(|id| *id == wanted).ok_or_else(|| forms_fault("forms.question.missing"));
    let (from, to) = (position(&payload.from_id)?, position(&payload.to_id)?);
    let chosen = ids[from.min(to)..=from.max(to)].iter().map(|id| id.to_string());
    Ok(Emit { interaction_writes: vec![InteractionWrite::replace(FORMS_INTERACTION_FIELDS, FORMS_INTERACTION_GRANULARITY_FIELD, chosen)], ..Default::default() })
}
