//! ↩️ `change-slope-length` inverse: restores the previous `length`.

use crate::change_slope_length::ChangeSlopeLength;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeSlopeLength, base: &En1997Snapshot) -> Option<crate::change_slope_length::ChangeSlopeLength> {
    match base.slopes.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeSlopeLength { id: payload.id.clone(), new_length: row.length }),
        None => None,
    }
}
