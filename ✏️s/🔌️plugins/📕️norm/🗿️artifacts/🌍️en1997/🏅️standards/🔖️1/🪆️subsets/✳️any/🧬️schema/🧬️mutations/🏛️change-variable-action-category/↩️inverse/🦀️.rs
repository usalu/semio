//! ↩️ `change-variable-action-category` inverse: restores the previous `category`.

use crate::change_variable_action_category::ChangeVariableActionCategory;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeVariableActionCategory, base: &En1997Snapshot) -> Option<ChangeVariableActionCategory> {
    let load_case = base.footings.iter().find(|row| row.id == payload.footing_id)?.load_cases.iter().find(|row| row.id == payload.load_case_id)?;
    let action = load_case.variable_actions.iter().find(|row| row.id == payload.id)?;
    Some(ChangeVariableActionCategory { footing_id: payload.footing_id.clone(), load_case_id: payload.load_case_id.clone(), id: payload.id.clone(), new_category: action.category })
}
