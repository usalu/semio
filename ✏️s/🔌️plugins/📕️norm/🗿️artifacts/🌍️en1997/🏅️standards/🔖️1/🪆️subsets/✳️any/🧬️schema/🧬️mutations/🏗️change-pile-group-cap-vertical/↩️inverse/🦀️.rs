//! ↩️ `change-pile-group-cap-vertical` inverse: restores the previous `cap_vertical`.

use crate::change_pile_group_cap_vertical::ChangePileGroupCapVertical;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileGroupCapVertical, base: &En1997Snapshot) -> Option<crate::change_pile_group_cap_vertical::ChangePileGroupCapVertical> {
    match base.pile_groups.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileGroupCapVertical { id: payload.id.clone(), new_cap_vertical: row.cap_vertical }),
        None => None,
    }
}
