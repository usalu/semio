//! ↩️ `change-uplift-perm-stabilizing` inverse: restores the previous `permanent_stabilizing`.

use crate::change_uplift_perm_stabilizing::ChangeUpliftPermStabilizing;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeUpliftPermStabilizing, base: &En1997Snapshot) -> Option<crate::change_uplift_perm_stabilizing::ChangeUpliftPermStabilizing> {
    match base.uplift_cases.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeUpliftPermStabilizing { id: payload.id.clone(), new_permanent_stabilizing: row.permanent_stabilizing }),
        None => None,
    }
}
