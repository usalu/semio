use crate::insert_retaining_wall::InsertRetainingWall;
use crate::remove_retaining_wall::RemoveRetainingWall;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertRetainingWall, base: &En1997Snapshot) -> Option<crate::remove_retaining_wall::RemoveRetainingWall> {
    (|| {
    let at = payload.index.min(base.retaining_walls.len());
    Some(RemoveRetainingWall { index: at })

    })()
}
