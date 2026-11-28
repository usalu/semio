//! ↩️ `change-footing-length` inverse: restores the previous `length`.

use crate::change_footing_length::ChangeFootingLength;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeFootingLength, base: &En1997Snapshot) -> Option<crate::change_footing_length::ChangeFootingLength> {
    match base.footings.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeFootingLength { id: payload.id.clone(), new_length: row.length }),
        None => None,
    }
}
