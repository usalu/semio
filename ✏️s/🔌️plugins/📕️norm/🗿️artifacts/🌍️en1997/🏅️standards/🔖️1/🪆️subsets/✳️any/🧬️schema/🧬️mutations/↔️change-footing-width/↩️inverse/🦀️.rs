use crate::change_footing_width::ChangeFootingWidth;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &ChangeFootingWidth, base: &En1997Snapshot) -> Option<crate::change_footing_width::ChangeFootingWidth> {
    (|| {
    let width = base.footings.iter().find(|f| f.id == payload.id).map(|f| f.width).unwrap_or(payload.new_width);
    Some(ChangeFootingWidth { id: payload.id.clone(), new_width: width })

    })()
}
