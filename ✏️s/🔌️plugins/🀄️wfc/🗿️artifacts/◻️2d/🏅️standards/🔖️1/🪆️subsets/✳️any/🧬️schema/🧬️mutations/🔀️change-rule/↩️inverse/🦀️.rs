//! ↩️ Inverse for `ChangeRule` — restores the base fields (empty when the target is gone).

use crate::schema::snapshot::Wfc2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::change_rule::change_rule;

pub fn inverse<Op>(payload: &super::ChangeRule, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule::ChangeRule>,
{
    Ok(match base.rules.iter().find(|rule| rule.id == payload.id) {
        Some(rule) => vec![change_rule(payload.id.clone(), rule.tile_a_id.clone(), rule.tile_b_id.clone(), rule.relation.clone(), rule.allowed)],
        None => Vec::new(),
    })
}
