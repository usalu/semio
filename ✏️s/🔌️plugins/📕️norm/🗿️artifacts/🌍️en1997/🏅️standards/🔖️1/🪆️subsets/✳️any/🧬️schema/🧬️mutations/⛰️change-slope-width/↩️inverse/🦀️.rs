//! ↩️ `change-slope-width` inverse: restores the previous `width`.

use crate::change_slope_width::ChangeSlopeWidth;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeSlopeWidth, base: &En1997Snapshot) -> Option<crate::change_slope_width::ChangeSlopeWidth> {
    match base.slopes.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeSlopeWidth { id: payload.id.clone(), new_width: row.width }),
        None => None,
    }
}
