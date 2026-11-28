use crate::remove_anchor_test::RemoveAnchorTest;
use crate::insert_anchor_test::InsertAnchorTest;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveAnchorTest, base: &En1997Snapshot) -> Option<crate::insert_anchor_test::InsertAnchorTest> {
    match base.anchors.iter().find(|row| row.id == payload.anchor_id).and_then(|parent| parent.tests.get(payload.index).cloned()) {
        Some(anchor_test) => Some(InsertAnchorTest { anchor_id: payload.anchor_id.clone(), index: payload.index, anchor_test }),
        None => None,
    }
}
