//! ↩️ Exact inverse of `delete-container`, listed in undo order.

use crate::schema::mutations::{restore_rows};
use crate::schema::mutations::create_container::CreateContainer;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::DeleteContainer, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::delete_container::DeleteContainer> + From<crate::schema::mutations::create_container::CreateContainer> + From<crate::schema::mutations::move_placements::MovePlacements>,
{
    let Some(container) = base.container(&payload.id) else { return Ok(Vec::new()) };
    let mut undo = restore_rows(base.placements.iter().filter(|row| row.container_id == payload.id));
    undo.push(CreateContainer { container: container.clone() }.into());
    Ok(undo)
}
