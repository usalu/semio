//! ↩️ `change-wall-height` inverse: restores the previous `height`.

use crate::change_wall_height::ChangeWallHeight;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallHeight, base: &En1997Snapshot) -> Option<crate::change_wall_height::ChangeWallHeight> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallHeight { id: payload.id.clone(), new_height: row.height }),
        None => None,
    }
}
