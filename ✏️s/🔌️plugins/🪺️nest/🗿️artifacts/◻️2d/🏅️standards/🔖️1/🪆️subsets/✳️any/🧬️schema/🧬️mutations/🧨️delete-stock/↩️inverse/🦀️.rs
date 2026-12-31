//! ↩️ An atomic restoration of the deleted kind and its placements.

use crate::mutations::{create_stock::CreateStock, kind_restore::Owner, support::missing_stock};
use crate::schema::snapshot::{stock, Nest2dRefusal, Nest2dSnapshot};

pub(super) fn leaf(payload: &super::DeleteStock, base: &Nest2dSnapshot) -> Result<CreateStock, Nest2dRefusal> {
    let stock = stock(base, &payload.id).ok_or_else(|| missing_stock(&payload.id))?.clone();
    let owner = Owner::Stock(&payload.id);
    let placements = owner.rows(base);
    let counterpart_sources = owner.counterpart_sources(base, &placements)?;
    Ok(CreateStock { stock, placements, counterpart_sources })
}
