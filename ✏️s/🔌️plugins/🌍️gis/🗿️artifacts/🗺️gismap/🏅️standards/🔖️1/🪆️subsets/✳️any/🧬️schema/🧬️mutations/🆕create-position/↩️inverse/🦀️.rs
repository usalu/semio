//! ↩️ Inverse reconstruction for `create-position` — undo is deleting the created feature.
use super::CreatePosition;
use crate::mutations::delete_position::DeletePosition;
use crate::schema::feature::creation_fault;
use crate::GisMapSnapshot;

//#region 🔹Inverse
/// ↩️ Undo removes the feature this mutation created, addressed by its own id; a refused create changed nothing and
/// returns `Vec::new()`, so undo never deletes the entry that already owned the id.
pub fn inverse<Op>(payload: &CreatePosition, base: &GisMapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::delete_position::DeletePosition>,
{
    if creation_fault("positions", &base.positions, payload.index, &payload.item).is_some() {
        return Ok(Vec::new());
    }
    Ok(vec![Op::from(DeletePosition { id: payload.item.id.clone() })])
}
//#endregion 🔹Inverse
