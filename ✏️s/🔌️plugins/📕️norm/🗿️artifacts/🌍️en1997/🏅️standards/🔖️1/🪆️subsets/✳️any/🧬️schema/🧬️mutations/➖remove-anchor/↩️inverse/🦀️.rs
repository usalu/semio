use crate::remove_anchor::RemoveAnchor;
use crate::insert_anchor::InsertAnchor;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveAnchor, base: &En1997Snapshot) -> Option<crate::insert_anchor::InsertAnchor> {
    (|| {
    match base.anchors.get(payload.index).cloned() {
        Some(anchor) => Some(InsertAnchor { index: payload.index, anchor }),
        None => None,
    }

    })()
}
