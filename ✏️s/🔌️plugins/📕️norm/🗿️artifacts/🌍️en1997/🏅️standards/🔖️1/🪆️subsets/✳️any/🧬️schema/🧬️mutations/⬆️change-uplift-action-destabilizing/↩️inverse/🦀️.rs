//! ↩️ `change-uplift-action-destabilizing` inverse: restores the previous `destabilizing`.

use crate::change_uplift_action_destabilizing::ChangeUpliftActionDestabilizing;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeUpliftActionDestabilizing, base: &En1997Snapshot) -> Option<ChangeUpliftActionDestabilizing> {
    let action = base.uplift_cases.iter().find(|row| row.id == payload.uplift_case_id)?.variable_actions.iter().find(|row| row.id == payload.id)?;
    Some(ChangeUpliftActionDestabilizing { uplift_case_id: payload.uplift_case_id.clone(), id: payload.id.clone(), new_destabilizing: action.destabilizing })
}
