use crate::insert_variable_action::InsertVariableAction;
use crate::remove_variable_action::RemoveVariableAction;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &RemoveVariableAction, base: &En1997Snapshot) -> Option<InsertVariableAction> {
    let load_case = base.footings.iter().find(|row| row.id == payload.footing_id)?.load_cases.iter().find(|row| row.id == payload.load_case_id)?;
    let variable_action = load_case.variable_actions.get(payload.index)?.clone();
    Some(InsertVariableAction { footing_id: payload.footing_id.clone(), load_case_id: payload.load_case_id.clone(), index: payload.index, variable_action })
}
