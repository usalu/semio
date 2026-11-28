use crate::change_geotechnical_category::ChangeGeotechnicalCategory;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(_payload: &ChangeGeotechnicalCategory, base: &En1997Snapshot) -> Option<crate::change_geotechnical_category::ChangeGeotechnicalCategory> {
    (|| {
    Some(ChangeGeotechnicalCategory { new_geotechnical_category: base.geotechnical_category })

    })()
}
