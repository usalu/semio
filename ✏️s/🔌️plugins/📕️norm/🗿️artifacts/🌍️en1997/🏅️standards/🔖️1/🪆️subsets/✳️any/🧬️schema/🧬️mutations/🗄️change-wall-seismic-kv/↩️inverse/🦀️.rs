//! ↩️ `change-wall-seismic-kv` inverse: restores the previous `seismic_kv`.

use crate::change_wall_seismic_kv::ChangeWallSeismicKv;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallSeismicKv, base: &En1997Snapshot) -> Option<crate::change_wall_seismic_kv::ChangeWallSeismicKv> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallSeismicKv { id: payload.id.clone(), new_seismic_kv: row.seismic_kv }),
        None => None,
    }
}
