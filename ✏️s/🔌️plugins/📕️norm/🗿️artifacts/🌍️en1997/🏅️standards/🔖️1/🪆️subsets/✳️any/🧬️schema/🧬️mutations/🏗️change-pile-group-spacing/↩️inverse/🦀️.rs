//! ↩️ `change-pile-group-spacing` inverse: restores the previous `spacing`.

use crate::change_pile_group_spacing::ChangePileGroupSpacing;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileGroupSpacing, base: &En1997Snapshot) -> Option<crate::change_pile_group_spacing::ChangePileGroupSpacing> {
    match base.pile_groups.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileGroupSpacing { id: payload.id.clone(), new_spacing: row.spacing }),
        None => None,
    }
}
