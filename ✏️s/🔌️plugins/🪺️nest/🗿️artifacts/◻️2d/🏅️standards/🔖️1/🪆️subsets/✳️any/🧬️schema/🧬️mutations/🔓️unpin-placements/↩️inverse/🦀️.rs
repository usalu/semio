//! ↩️ Exact inverse of `unpin-placements`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::pin_placements::PinPlacements;
use crate::standards::v1::subsets::any::schema::mutations::support::{changed_keys};
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, in application order.
pub fn inverse<Op>(payload: &super::UnpinPlacements, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<PinPlacements>,
{
    if super::diff::successor(payload, base).map_or(true, |next| next == *base) {
        return Ok(Vec::new());
    }
    Ok(changed_keys(base, &payload.keys, false).map(|keys| PinPlacements { keys }.into()).into_iter().collect())
}
