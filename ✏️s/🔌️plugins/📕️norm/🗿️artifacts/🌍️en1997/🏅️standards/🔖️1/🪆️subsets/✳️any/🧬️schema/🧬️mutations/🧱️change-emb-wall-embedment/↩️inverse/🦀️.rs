//! ↩️ `change-emb-wall-embedment` inverse: restores the previous `embedment`.

use crate::change_emb_wall_embedment::ChangeEmbWallEmbedment;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeEmbWallEmbedment, base: &En1997Snapshot) -> Option<crate::change_emb_wall_embedment::ChangeEmbWallEmbedment> {
    match base.embedded_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeEmbWallEmbedment { id: payload.id.clone(), new_embedment: row.embedment }),
        None => None,
    }
}
