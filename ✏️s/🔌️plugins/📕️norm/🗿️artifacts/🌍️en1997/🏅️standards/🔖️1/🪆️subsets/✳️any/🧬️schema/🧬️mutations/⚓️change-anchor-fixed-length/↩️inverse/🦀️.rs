//! ↩️ `change-anchor-fixed-length` inverse: restores the previous `fixed_length`.

use crate::change_anchor_fixed_length::ChangeAnchorFixedLength;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeAnchorFixedLength, base: &En1997Snapshot) -> Option<crate::change_anchor_fixed_length::ChangeAnchorFixedLength> {
    match base.anchors.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeAnchorFixedLength { id: payload.id.clone(), new_fixed_length: row.fixed_length }),
        None => None,
    }
}
