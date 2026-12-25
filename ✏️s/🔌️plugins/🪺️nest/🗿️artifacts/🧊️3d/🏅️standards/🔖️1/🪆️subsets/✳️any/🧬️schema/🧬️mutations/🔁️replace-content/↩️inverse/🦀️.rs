//! ↩️ Exact inverse of `replace-content`, listed in undo order.

use super::ReplaceContent;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::ReplaceContent, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::replace_content::ReplaceContent>,
{
    Ok(vec![ReplaceContent { content: base.clone() }.into()])
}
