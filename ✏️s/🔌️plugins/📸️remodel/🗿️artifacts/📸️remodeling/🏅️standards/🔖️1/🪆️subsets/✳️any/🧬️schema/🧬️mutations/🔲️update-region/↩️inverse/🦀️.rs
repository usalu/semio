//! ↩️ Inverse for `UpdateRegion`: the BASE value again.
use crate::standards::v1::subsets::any::schema::mutations::update_region::UpdateRegion;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<UpdateRegion>>(_payload: &crate::standards::v1::subsets::any::schema::mutations::update_region::component::UpdateRegion, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(vec![crate::standards::v1::subsets::any::schema::mutations::update_region::update_region(base.region.clone())])
}
//#endregion 🔖️Inverse
