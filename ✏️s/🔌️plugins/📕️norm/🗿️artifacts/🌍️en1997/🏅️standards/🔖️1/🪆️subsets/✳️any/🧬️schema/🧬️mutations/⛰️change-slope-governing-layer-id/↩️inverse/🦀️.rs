//! ↩️ `change-slope-governing-layer-id` inverse: restores the previous `governing_layer_id`.

use crate::change_slope_governing_layer_id::ChangeSlopeGoverningLayerId;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeSlopeGoverningLayerId, base: &En1997Snapshot) -> Option<crate::change_slope_governing_layer_id::ChangeSlopeGoverningLayerId> {
    match base.slopes.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeSlopeGoverningLayerId { id: payload.id.clone(), new_governing_layer_id: row.governing_layer_id.clone() }),
        None => None,
    }
}
