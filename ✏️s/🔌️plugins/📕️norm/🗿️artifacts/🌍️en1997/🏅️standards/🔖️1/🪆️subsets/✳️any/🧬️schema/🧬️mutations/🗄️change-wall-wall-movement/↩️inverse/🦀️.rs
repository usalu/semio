//! ↩️ `change-wall-wall-movement` inverse: restores the previous `wall_movement`.

use crate::change_wall_wall_movement::ChangeWallWallMovement;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallWallMovement, base: &En1997Snapshot) -> Option<crate::change_wall_wall_movement::ChangeWallWallMovement> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallWallMovement { id: payload.id.clone(), new_wall_movement: row.wall_movement }),
        None => None,
    }
}
