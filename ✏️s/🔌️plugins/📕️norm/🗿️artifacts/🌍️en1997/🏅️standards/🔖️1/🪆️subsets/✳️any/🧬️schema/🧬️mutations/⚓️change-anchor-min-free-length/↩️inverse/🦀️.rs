//! ↩️ `change-anchor-min-free-length` inverse: restores the previous `min_free_length`.

use crate::change_anchor_min_free_length::ChangeAnchorMinFreeLength;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeAnchorMinFreeLength, base: &En1997Snapshot) -> Option<crate::change_anchor_min_free_length::ChangeAnchorMinFreeLength> {
    match base.anchors.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeAnchorMinFreeLength { id: payload.id.clone(), new_min_free_length: row.min_free_length }),
        None => None,
    }
}
