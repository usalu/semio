//! ↩️ Inverse for `ChangeRule` — restores the base direction and permission (empty when the rule is gone).

use crate::schema::snapshot::Grid2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::change_rule::change_rule;

pub fn inverse<Op>(payload: &super::ChangeRule, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule::ChangeRule>,
{
    Ok(match base.rules.iter().find(|rule| rule.id == payload.id) {
        Some(rule) => vec![change_rule(payload.id.clone(), rule.direction, rule.allowed)],
        None => Vec::new(),
    })
}
