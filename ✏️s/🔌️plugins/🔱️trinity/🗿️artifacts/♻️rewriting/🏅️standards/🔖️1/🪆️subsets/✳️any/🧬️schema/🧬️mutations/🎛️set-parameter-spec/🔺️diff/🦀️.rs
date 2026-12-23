//! 🔺️ Sparse diff of `set-parameter-spec`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::support;
use crate::standards::v1::subsets::any::schema::rule::keyed;
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::SetParameterSpec, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let parameter = &payload.parameter;
    if let Some(fault) = support::property_fault(&parameter.name) {
        return protocol::MutationOutcome::fatal("mutation.invariant", fault, [parameter.name.clone()]);
    }
    if keyed(&base.rule.parameters, &parameter.name) == Some(parameter) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Parameter \"{}\" is already up to date.", parameter.name));
    }
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { parameters: Some(MapDelta::set(parameter.name.clone(), parameter.clone())), ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
