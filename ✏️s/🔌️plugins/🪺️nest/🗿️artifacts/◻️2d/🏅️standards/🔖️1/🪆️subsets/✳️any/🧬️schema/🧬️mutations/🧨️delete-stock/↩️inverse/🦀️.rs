//! ↩️ Exact inverse of `delete-stock`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::create_stock::CreateStock;
use crate::standards::v1::subsets::any::schema::mutations::support::{restore};
use crate::standards::v1::subsets::any::schema::mutations::move_placements::MovePlacements;
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, listed in undo order: the engine applies them last first.
pub fn inverse<Op>(payload: &super::DeleteStock, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<CreateStock> + From<MovePlacements>,
{
    let Ok(next) = super::diff::successor(payload, base) else { return Ok(Vec::new()) };
    if next == *base {
        return Ok(Vec::new());
    }
    let Some(old) = base.stock.iter().find(|stock| stock.id == payload.id) else { return Ok(Vec::new()) };
    let mut steps: Vec<Op> = restore(base, &next).into_iter().collect();
    steps.push(CreateStock { stock: old.clone() }.into());
    Ok(steps)
}
