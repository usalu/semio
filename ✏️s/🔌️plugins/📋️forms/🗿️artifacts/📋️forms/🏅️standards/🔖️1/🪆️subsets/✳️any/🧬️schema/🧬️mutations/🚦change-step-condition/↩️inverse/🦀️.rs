//! ↩️ Undo restores the condition the page holds in the base state; a missing page has no inverse.
use super::mutation::ChangeStepCondition;
use crate::FormsSnapshot;

pub fn inverse<Op: From<ChangeStepCondition>>(payload: &ChangeStepCondition, base: &FormsSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(base.definition.steps.iter().find(|step| step.id == payload.id).map(|step| Op::from(ChangeStepCondition { id: payload.id.clone(), new_condition: step.condition.clone(), expected: Some(crate::schema::diff::FormsOptionalExpr { value: payload.new_condition.clone() }) })).into_iter().collect())
}
