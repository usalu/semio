//! ↩️ `change-layer-soil-type` inverse: restores the previous `soil_type`.

use crate::change_layer_soil_type::ChangeLayerSoilType;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeLayerSoilType, base: &En1997Snapshot) -> Option<crate::change_layer_soil_type::ChangeLayerSoilType> {
    match base.layers.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeLayerSoilType { id: payload.id.clone(), new_soil_type: row.soil_type }),
        None => None,
    }
}
