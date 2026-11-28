//! ↩️ `change-emb-wall-thickness` inverse: restores the previous `thickness`.

use crate::change_emb_wall_thickness::ChangeEmbWallThickness;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeEmbWallThickness, base: &En1997Snapshot) -> Option<crate::change_emb_wall_thickness::ChangeEmbWallThickness> {
    match base.embedded_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeEmbWallThickness { id: payload.id.clone(), new_thickness: row.thickness }),
        None => None,
    }
}
