//! ↩️ Exact inverse of `create-stock`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::delete_stock::DeleteStock;
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, in application order.
pub fn inverse<Op>(payload: &super::CreateStock, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<DeleteStock>,
{
    if super::diff::successor(payload, base).map_or(true, |next| next == *base) {
        return Ok(Vec::new());
    }
    Ok(vec![DeleteStock { id: payload.stock.id.clone() }.into()])
}
