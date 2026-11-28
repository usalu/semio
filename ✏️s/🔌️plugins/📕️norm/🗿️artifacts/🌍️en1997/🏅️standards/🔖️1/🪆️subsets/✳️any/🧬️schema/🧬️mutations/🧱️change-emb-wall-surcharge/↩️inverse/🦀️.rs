//! ↩️ `change-emb-wall-surcharge` inverse: restores the previous `surcharge`.

use crate::change_emb_wall_surcharge::ChangeEmbWallSurcharge;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeEmbWallSurcharge, base: &En1997Snapshot) -> Option<crate::change_emb_wall_surcharge::ChangeEmbWallSurcharge> {
    match base.embedded_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeEmbWallSurcharge { id: payload.id.clone(), new_surcharge: row.surcharge }),
        None => None,
    }
}
