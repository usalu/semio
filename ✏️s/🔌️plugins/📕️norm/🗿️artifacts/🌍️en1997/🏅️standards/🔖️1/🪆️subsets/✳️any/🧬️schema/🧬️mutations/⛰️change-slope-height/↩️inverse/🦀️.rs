//! ↩️ `change-slope-height` inverse: restores the previous `height`.

use crate::change_slope_height::ChangeSlopeHeight;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeSlopeHeight, base: &En1997Snapshot) -> Option<crate::change_slope_height::ChangeSlopeHeight> {
    match base.slopes.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeSlopeHeight { id: payload.id.clone(), new_height: row.height }),
        None => None,
    }
}
