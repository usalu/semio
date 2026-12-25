//! ↩️ Exact inverse of `create-part`, listed in undo order.

use crate::schema::mutations::delete_part::DeletePart;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::CreatePart, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::create_part::CreatePart> + From<crate::schema::mutations::delete_part::DeletePart>,
{
    Ok(match base.part(&payload.part.id) {
        Some(_) => Vec::new(),
        None => vec![DeletePart { id: payload.part.id.clone() }.into()],
    })
}
