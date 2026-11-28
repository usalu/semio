//! ↩️ `change-placement-y` inverse: restores the previous `y`.

use crate::change_placement_y::ChangePlacementY;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePlacementY, base: &En1997Snapshot) -> Option<crate::change_placement_y::ChangePlacementY> {
    previous(payload, base).map(|restore| Some(restore)).unwrap_or_default()
}

fn previous(payload: &ChangePlacementY, base: &En1997Snapshot) -> Option<ChangePlacementY> {
    let r0 = base.placements.iter().find(|row| row.id == payload.id)?;
    Some(ChangePlacementY { id: payload.id.clone(), new_y: r0.y })
}
