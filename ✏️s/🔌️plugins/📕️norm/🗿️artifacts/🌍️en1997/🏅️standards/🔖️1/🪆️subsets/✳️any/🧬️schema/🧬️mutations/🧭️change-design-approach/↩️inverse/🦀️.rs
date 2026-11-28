use crate::change_design_approach::ChangeDesignApproach;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(_payload: &ChangeDesignApproach, base: &En1997Snapshot) -> Option<crate::change_design_approach::ChangeDesignApproach> {
    (|| {
    Some(ChangeDesignApproach { new_design_approach: base.design_approach })

    })()
}
