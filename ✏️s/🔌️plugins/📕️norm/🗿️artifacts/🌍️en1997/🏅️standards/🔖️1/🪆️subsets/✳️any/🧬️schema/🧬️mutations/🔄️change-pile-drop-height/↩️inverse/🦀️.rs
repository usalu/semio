//! ↩️ `change-pile-drop-height` inverse: restores the previous `drop_height`.

use crate::change_pile_drop_height::ChangePileDropHeight;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileDropHeight, base: &En1997Snapshot) -> Option<crate::change_pile_drop_height::ChangePileDropHeight> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileDropHeight { id: payload.id.clone(), new_drop_height: row.drop_height }),
        None => None,
    }
}
