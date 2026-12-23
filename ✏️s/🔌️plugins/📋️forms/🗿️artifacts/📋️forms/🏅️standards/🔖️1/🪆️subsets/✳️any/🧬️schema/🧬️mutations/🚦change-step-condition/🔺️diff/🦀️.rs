//! 🔺️ `change-step-condition` — sparse diff construction.
use super::mutation::ChangeStepCondition;
use crate::schema::diff::{FormsOptionalExpr, FormsStepPatch, FormsStepsDelta};
use crate::{FormsDiff, FormsSnapshot};

pub fn diff(payload: &ChangeStepCondition, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> {
    let Some(existing) = base.definition.steps.iter().find(|step| step.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Step \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if existing.condition == payload.new_condition {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Step \"{}\" condition is already unchanged.", payload.id));
    }
    if payload.expected.as_ref().is_some_and(|expected| expected.value != existing.condition) {
        return protocol::MutationOutcome::error("mutation.target-mismatch", "It was changed elsewhere in the meantime, so nothing was overwritten.", [payload.id.clone()]);
    }
    let patch = FormsStepPatch { condition: Some(FormsOptionalExpr { value: payload.new_condition.clone() }), ..Default::default() };
    protocol::MutationOutcome::new(FormsDiff { steps: Some(FormsStepsDelta::modification(payload.id.clone(), patch)), ..Default::default() })
}
