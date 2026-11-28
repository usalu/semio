use crate::insert_embedded_wall::InsertEmbeddedWall;
use crate::remove_embedded_wall::RemoveEmbeddedWall;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertEmbeddedWall, base: &En1997Snapshot) -> Option<crate::remove_embedded_wall::RemoveEmbeddedWall> {
    (|| {
    let at = payload.index.min(base.embedded_walls.len());
    Some(RemoveEmbeddedWall { index: at })

    })()
}
