//! ↩️ Exact inverse of `set-placements`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::set_placements::SetPlacements;
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, in application order.
pub fn inverse<Op>(payload: &super::SetPlacements, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<SetPlacements>,
{
    if super::diff::successor(payload, base).map_or(true, |next| next == *base) {
        return Ok(Vec::new());
    }
    Ok(vec![SetPlacements { placements: base.placements.clone() }.into()])
}
