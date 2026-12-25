//! ↩️ Exact inverse of `create-container`, listed in undo order.

use crate::schema::mutations::delete_container::DeleteContainer;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::CreateContainer, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::create_container::CreateContainer> + From<crate::schema::mutations::delete_container::DeleteContainer>,
{
    Ok(match base.container(&payload.container.id) {
        Some(_) => Vec::new(),
        None => vec![DeleteContainer { id: payload.container.id.clone() }.into()],
    })
}
