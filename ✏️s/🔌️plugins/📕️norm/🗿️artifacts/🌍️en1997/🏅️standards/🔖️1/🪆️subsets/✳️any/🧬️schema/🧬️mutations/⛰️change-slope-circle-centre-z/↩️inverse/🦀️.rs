//! ↩️ `change-slope-circle-centre-z` inverse: restores the previous `circle_centre_z`.

use crate::change_slope_circle_centre_z::ChangeSlopeCircleCentreZ;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeSlopeCircleCentreZ, base: &En1997Snapshot) -> Option<crate::change_slope_circle_centre_z::ChangeSlopeCircleCentreZ> {
    match base.slopes.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeSlopeCircleCentreZ { id: payload.id.clone(), new_circle_centre_z: row.circle_centre_z }),
        None => None,
    }
}
