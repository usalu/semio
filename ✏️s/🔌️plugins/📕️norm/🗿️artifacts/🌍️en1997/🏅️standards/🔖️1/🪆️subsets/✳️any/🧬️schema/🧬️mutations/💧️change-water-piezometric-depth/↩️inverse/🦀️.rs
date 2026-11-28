//! ↩️ `change-water-piezometric-depth` inverse: restores the previous `piezometric_depth`.

use crate::change_water_piezometric_depth::ChangeWaterPiezometricDepth;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWaterPiezometricDepth, base: &En1997Snapshot) -> Option<crate::change_water_piezometric_depth::ChangeWaterPiezometricDepth> {
    match base.layer_waters.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWaterPiezometricDepth { id: payload.id.clone(), new_piezometric_depth: row.piezometric_depth }),
        None => None,
    }
}
