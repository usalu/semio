//! 🔺️ Sparse diff builder of `delete-stock`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dRefusal, stock, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{missing_stock, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::DeleteStock, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    if stock(base, &payload.id).is_none() {
        return Err(missing_stock(&payload.id));
    }
    let mut next = base.clone();
    next.stock.retain(|stock| stock.id != payload.id);
    next.placements.retain(|placement| placement.stock_id != payload.id);
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::DeleteStock, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
