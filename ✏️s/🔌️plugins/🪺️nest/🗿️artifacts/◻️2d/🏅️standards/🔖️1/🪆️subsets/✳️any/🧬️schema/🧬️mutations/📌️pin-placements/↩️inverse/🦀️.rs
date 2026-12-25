//! ↩️ Exact inverse of `pin-placements`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::unpin_placements::UnpinPlacements;
use crate::standards::v1::subsets::any::schema::mutations::support::{changed_keys};
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, in application order.
pub fn inverse<Op>(payload: &super::PinPlacements, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<UnpinPlacements>,
{
    if super::diff::successor(payload, base).map_or(true, |next| next == *base) {
        return Ok(Vec::new());
    }
    Ok(changed_keys(base, &payload.keys, true).map(|keys| UnpinPlacements { keys }.into()).into_iter().collect())
}
