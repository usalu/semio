//! ↩️ `change-wall-ocr` inverse: restores the previous `ocr`.

use crate::change_wall_ocr::ChangeWallOcr;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallOcr, base: &En1997Snapshot) -> Option<crate::change_wall_ocr::ChangeWallOcr> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallOcr { id: payload.id.clone(), new_ocr: row.ocr }),
        None => None,
    }
}
