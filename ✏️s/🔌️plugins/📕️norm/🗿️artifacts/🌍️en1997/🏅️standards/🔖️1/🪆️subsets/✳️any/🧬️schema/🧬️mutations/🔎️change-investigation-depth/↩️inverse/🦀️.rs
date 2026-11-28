use crate::change_investigation_depth::ChangeInvestigationDepth;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(_payload: &ChangeInvestigationDepth, base: &En1997Snapshot) -> Option<crate::change_investigation_depth::ChangeInvestigationDepth> {
    (|| {
    Some(ChangeInvestigationDepth { new_investigation_depth: base.investigation_depth })

    })()
}
