//! 🔺️ Sparse diff of `remove-parameter-spec`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::rule::keyed;
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::RemoveParameterSpec, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let name = &payload.name;
    if keyed(&base.rule.parameters, name).is_none() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Parameter \"{name}\" is already absent."));
    }
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { parameters: Some(MapDelta::remove(name.clone())), ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
