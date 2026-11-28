//! ↩️ `change-ground-investigation-position-x` inverse: restores the previous `position_x`.

use crate::change_ground_investigation_position_x::ChangeGroundInvestigationPositionX;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeGroundInvestigationPositionX, base: &En1997Snapshot) -> Option<crate::change_ground_investigation_position_x::ChangeGroundInvestigationPositionX> {
    match base.investigations.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeGroundInvestigationPositionX { id: payload.id.clone(), new_position_x: row.position_x }),
        None => None,
    }
}
