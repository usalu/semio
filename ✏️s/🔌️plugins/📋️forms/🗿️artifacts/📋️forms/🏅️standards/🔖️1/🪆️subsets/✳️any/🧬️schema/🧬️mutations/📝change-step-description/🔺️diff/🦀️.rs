//! 🔺️ `rename-step` / `change-step-description` — sparse diff construction.

use crate::standards::v1::subsets::any::schema::mutations::change_step_description::mutation::ChangeStepDescription;
use crate::schema::diff::{FormsOptionalText, FormsStepPatch, FormsStepsDelta};
use crate::{forms_steps, FormsDiff, FormsSnapshot};

//#region 🔖️Diff
pub fn diff(payload: &ChangeStepDescription, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> {
    let steps = forms_steps(base);
    let Some(existing) = steps.iter().find(|step| step.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Step \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if existing.description == payload.new_description {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Step \"{}\" description is already unchanged.", payload.id));
    }
    if payload.expected.as_ref().is_some_and(|expected| expected.value != existing.description) {
        return protocol::MutationOutcome::error("mutation.target-mismatch", "It was changed elsewhere in the meantime, so nothing was overwritten.", [payload.id.clone()]);
    }
    let patch = FormsStepPatch { description: Some(FormsOptionalText { value: payload.new_description.clone() }), ..Default::default() };
    protocol::MutationOutcome::new(FormsDiff { steps: Some(FormsStepsDelta::modification(payload.id.clone(), patch)), ..Default::default() })
}
