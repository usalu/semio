//! ↩️ `change-variable-action-horizontal` inverse: restores the previous `horizontal`.

use crate::change_variable_action_horizontal::ChangeVariableActionHorizontal;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeVariableActionHorizontal, base: &En1997Snapshot) -> Option<ChangeVariableActionHorizontal> {
    let load_case = base.footings.iter().find(|row| row.id == payload.footing_id)?.load_cases.iter().find(|row| row.id == payload.load_case_id)?;
    let action = load_case.variable_actions.iter().find(|row| row.id == payload.id)?;
    Some(ChangeVariableActionHorizontal { footing_id: payload.footing_id.clone(), load_case_id: payload.load_case_id.clone(), id: payload.id.clone(), new_horizontal: action.horizontal })
}
