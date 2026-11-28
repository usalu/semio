//! ↩️ `change-pile-group-cap-moment-x` inverse: restores the previous `cap_moment_x`.

use crate::change_pile_group_cap_moment_x::ChangePileGroupCapMomentX;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileGroupCapMomentX, base: &En1997Snapshot) -> Option<crate::change_pile_group_cap_moment_x::ChangePileGroupCapMomentX> {
    match base.pile_groups.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileGroupCapMomentX { id: payload.id.clone(), new_cap_moment_x: row.cap_moment_x }),
        None => None,
    }
}
