use crate::change_footing_embedment::ChangeFootingEmbedment;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &ChangeFootingEmbedment, base: &En1997Snapshot) -> Option<crate::change_footing_embedment::ChangeFootingEmbedment> {
    (|| {
    let embedment = base.footings.iter().find(|f| f.id == payload.id).map(|f| f.embedment).unwrap_or(payload.new_embedment);
    Some(ChangeFootingEmbedment { id: payload.id.clone(), new_embedment: embedment })

    })()
}
