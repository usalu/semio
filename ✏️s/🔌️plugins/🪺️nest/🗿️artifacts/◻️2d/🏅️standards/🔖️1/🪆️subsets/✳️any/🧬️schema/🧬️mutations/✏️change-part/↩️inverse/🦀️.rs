//! ↩️ Exact inverse of `change-part`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::change_part::ChangePart;
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, listed in undo order: the engine applies them last first.
pub fn inverse<Op>(payload: &super::ChangePart, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<ChangePart>,
{
    let Ok(next) = super::diff::successor(payload, base) else { return Ok(Vec::new()) };
    if next == *base {
        return Ok(Vec::new());
    }
    Ok(vec![ChangePart { id: payload.id.clone(), edit: payload.edit.inverse() }.into()])
}
