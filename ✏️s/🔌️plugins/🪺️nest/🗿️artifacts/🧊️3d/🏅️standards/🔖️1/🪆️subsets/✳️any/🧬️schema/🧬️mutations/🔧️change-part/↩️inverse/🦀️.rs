//! ↩️ Exact inverse of `change-part`, listed in undo order.

use crate::schema::mutations::{restore_rows};
use super::ChangePart;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::ChangePart, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::change_part::ChangePart> + From<crate::schema::mutations::move_placements::MovePlacements>,
{
    let Some(old) = base.part(&payload.part.id) else { return Ok(Vec::new()) };
    let mut undo = restore_rows(base.placements.iter().filter(|row| row.part_id == old.id && row.copy >= payload.part.quantity));
    undo.push(ChangePart { part: old.clone() }.into());
    Ok(undo)
}
