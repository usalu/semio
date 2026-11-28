use crate::change_groundwater_level::ChangeGroundwaterLevel;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(_payload: &ChangeGroundwaterLevel, base: &En1997Snapshot) -> Option<crate::change_groundwater_level::ChangeGroundwaterLevel> {
    (|| {
    Some(ChangeGroundwaterLevel { new_groundwater_level: base.groundwater_level })

    })()
}
