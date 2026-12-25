//! ↩️ Inverse for `UpdatePlacement`: the BASE value again.
use crate::standards::v1::subsets::any::schema::mutations::update_placement::UpdatePlacement;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<UpdatePlacement>>(_payload: &crate::standards::v1::subsets::any::schema::mutations::update_placement::component::UpdatePlacement, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(vec![crate::standards::v1::subsets::any::schema::mutations::update_placement::update_placement(base.placement.clone())])
}
//#endregion 🔖️Inverse
