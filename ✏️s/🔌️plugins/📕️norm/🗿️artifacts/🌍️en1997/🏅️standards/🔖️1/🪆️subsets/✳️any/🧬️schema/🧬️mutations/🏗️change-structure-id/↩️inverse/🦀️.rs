use crate::change_structure_id::ChangeStructureId;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(_payload: &ChangeStructureId, base: &En1997Snapshot) -> Option<crate::change_structure_id::ChangeStructureId> {
    (|| {
    Some(ChangeStructureId { new_structure_id: base.structure_id.clone() })

    })()
}
