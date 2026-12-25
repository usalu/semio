//! 🔺️ Sparse diff builder of `create-stock`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_stock, Nest2dRefusal, stock, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{duplicate, insert_stock, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::CreateStock, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    validate_stock(&payload.stock)?;
    if stock(base, &payload.stock.id).is_some() {
        return Err(duplicate(&payload.stock.id));
    }
    let mut next = base.clone();
    insert_stock(&mut next, payload.stock.clone());
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::CreateStock, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
