use crate::insert_lab_test::InsertLabTest;
use crate::remove_lab_test::RemoveLabTest;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertLabTest, base: &En1997Snapshot) -> Option<crate::remove_lab_test::RemoveLabTest> {
    (|| {
    let at = payload.index.min(base.lab_tests.len());
    Some(RemoveLabTest { index: at })

    })()
}
