//! ↩️ `change-wall-vertical-permanent` inverse: restores the previous `vertical_permanent`.

use crate::change_wall_vertical_permanent::ChangeWallVerticalPermanent;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallVerticalPermanent, base: &En1997Snapshot) -> Option<crate::change_wall_vertical_permanent::ChangeWallVerticalPermanent> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallVerticalPermanent { id: payload.id.clone(), new_vertical_permanent: row.vertical_permanent }),
        None => None,
    }
}
