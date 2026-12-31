//! 📐️ Direct rewriting mutation — `ChangeRuleLayoutPoint`: upserts one key on the `rule_layout` map (the
//! rule-editor position of a pattern var/node).
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 📐️ `change-rule-layout-point` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-rule-layout-point")]
pub struct ChangeRuleLayoutPoint {
    pub key: String,
    #[dsl(block)]
    pub new_point: LayoutPoint,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_rule_layout_point<Op>(key: String, new_point: LayoutPoint) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::ChangeRuleLayoutPoint>,
{
    Op::from(ChangeRuleLayoutPoint { key, new_point })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for ChangeRuleLayoutPoint
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<ChangeRuleLayoutPoint> + From<crate::standards::v1::subsets::any::schema::mutations::remove_rule_layout_point::RemoveRuleLayoutPoint>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "rule-layout-point", kind: "change-rule-layout-point", record: "ChangedRuleLayoutPoint" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change rule layout point \"{}\"", self.key), &format!("Layoutpunkt der Regel \"{}\" ändern", self.key))
    }
    fn target(&self) -> Vec<String> {
        vec![self.key.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for ChangeRuleLayoutPoint
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<ChangeRuleLayoutPoint> + From<crate::standards::v1::subsets::any::schema::mutations::remove_rule_layout_point::RemoveRuleLayoutPoint>,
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
    //! 🔺️ Sparse diff builder for `ChangeRuleLayoutPoint`.
    use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::ChangeRuleLayoutPoint, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        if base.rule_layout.get(&payload.key) == Some(&payload.new_point) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule layout point \"{}\" is unchanged.", payload.key));
        }
        let layout = MapDelta::set(payload.key.clone(), payload.new_point);
        protocol::MutationOutcome::new(RewritingDiff { rule_layout: Some(layout), ..Default::default() })
    }
    //#endregion 🔖️Diff

}

pub mod inverse {
    //! ↩️ Inverse for `ChangeRuleLayoutPoint` — the OLD point looked up from BASE: `change` back to it
    //! if the key existed, `remove` if it was previously absent.
    use crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::change_rule_layout_point;
    use crate::standards::v1::subsets::any::schema::mutations::remove_rule_layout_point::remove_rule_layout_point;

    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::ChangeRuleLayoutPoint, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::ChangeRuleLayoutPoint> + From<crate::standards::v1::subsets::any::schema::mutations::remove_rule_layout_point::RemoveRuleLayoutPoint>,
    {
        Ok((|| {
        match base.rule_layout.get(&payload.key) {
            Some(old) => vec![change_rule_layout_point(payload.key.clone(), *old)],
            None => vec![remove_rule_layout_point(payload.key.clone())],
        }

        })())
    }
    //#endregion 🔖️Inverse

}
