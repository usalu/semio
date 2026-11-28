use crate::insert_anchor::InsertAnchor;
use crate::remove_anchor::RemoveAnchor;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertAnchor, base: &En1997Snapshot) -> Option<crate::remove_anchor::RemoveAnchor> {
    (|| {
    let at = payload.index.min(base.anchors.len());
    Some(RemoveAnchor { index: at })

    })()
}
