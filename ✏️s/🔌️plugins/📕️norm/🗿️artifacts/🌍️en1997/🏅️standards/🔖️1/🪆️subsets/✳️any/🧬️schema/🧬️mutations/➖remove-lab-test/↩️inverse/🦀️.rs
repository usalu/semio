use crate::remove_lab_test::RemoveLabTest;
use crate::insert_lab_test::InsertLabTest;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveLabTest, base: &En1997Snapshot) -> Option<crate::insert_lab_test::InsertLabTest> {
    (|| {
    match base.lab_tests.get(payload.index).cloned() {
        Some(lab_test) => Some(InsertLabTest { index: payload.index, lab_test }),
        None => None,
    }

    })()
}
