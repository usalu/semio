//! ↩️ `change-uplift-var-destabilizing` inverse: restores the previous `variable_destabilizing`.

use crate::change_uplift_var_destabilizing::ChangeUpliftVarDestabilizing;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeUpliftVarDestabilizing, base: &En1997Snapshot) -> Option<crate::change_uplift_var_destabilizing::ChangeUpliftVarDestabilizing> {
    match base.uplift_cases.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeUpliftVarDestabilizing { id: payload.id.clone(), new_variable_destabilizing: row.variable_destabilizing }),
        None => None,
    }
}
