//! ↩️ `change-pile-bending-stiffness-ei` inverse: restores the previous `bending_stiffness_ei`.

use crate::change_pile_bending_stiffness_ei::ChangePileBendingStiffnessEi;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileBendingStiffnessEi, base: &En1997Snapshot) -> Option<crate::change_pile_bending_stiffness_ei::ChangePileBendingStiffnessEi> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileBendingStiffnessEi { id: payload.id.clone(), new_bending_stiffness_ei: row.bending_stiffness_ei }),
        None => None,
    }
}
