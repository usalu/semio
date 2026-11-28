use crate::remove_lab_point::RemoveLabPoint;
use crate::insert_lab_point::InsertLabPoint;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveLabPoint, base: &En1997Snapshot) -> Option<crate::insert_lab_point::InsertLabPoint> {
    match base.lab_tests.iter().find(|row| row.id == payload.lab_test_id).and_then(|parent| parent.points.get(payload.index).cloned()) {
        Some(lab_point) => Some(InsertLabPoint { lab_test_id: payload.lab_test_id.clone(), index: payload.index, lab_point }),
        None => None,
    }
}
