//! ↩️ `change-wall-concrete-gamma` inverse: restores the previous `concrete_gamma`.

use crate::change_wall_concrete_gamma::ChangeWallConcreteGamma;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallConcreteGamma, base: &En1997Snapshot) -> Option<crate::change_wall_concrete_gamma::ChangeWallConcreteGamma> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallConcreteGamma { id: payload.id.clone(), new_concrete_gamma: row.concrete_gamma }),
        None => None,
    }
}
