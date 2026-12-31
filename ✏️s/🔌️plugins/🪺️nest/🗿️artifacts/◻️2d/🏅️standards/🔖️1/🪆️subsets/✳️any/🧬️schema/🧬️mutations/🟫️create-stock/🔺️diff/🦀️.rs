//! 🔺️ Sparse diff builder of `create-stock`.

use crate::mutations::kind_restore::{restore_rows, Owner};
use crate::schema::snapshot::{validate_stock, Nest2dRefusal, stock, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{duplicate, insert_stock};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::CreateStock, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    validate_stock(&payload.stock)?;
    if stock(base, &payload.stock.id).is_some() {
        return Err(duplicate(&payload.stock.id));
    }
    let mut next = base.clone();
    insert_stock(&mut next, payload.stock.clone());
    restore_rows(&mut next, Owner::Stock(&payload.stock.id), &payload.placements, &payload.counterpart_sources)?;
    Ok(next)
}
