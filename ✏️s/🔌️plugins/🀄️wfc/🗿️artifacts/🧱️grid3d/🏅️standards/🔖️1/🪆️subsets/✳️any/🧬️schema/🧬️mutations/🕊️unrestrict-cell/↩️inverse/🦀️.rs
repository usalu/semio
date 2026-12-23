//! ↩️ Inverse for `UnrestrictCell`: the restriction that was lifted.

use crate::standards::v1::subsets::any::schema::mutations::restrict_cell::restrict_cell;
use crate::schema::snapshot::*;

pub fn inverse<Op>(payload: &super::UnrestrictCell, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restrict_cell::RestrictCell>,
{
    Ok(restricted_index(base, payload.x, payload.y, payload.z).map(|index| restrict_cell(base.restricted[index].clone())).into_iter().collect())
}
