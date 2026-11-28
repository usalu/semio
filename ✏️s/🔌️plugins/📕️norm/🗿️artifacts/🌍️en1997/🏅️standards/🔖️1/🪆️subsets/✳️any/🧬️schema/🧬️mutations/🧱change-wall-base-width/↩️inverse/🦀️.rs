use crate::change_wall_base_width::ChangeWallBaseWidth;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &ChangeWallBaseWidth, base: &En1997Snapshot) -> Option<crate::change_wall_base_width::ChangeWallBaseWidth> {
    (|| {
    let w = base.retaining_walls.iter().find(|f| f.id == payload.id).map(|f| f.base_width).unwrap_or(payload.new_base_width);
    Some(ChangeWallBaseWidth { id: payload.id.clone(), new_base_width: w })

    })()
}
