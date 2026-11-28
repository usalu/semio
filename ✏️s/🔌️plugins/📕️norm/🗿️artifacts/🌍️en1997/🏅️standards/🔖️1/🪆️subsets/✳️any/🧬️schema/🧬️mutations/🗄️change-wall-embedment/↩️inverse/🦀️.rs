//! ↩️ `change-wall-embedment` inverse: restores the previous `embedment`.

use crate::change_wall_embedment::ChangeWallEmbedment;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallEmbedment, base: &En1997Snapshot) -> Option<crate::change_wall_embedment::ChangeWallEmbedment> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallEmbedment { id: payload.id.clone(), new_embedment: row.embedment }),
        None => None,
    }
}
