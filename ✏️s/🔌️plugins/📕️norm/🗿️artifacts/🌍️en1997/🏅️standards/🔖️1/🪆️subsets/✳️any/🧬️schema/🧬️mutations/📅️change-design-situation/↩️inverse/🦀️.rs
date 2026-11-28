use crate::change_design_situation::ChangeDesignSituation;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(_payload: &ChangeDesignSituation, base: &En1997Snapshot) -> Option<crate::change_design_situation::ChangeDesignSituation> {
    (|| {
    Some(ChangeDesignSituation { new_design_situation: base.design_situation })

    })()
}
