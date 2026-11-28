//! ↩️ `change-water-head-difference` inverse: restores the previous `head_difference`.

use crate::change_water_head_difference::ChangeWaterHeadDifference;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWaterHeadDifference, base: &En1997Snapshot) -> Option<crate::change_water_head_difference::ChangeWaterHeadDifference> {
    match base.layer_waters.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWaterHeadDifference { id: payload.id.clone(), new_head_difference: row.head_difference }),
        None => None,
    }
}
