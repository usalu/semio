//! ↩️ Exact inverse of `create-part`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::delete_part::DeletePart;
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, in application order.
pub fn inverse<Op>(payload: &super::CreatePart, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<DeletePart>,
{
    if super::diff::successor(payload, base).map_or(true, |next| next == *base) {
        return Ok(Vec::new());
    }
    Ok(vec![DeletePart { id: payload.part.id.clone() }.into()])
}
