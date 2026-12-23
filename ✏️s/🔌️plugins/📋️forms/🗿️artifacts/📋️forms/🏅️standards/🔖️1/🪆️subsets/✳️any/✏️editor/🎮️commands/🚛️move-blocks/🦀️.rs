//! 🚛️ Moves the named or selected questions or page: one position, one page over, or to a place.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::forms::commands::selection::{targets};
use crate::editor::forms::support::forms_fault;
use crate::editor::forms::questions::placement::edits;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "move-blocks")]
pub struct MoveBlocks {
    #[value(default)]
    pub block_ids: Vec<String>,
    #[value(default)]
    pub selection: Option<bool>,
    #[value(default)]
    pub direction: Option<String>,
    #[value(default)]
    pub to_step_id: Option<String>,
    #[value(default)]
    pub index: Option<u64>,
    #[value(default)]
    pub after_block_id: Option<String>,
    #[value(default)]
    pub before_block_id: Option<String>,
}

pub fn handle(payload: &MoveBlocks, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    plan(payload, doc.snapshot, &[])
}

/// 🧭️ One batch of move events, so one undo step. A move against the start or end of the form is refused.
pub fn plan(payload: &MoveBlocks, snapshot: &FormsSnapshot, selected: &[String]) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let steps = &snapshot.definition.steps;
    let selection = targets(steps, &payload.block_ids, selected)?;
    let unmovable = || forms_fault("forms.selection.unmovable");
    let events = match payload.direction.as_deref() {
        Some(direction @ ("up" | "down")) => edits::movement(steps, &selection, direction == "up"),
        Some(direction @ ("previousStep" | "nextStep")) => {
            let first = selection.questions.first().ok_or_else(unmovable)?;
            let at = steps.iter().position(|step| step.blocks.iter().any(|question| question.id == *first)).ok_or_else(unmovable)?;
            let previous = direction == "previousStep";
            let target = if previous { at.checked_sub(1) } else { Some(at + 1) }.and_then(|to| steps.get(to)).ok_or_else(unmovable)?;
            let index = if previous { target.blocks.iter().filter(|question| !selection.questions.contains(&question.id)).count() } else { 0 };
            edits::relocation(steps, &selection.questions, &target.id, index).map_err(forms_fault)?
        }
        Some(_) => return Err(unmovable()),
        None => {
            let to = payload.to_step_id.as_deref().ok_or_else(|| forms_fault("forms.question.missing-step"))?;
            let target = steps.iter().find(|step| step.id == to).ok_or_else(|| forms_fault("forms.question.missing-step"))?;
            let rest: Vec<&str> = target.blocks.iter().map(|question| question.id.as_str()).filter(|id| !selection.questions.iter().any(|moving| moving == id)).collect();
            let position = |id: &str| rest.iter().position(|other| *other == id).ok_or_else(|| forms_fault("forms.question.missing-target"));
            let index = match (payload.index, payload.after_block_id.as_deref(), payload.before_block_id.as_deref()) {
                (Some(index), _, _) => (index as usize).min(rest.len()),
                (None, Some(after), _) => position(after)? + 1,
                (None, None, Some(before)) => position(before)?,
                (None, None, None) => 0,
            };
            edits::relocation(steps, &selection.questions, to, index).map_err(forms_fault)?
        }
    };
    if events.is_empty() && payload.direction.is_some() { return Err(unmovable()); }
    Ok(Emit::mutations(events))
}
