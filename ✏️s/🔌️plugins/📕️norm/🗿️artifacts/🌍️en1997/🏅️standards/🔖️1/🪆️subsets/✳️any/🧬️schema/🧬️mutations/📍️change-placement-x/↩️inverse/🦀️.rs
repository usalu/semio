//! ↩️ `change-placement-x` inverse: restores the previous `x`.

use crate::change_placement_x::ChangePlacementX;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePlacementX, base: &En1997Snapshot) -> Option<crate::change_placement_x::ChangePlacementX> {
    previous(payload, base).map(|restore| Some(restore)).unwrap_or_default()
}

fn previous(payload: &ChangePlacementX, base: &En1997Snapshot) -> Option<ChangePlacementX> {
    let r0 = base.placements.iter().find(|row| row.id == payload.id)?;
    Some(ChangePlacementX { id: payload.id.clone(), new_x: r0.x })
}
