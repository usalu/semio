//! 🗑️ Direct rewriting mutation — `RemoveRuleLayoutPoint`: takes one key out of the `rule_layout` map.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🗑️ `remove-rule-layout-point` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "remove-rule-layout-point")]
pub struct RemoveRuleLayoutPoint {
    pub key: String,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn remove_rule_layout_point<Op>(key: String) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::remove_rule_layout_point::RemoveRuleLayoutPoint>,
{
    Op::from(RemoveRuleLayoutPoint { key })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for RemoveRuleLayoutPoint
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<RemoveRuleLayoutPoint> + From<crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::ChangeRuleLayoutPoint>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "remove", entity: "rule-layout-point", kind: "remove-rule-layout-point", record: "RemovedRuleLayoutPoint" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Remove rule layout point \"{}\"", self.key), &format!("Layoutpunkt der Regel \"{}\" entfernen", self.key))
    }
    fn target(&self) -> Vec<String> {
        vec![self.key.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for RemoveRuleLayoutPoint
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<RemoveRuleLayoutPoint> + From<crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::ChangeRuleLayoutPoint>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Mutation

pub mod diff {
    //! 🔺️ Sparse diff builder for `RemoveRuleLayoutPoint` — `None` signals a clear.
    use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::RemoveRuleLayoutPoint, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        if !base.rule_layout.contains_key(&payload.key) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule layout point \"{}\" is already absent.", payload.key));
        }
        let layout = MapDelta::remove(payload.key.clone());
        protocol::MutationOutcome::new(RewritingDiff { rule_layout: Some(layout), ..Default::default() })
    }
    //#endregion 🔖️Diff

}

pub mod inverse {
    //! ↩️ Inverse for `RemoveRuleLayoutPoint` — the OLD point looked up from BASE, restored via
    //! `change-rule-layout-point`. Missing key ⇒ `Vec::new()`.
    use crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::change_rule_layout_point;

    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::RemoveRuleLayoutPoint, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::ChangeRuleLayoutPoint>,
    {
        Ok((|| {
        base.rule_layout.get(&payload.key).map(|old| vec![change_rule_layout_point(payload.key.clone(), *old)]).unwrap_or_default()

        })())
    }
    //#endregion 🔖️Inverse

}
