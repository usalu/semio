use crate::change_annex::ChangeAnnex;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(_payload: &ChangeAnnex, base: &En1997Snapshot) -> Option<crate::change_annex::ChangeAnnex> {
    (|| {
    Some(ChangeAnnex { new_annex: base.annex })

    })()
}
