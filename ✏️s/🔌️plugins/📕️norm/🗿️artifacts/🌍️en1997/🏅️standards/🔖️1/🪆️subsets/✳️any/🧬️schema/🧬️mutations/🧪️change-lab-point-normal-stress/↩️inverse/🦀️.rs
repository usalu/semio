//! ↩️ `change-lab-point-normal-stress` inverse: restores the previous `normal_stress`.

use crate::change_lab_point_normal_stress::ChangeLabPointNormalStress;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeLabPointNormalStress, base: &En1997Snapshot) -> Option<crate::change_lab_point_normal_stress::ChangeLabPointNormalStress> {
    match base.lab_tests.iter().find(|row| row.id == payload.lab_test_id).and_then(|row| row.points.iter().find(|row| row.id == payload.id)) {
        Some(row) => Some(ChangeLabPointNormalStress { lab_test_id: payload.lab_test_id.clone(), id: payload.id.clone(), new_normal_stress: row.normal_stress }),
        None => None,
    }
}
