//! 🔺️ Sparse diff builder of `change-stock`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_stock, Nest2dRefusal, stock, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{missing_stock, insert_stock, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::ChangeStock, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    validate_stock(&payload.stock)?;
    if stock(base, &payload.stock.id).is_none() {
        return Err(missing_stock(&payload.stock.id));
    }
    let mut next = base.clone();
    next.stock.retain(|stock| stock.id != payload.stock.id);
    insert_stock(&mut next, payload.stock.clone());
    next.placements.retain(|placement| placement.stock_id != payload.stock.id || placement.stock_copy < payload.stock.quantity);
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::ChangeStock, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
