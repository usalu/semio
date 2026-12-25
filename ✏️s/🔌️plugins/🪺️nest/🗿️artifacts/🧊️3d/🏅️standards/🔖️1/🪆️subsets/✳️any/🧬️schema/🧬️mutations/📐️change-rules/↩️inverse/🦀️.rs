//! ↩️ Exact inverse of `change-rules`, listed in undo order.

use super::ChangeRules;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::ChangeRules, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::change_rules::ChangeRules>,
{
    Ok(vec![ChangeRules { rules: base.rules.clone() }.into()])
}
