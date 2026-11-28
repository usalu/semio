//! ↩️ `change-wall-rebar-friction` inverse: restores the previous `reinforcement_friction`.

use crate::change_wall_rebar_friction::ChangeWallRebarFriction;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallRebarFriction, base: &En1997Snapshot) -> Option<crate::change_wall_rebar_friction::ChangeWallRebarFriction> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallRebarFriction { id: payload.id.clone(), new_reinforcement_friction: row.reinforcement_friction }),
        None => None,
    }
}
