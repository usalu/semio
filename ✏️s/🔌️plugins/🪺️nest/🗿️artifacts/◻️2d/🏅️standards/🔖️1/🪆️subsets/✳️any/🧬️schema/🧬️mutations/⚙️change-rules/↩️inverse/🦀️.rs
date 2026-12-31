//! ↩️ Exact inverse of `change-rules`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::change_rules::ChangeRules;
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, in application order.
pub fn inverse<Op>(payload: &super::ChangeRules, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<ChangeRules>,
{
    if super::diff::successor(payload, base).map_or(true, |next| next == *base) {
        return Ok(Vec::new());
    }
    Ok(vec![ChangeRules { edit: payload.edit.inverse() }.into()])
}
