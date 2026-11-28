use crate::insert_lab_point::InsertLabPoint;
use crate::remove_lab_point::RemoveLabPoint;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertLabPoint, base: &En1997Snapshot) -> Option<crate::remove_lab_point::RemoveLabPoint> {
    let at = base.lab_tests.iter().find(|row| row.id == payload.lab_test_id).map_or(0, |parent| payload.index.min(parent.points.len()));
    Some(RemoveLabPoint { lab_test_id: payload.lab_test_id.clone(), index: at })
}
