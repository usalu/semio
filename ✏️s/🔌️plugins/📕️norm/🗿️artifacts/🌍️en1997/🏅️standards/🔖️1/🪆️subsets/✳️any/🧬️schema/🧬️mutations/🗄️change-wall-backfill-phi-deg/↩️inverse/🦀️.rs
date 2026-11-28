//! ↩️ `change-wall-backfill-phi-deg` inverse: restores the previous `backfill_phi_deg`.

use crate::change_wall_backfill_phi_deg::ChangeWallBackfillPhiDeg;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallBackfillPhiDeg, base: &En1997Snapshot) -> Option<crate::change_wall_backfill_phi_deg::ChangeWallBackfillPhiDeg> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallBackfillPhiDeg { id: payload.id.clone(), new_backfill_phi_deg: row.backfill_phi_deg }),
        None => None,
    }
}
