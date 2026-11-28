//! ↩️ `change-wall-surcharge` inverse: restores the previous `surcharge`.

use crate::change_wall_surcharge::ChangeWallSurcharge;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallSurcharge, base: &En1997Snapshot) -> Option<crate::change_wall_surcharge::ChangeWallSurcharge> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallSurcharge { id: payload.id.clone(), new_surcharge: row.surcharge }),
        None => None,
    }
}
