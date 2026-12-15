//! ↩️ Inverse for `ChangeRule` — restores the rule's BASE relation and verdict (missing id ⇒ empty).

use crate::standards::v1::subsets::any::schema::mutations::change_rule::change_rule;
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn inverse<Op>(payload: &super::ChangeRule, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule::ChangeRule>,
{
    let Some(rule) = base.rules.iter().find(|rule| rule.id == payload.id) else {
        return Ok(Vec::new());
    };
    Ok(vec![change_rule(rule.id.clone(), rule.relation.clone(), rule.allowed)])
}
