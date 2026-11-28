//! ↩️ `change-water-influence-radius` inverse: restores the previous `influence_radius`.

use crate::change_water_influence_radius::ChangeWaterInfluenceRadius;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWaterInfluenceRadius, base: &En1997Snapshot) -> Option<crate::change_water_influence_radius::ChangeWaterInfluenceRadius> {
    match base.layer_waters.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWaterInfluenceRadius { id: payload.id.clone(), new_influence_radius: row.influence_radius }),
        None => None,
    }
}
