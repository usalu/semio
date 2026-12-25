//! ↩️ Exact inverse of `unplace-placements`, listed in undo order.

use crate::schema::mutations::{is_key, restore_rows};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::UnplacePlacements, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::unplace_placements::UnplacePlacements> + From<crate::schema::mutations::move_placements::MovePlacements>,
{
    Ok(restore_rows(base.placements.iter().filter(|row| payload.keys.iter().any(|key| is_key(row, key)))))
}
