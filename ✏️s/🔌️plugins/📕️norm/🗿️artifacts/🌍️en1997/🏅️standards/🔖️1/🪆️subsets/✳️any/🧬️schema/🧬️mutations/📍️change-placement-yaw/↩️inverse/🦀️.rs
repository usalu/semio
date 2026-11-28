//! ↩️ `change-placement-yaw` inverse: restores the previous `yaw`.

use crate::change_placement_yaw::ChangePlacementYaw;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePlacementYaw, base: &En1997Snapshot) -> Option<crate::change_placement_yaw::ChangePlacementYaw> {
    previous(payload, base).map(|restore| Some(restore)).unwrap_or_default()
}

fn previous(payload: &ChangePlacementYaw, base: &En1997Snapshot) -> Option<ChangePlacementYaw> {
    let r0 = base.placements.iter().find(|row| row.id == payload.id)?;
    Some(ChangePlacementYaw { id: payload.id.clone(), new_yaw: r0.yaw })
}
