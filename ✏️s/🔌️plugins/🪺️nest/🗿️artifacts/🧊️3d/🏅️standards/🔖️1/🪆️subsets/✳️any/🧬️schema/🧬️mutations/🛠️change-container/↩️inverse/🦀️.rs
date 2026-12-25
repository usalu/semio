//! ↩️ Exact inverse of `change-container`, listed in undo order.

use crate::schema::mutations::{restore_rows};
use super::ChangeContainer;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::ChangeContainer, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::change_container::ChangeContainer> + From<crate::schema::mutations::move_placements::MovePlacements>,
{
    let Some(old) = base.container(&payload.container.id) else { return Ok(Vec::new()) };
    let mut undo = restore_rows(base.placements.iter().filter(|row| row.container_id == old.id && row.container_copy >= payload.container.quantity));
    undo.push(ChangeContainer { container: old.clone() }.into());
    Ok(undo)
}
