//! ↩️ Exact inverse of `unplace-placements`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::support::{restore};
use crate::standards::v1::subsets::any::schema::mutations::move_placements::MovePlacements;
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, in application order.
pub fn inverse<Op>(payload: &super::UnplacePlacements, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<MovePlacements>,
{
    let Ok(next) = super::diff::successor(payload, base) else { return Ok(Vec::new()) };
    if next == *base {
        return Ok(Vec::new());
    }
    Ok(restore(base, &next).into_iter().collect())
}
