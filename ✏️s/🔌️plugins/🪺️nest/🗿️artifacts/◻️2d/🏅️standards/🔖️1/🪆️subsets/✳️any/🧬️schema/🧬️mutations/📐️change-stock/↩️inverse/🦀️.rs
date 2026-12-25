//! ↩️ Exact inverse of `change-stock`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::change_stock::ChangeStock;
use crate::standards::v1::subsets::any::schema::mutations::support::{restore};
use crate::standards::v1::subsets::any::schema::mutations::move_placements::MovePlacements;
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, listed in undo order: the engine applies them last first.
pub fn inverse<Op>(payload: &super::ChangeStock, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<ChangeStock> + From<MovePlacements>,
{
    let Ok(next) = super::diff::successor(payload, base) else { return Ok(Vec::new()) };
    if next == *base {
        return Ok(Vec::new());
    }
    let Some(old) = base.stock.iter().find(|stock| stock.id == payload.stock.id) else { return Ok(Vec::new()) };
    let mut steps: Vec<Op> = restore(base, &next).into_iter().collect();
    steps.push(ChangeStock { stock: old.clone() }.into());
    Ok(steps)
}
