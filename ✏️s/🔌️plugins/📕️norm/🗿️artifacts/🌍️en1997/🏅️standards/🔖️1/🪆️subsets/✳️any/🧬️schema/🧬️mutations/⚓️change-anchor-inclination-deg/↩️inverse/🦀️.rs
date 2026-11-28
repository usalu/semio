//! ↩️ `change-anchor-inclination-deg` inverse: restores the previous `inclination_deg`.

use crate::change_anchor_inclination_deg::ChangeAnchorInclinationDeg;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeAnchorInclinationDeg, base: &En1997Snapshot) -> Option<crate::change_anchor_inclination_deg::ChangeAnchorInclinationDeg> {
    match base.anchors.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeAnchorInclinationDeg { id: payload.id.clone(), new_inclination_deg: row.inclination_deg }),
        None => None,
    }
}
