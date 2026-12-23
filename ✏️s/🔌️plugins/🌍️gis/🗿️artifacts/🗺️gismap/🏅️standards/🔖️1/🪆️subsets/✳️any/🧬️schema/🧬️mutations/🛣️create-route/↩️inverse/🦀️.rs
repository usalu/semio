//! ↩️ Inverse reconstruction for `create-route` — undo is deleting the created feature.
use super::CreateRoute;
use crate::mutations::delete_route::DeleteRoute;
use crate::schema::feature::creation_fault;
use crate::GisMapSnapshot;

//#region 🔹Inverse
/// ↩️ Undo removes the feature this mutation created, addressed by its own id; a refused create changed nothing and
/// returns `Vec::new()`, so undo never deletes the entry that already owned the id.
pub fn inverse<Op>(payload: &CreateRoute, base: &GisMapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::delete_route::DeleteRoute>,
{
    if creation_fault("routes", &base.routes, payload.index, &payload.item).is_some() {
        return Ok(Vec::new());
    }
    Ok(vec![Op::from(DeleteRoute { id: payload.item.id.clone() })])
}
//#endregion 🔹Inverse
