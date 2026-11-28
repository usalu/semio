//! ↩️ `change-pile-horiz-bed-modulus` inverse: restores the previous `horizontal_subgrade_modulus`.

use crate::change_pile_horiz_bed_modulus::ChangePileHorizBedModulus;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileHorizBedModulus, base: &En1997Snapshot) -> Option<crate::change_pile_horiz_bed_modulus::ChangePileHorizBedModulus> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileHorizBedModulus { id: payload.id.clone(), new_horizontal_subgrade_modulus: row.horizontal_subgrade_modulus }),
        None => None,
    }
}
