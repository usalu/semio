//! ↩️ `change-water-well-water-depth` inverse: restores the previous `well_water_depth`.

use crate::change_water_well_water_depth::ChangeWaterWellWaterDepth;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWaterWellWaterDepth, base: &En1997Snapshot) -> Option<crate::change_water_well_water_depth::ChangeWaterWellWaterDepth> {
    match base.layer_waters.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWaterWellWaterDepth { id: payload.id.clone(), new_well_water_depth: row.well_water_depth }),
        None => None,
    }
}
