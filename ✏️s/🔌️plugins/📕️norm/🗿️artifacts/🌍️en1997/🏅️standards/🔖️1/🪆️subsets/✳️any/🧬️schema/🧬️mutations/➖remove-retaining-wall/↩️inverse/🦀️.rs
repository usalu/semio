use crate::remove_retaining_wall::RemoveRetainingWall;
use crate::insert_retaining_wall::InsertRetainingWall;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveRetainingWall, base: &En1997Snapshot) -> Option<crate::insert_retaining_wall::InsertRetainingWall> {
    (|| {
    match base.retaining_walls.get(payload.index).cloned() {
        Some(retaining_wall) => Some(InsertRetainingWall { index: payload.index, retaining_wall }),
        None => None,
    }

    })()
}
