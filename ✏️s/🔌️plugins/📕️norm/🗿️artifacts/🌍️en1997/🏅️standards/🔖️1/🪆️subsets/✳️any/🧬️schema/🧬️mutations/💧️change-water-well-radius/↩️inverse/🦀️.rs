//! ↩️ `change-water-well-radius` inverse: restores the previous `well_radius`.

use crate::change_water_well_radius::ChangeWaterWellRadius;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWaterWellRadius, base: &En1997Snapshot) -> Option<crate::change_water_well_radius::ChangeWaterWellRadius> {
    match base.layer_waters.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWaterWellRadius { id: payload.id.clone(), new_well_radius: row.well_radius }),
        None => None,
    }
}
