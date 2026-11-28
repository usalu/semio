//! ↩️ `change-pile-group-columns` inverse: restores the previous `columns`.

use crate::change_pile_group_columns::ChangePileGroupColumns;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileGroupColumns, base: &En1997Snapshot) -> Option<crate::change_pile_group_columns::ChangePileGroupColumns> {
    match base.pile_groups.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileGroupColumns { id: payload.id.clone(), new_columns: row.columns }),
        None => None,
    }
}
