//! ↩️ `change-wall-seismic-kh` inverse: restores the previous `seismic_kh`.

use crate::change_wall_seismic_kh::ChangeWallSeismicKh;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallSeismicKh, base: &En1997Snapshot) -> Option<crate::change_wall_seismic_kh::ChangeWallSeismicKh> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallSeismicKh { id: payload.id.clone(), new_seismic_kh: row.seismic_kh }),
        None => None,
    }
}
