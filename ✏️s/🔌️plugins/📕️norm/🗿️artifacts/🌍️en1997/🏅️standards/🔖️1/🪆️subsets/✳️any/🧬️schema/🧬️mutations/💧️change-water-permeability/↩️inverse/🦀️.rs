//! ↩️ `change-water-permeability` inverse: restores the previous `permeability`.

use crate::change_water_permeability::ChangeWaterPermeability;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWaterPermeability, base: &En1997Snapshot) -> Option<crate::change_water_permeability::ChangeWaterPermeability> {
    match base.layer_waters.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWaterPermeability { id: payload.id.clone(), new_permeability: row.permeability }),
        None => None,
    }
}
