//! ↩️ `change-variable-action-moment` inverse: restores the previous `moment`.

use crate::change_variable_action_moment::ChangeVariableActionMoment;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeVariableActionMoment, base: &En1997Snapshot) -> Option<ChangeVariableActionMoment> {
    let load_case = base.footings.iter().find(|row| row.id == payload.footing_id)?.load_cases.iter().find(|row| row.id == payload.load_case_id)?;
    let action = load_case.variable_actions.iter().find(|row| row.id == payload.id)?;
    Some(ChangeVariableActionMoment { footing_id: payload.footing_id.clone(), load_case_id: payload.load_case_id.clone(), id: payload.id.clone(), new_moment: action.moment })
}
