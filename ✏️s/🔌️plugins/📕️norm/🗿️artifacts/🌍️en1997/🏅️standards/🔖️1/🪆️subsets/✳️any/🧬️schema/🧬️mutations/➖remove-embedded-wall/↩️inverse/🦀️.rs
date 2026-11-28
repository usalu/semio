use crate::remove_embedded_wall::RemoveEmbeddedWall;
use crate::insert_embedded_wall::InsertEmbeddedWall;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveEmbeddedWall, base: &En1997Snapshot) -> Option<crate::insert_embedded_wall::InsertEmbeddedWall> {
    (|| {
    match base.embedded_walls.get(payload.index).cloned() {
        Some(embedded_wall) => Some(InsertEmbeddedWall { index: payload.index, embedded_wall }),
        None => None,
    }

    })()
}
