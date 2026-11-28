//! ↩️ `change-anchor-head-depth` inverse: restores the previous `head_depth`.

use crate::change_anchor_head_depth::ChangeAnchorHeadDepth;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeAnchorHeadDepth, base: &En1997Snapshot) -> Option<crate::change_anchor_head_depth::ChangeAnchorHeadDepth> {
    match base.anchors.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeAnchorHeadDepth { id: payload.id.clone(), new_head_depth: row.head_depth }),
        None => None,
    }
}
