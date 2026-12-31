//! 🔺️ Sparse diff builder of `delete-stock`.

use crate::mutations::kind_restore::{check_delete, Owner};
use crate::schema::snapshot::{Nest2dRefusal, stock, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{missing_stock};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::DeleteStock, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let current = stock(base, &payload.id).ok_or_else(|| missing_stock(&payload.id))?;
    check_delete(current, payload.expected.as_ref(), payload.expected_placements.as_deref(), base, Owner::Stock(&payload.id), &payload.id)?;
    let mut next = base.clone();
    next.stock.retain(|stock| stock.id != payload.id);
    next.placements.retain(|placement| placement.stock_id != payload.id);
    Ok(next)
}
