//! ↩️ Exact inverse of `change-rules`, listed in undo order.

use super::ChangeRules;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::ChangeRules, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::change_rules::ChangeRules>,
{
    let mut rules = base.rules.clone();
    if !payload.edit.apply(&mut rules) || rules == base.rules || rules.validate().is_err() { return Ok(Vec::new()); }
    Ok(vec![ChangeRules { edit: payload.edit.inverse() }.into()])
}
