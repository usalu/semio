//! ↩️ Exact inverse of `move-placements`, listed in undo order.

use crate::schema::mutations::{admitted, restore_rows, same_key};
use crate::schema::mutations::unplace_placements::UnplacePlacements;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::MovePlacements, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::move_placements::MovePlacements> + From<crate::schema::mutations::unplace_placements::UnplacePlacements>,
{
    let Ok((rows, _)) = admitted(base, &payload.placements) else { return Ok(Vec::new()) };
    let mut prior = Vec::new();
    let mut added = Vec::new();
    for row in rows {
        match base.placements.iter().find(|old| same_key(old, row)) {
            Some(old) => prior.push(old),
            None => added.push(row.placement_key()),
        }
    }
    let mut undo = restore_rows(prior.into_iter());
    if !added.is_empty() {
        undo.push(UnplacePlacements { keys: added }.into());
    }
    Ok(undo)
}
