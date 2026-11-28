//! ↩️ `change-emb-wall-kind` inverse: restores the previous `kind`.

use crate::change_emb_wall_kind::ChangeEmbWallKind;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeEmbWallKind, base: &En1997Snapshot) -> Option<crate::change_emb_wall_kind::ChangeEmbWallKind> {
    match base.embedded_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeEmbWallKind { id: payload.id.clone(), new_kind: row.kind }),
        None => None,
    }
}
