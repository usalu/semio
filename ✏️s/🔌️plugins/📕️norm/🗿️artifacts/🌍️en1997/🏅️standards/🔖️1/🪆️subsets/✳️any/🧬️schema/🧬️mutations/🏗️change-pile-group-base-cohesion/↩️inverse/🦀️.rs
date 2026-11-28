//! ↩️ `change-pile-group-base-cohesion` inverse: restores the previous `base_cohesion`.

use crate::change_pile_group_base_cohesion::ChangePileGroupBaseCohesion;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileGroupBaseCohesion, base: &En1997Snapshot) -> Option<crate::change_pile_group_base_cohesion::ChangePileGroupBaseCohesion> {
    match base.pile_groups.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileGroupBaseCohesion { id: payload.id.clone(), new_base_cohesion: row.base_cohesion }),
        None => None,
    }
}
