//! ↩️ Exact inverse of `delete-part`, listed in undo order.

use crate::schema::mutations::{restore_rows};
use crate::schema::mutations::create_part::CreatePart;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::DeletePart, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::delete_part::DeletePart> + From<crate::schema::mutations::create_part::CreatePart> + From<crate::schema::mutations::move_placements::MovePlacements>,
{
    let Some(part) = base.part(&payload.id) else { return Ok(Vec::new()) };
    let mut undo = restore_rows(base.placements.iter().filter(|row| row.part_id == payload.id));
    undo.push(CreatePart { part: part.clone() }.into());
    Ok(undo)
}
