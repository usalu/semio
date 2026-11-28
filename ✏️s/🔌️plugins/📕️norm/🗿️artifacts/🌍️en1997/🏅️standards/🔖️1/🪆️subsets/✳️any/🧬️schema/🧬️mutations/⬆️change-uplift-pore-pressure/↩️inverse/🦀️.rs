//! ↩️ `change-uplift-pore-pressure` inverse: restores the previous `pore_pressure`.

use crate::change_uplift_pore_pressure::ChangeUpliftPorePressure;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeUpliftPorePressure, base: &En1997Snapshot) -> Option<crate::change_uplift_pore_pressure::ChangeUpliftPorePressure> {
    match base.uplift_cases.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeUpliftPorePressure { id: payload.id.clone(), new_pore_pressure: row.pore_pressure }),
        None => None,
    }
}
