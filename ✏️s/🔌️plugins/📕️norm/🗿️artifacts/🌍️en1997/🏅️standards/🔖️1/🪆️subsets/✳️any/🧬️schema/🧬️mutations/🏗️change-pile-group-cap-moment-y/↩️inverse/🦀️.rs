//! ↩️ `change-pile-group-cap-moment-y` inverse: restores the previous `cap_moment_y`.

use crate::change_pile_group_cap_moment_y::ChangePileGroupCapMomentY;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileGroupCapMomentY, base: &En1997Snapshot) -> Option<crate::change_pile_group_cap_moment_y::ChangePileGroupCapMomentY> {
    match base.pile_groups.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileGroupCapMomentY { id: payload.id.clone(), new_cap_moment_y: row.cap_moment_y }),
        None => None,
    }
}
