//! ↩️ Inverse for `ChangeRule` — restores the base values of the rule (empty when the rule is gone).

use crate::schema::snapshot::*;
use crate::standards::v1::subsets::any::schema::mutations::change_rule::change_rule;

pub fn inverse<Op>(payload: &super::ChangeRule, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule::ChangeRule>,
{
    Ok(match base.rules.iter().find(|rule| rule.id == payload.id) {
        Some(rule) => vec![change_rule(rule.id.clone(), rule.tile_a_id.clone(), rule.tile_b_id.clone(), rule.direction, rule.allowed)],
        None => Vec::new(),
    })
}
