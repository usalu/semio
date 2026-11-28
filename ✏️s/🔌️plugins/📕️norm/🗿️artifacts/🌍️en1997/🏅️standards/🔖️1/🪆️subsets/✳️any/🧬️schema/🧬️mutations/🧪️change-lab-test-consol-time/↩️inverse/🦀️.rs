//! ↩️ `change-lab-test-consol-time` inverse: restores the previous `consolidation_time`.

use crate::change_lab_test_consol_time::ChangeLabTestConsolTime;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeLabTestConsolTime, base: &En1997Snapshot) -> Option<crate::change_lab_test_consol_time::ChangeLabTestConsolTime> {
    match base.lab_tests.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeLabTestConsolTime { id: payload.id.clone(), new_consolidation_time: row.consolidation_time }),
        None => None,
    }
}
