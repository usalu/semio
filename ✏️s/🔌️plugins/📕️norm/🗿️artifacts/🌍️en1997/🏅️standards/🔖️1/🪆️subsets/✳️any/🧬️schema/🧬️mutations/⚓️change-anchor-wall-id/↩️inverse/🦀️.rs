//! ↩️ `change-anchor-wall-id` inverse: restores the previous `wall_id`.

use crate::change_anchor_wall_id::ChangeAnchorWallId;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeAnchorWallId, base: &En1997Snapshot) -> Option<crate::change_anchor_wall_id::ChangeAnchorWallId> {
    match base.anchors.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeAnchorWallId { id: payload.id.clone(), new_wall_id: row.wall_id.clone() }),
        None => None,
    }
}
