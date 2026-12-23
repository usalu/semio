//! ↩️ Inverse reconstruction for `create-region` — undo is deleting the created feature.
use super::CreateRegion;
use crate::mutations::delete_region::DeleteRegion;
use crate::schema::feature::creation_fault;
use crate::GisMapSnapshot;

//#region 🔹Inverse
/// ↩️ Undo removes the feature this mutation created, addressed by its own id; a refused create changed nothing and
/// returns `Vec::new()`, so undo never deletes the entry that already owned the id.
pub fn inverse<Op>(payload: &CreateRegion, base: &GisMapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::delete_region::DeleteRegion>,
{
    if creation_fault("regions", &base.regions, payload.index, &payload.item).is_some() {
        return Ok(Vec::new());
    }
    Ok(vec![Op::from(DeleteRegion { id: payload.item.id.clone() })])
}
//#endregion 🔹Inverse
