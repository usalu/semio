//! ↩️ `change-load-case-vertical-perm` inverse: restores the previous `vertical_permanent`.

use crate::change_load_case_vertical_perm::ChangeLoadCaseVerticalPerm;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeLoadCaseVerticalPerm, base: &En1997Snapshot) -> Option<crate::change_load_case_vertical_perm::ChangeLoadCaseVerticalPerm> {
    match base.footings.iter().find(|row| row.id == payload.footing_id).and_then(|row| row.load_cases.iter().find(|row| row.id == payload.id)) {
        Some(row) => Some(ChangeLoadCaseVerticalPerm { footing_id: payload.footing_id.clone(), id: payload.id.clone(), new_vertical_permanent: row.vertical_permanent }),
        None => None,
    }
}
