//! ♟️ Rewriting mutation `change-strategy`: replaces the application strategy.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// ♟️ `change-strategy` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-strategy")]
pub struct ChangeStrategy {
    pub new_strategy: crate::standards::v1::subsets::any::schema::rule::RuleStrategy,
}

/// 🏗️ Builder of `change-strategy` for any aggregate that wraps it.
pub fn change_strategy<Op>(new_strategy: crate::standards::v1::subsets::any::schema::rule::RuleStrategy) -> Op
where
    Op: From<ChangeStrategy>,
{
    Op::from(ChangeStrategy { new_strategy })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for ChangeStrategy
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<ChangeStrategy>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "strategy", kind: "change-strategy", record: "ChangedStrategy" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change rule strategy", "Anwendungsstrategie ändern")
    }
    fn target(&self) -> Vec<String> {
        vec!["strategy".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for ChangeStrategy
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<ChangeStrategy>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
