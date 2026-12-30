//! ↩️ `change-uplift-action-category` inverse: restores the previous `category`.

use crate::change_uplift_action_category::ChangeUpliftActionCategory;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeUpliftActionCategory, base: &En1997Snapshot) -> Option<ChangeUpliftActionCategory> {
    let action = base.uplift_cases.iter().find(|row| row.id == payload.uplift_case_id)?.variable_actions.iter().find(|row| row.id == payload.id)?;
    Some(ChangeUpliftActionCategory { uplift_case_id: payload.uplift_case_id.clone(), id: payload.id.clone(), new_category: action.category })
}
