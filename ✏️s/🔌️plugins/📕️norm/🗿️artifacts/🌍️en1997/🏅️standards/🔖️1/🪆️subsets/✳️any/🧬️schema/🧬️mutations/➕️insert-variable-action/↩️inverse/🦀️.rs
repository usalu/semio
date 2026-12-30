use crate::insert_variable_action::InsertVariableAction;
use crate::remove_variable_action::RemoveVariableAction;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &InsertVariableAction, base: &En1997Snapshot) -> Option<RemoveVariableAction> {
    let load_case = base.footings.iter().find(|row| row.id == payload.footing_id).and_then(|footing| footing.load_cases.iter().find(|row| row.id == payload.load_case_id));
    let index = load_case.map_or(0, |parent| payload.index.min(parent.variable_actions.len()));
    Some(RemoveVariableAction { footing_id: payload.footing_id.clone(), load_case_id: payload.load_case_id.clone(), index })
}
