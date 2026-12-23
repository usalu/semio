//! 🔺️ `rename-step` / `change-step-description` — sparse diff construction.

use crate::standards::v1::subsets::any::schema::mutations::rename_step::mutation::RenameStep;
use crate::schema::diff::{FormsStepPatch, FormsStepsDelta};
use crate::{forms_steps, FormsDiff, FormsSnapshot};

//#region 🔖️Diff
pub fn diff(payload: &RenameStep, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> {
    let steps = forms_steps(base);
    let Some(existing) = steps.iter().find(|step| step.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Step \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if existing.title == payload.new_title {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Step \"{}\" is already titled \"{}\".", payload.id, payload.new_title));
    }
    if payload.expected.as_ref().is_some_and(|expected| *expected != existing.title) {
        return protocol::MutationOutcome::error("mutation.target-mismatch", "It was changed elsewhere in the meantime, so nothing was overwritten.", [payload.id.clone()]);
    }
    let patch = FormsStepPatch { title: Some(payload.new_title.clone()), ..Default::default() };
    protocol::MutationOutcome::new(FormsDiff { steps: Some(FormsStepsDelta::modification(payload.id.clone(), patch)), ..Default::default() })
}
