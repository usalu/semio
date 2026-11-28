//! ↩️ `change-emb-wall-prop-depth` inverse: restores the previous `prop_depth`.

use crate::change_emb_wall_prop_depth::ChangeEmbWallPropDepth;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeEmbWallPropDepth, base: &En1997Snapshot) -> Option<crate::change_emb_wall_prop_depth::ChangeEmbWallPropDepth> {
    match base.embedded_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeEmbWallPropDepth { id: payload.id.clone(), new_prop_depth: row.prop_depth }),
        None => None,
    }
}
