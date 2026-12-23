//! 🔺️ `reorder-step` — sparse diff construction.

use crate::standards::v1::subsets::any::schema::mutations::reorder_step::mutation::ReorderStep;
use crate::schema::diff::FormsStepsDelta;
use crate::{forms_steps, FormsDiff, FormsSnapshot};

//#region 🔖️Diff
pub fn diff_reorder_step(payload: &ReorderStep, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> {
    let steps = forms_steps(base);
    let Some(current_index) = steps.iter().position(|step| step.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Step \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    let at = match &payload.before_id {
        None => steps.len() - 1,
        Some(before) if *before == payload.id => current_index,
        Some(before) => match steps.iter().position(|step| step.id == *before) {
            Some(index) => index - usize::from(current_index < index),
            None => return protocol::MutationOutcome::error("mutation.target-missing", format!("Step \"{before}\" does not exist."), [before.clone()]),
        },
    };
    if at == current_index {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Step \"{}\" is already there.", payload.id));
    }
    protocol::MutationOutcome::new(FormsDiff { steps: Some(FormsStepsDelta::relocation(steps, current_index, at)), ..Default::default() })
}
//#endregion 🔖️Diff
