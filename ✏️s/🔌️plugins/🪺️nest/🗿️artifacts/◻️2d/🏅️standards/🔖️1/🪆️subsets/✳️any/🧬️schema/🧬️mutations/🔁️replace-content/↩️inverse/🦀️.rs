//! ↩️ Exact inverse of `replace-content`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent;
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, in application order.
pub fn inverse<Op>(payload: &super::ReplaceContent, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<ReplaceContent>,
{
    if super::diff::successor(payload, base).map_or(true, |next| next == *base) {
        return Ok(Vec::new());
    }
    Ok(vec![ReplaceContent { snapshot: base.clone() }.into()])
}
