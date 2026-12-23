//! 🏷️ Rewriting mutation `rename-rule-variable`: renames a node or edge variable in the graph, the condition, the assignments and the layout at once.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🏷️ `rename-rule-variable` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "rename-rule-variable")]
pub struct RenameRuleVariable {
    pub from: String,
    pub to: String,
}

/// 🏗️ Builder of `rename-rule-variable` for any aggregate that wraps it.
pub fn rename_rule_variable<Op>(from: String, to: String) -> Op
where
    Op: From<RenameRuleVariable>,
{
    Op::from(RenameRuleVariable { from, to })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for RenameRuleVariable
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<RenameRuleVariable>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "rename", entity: "rule-variable", kind: "rename-rule-variable", record: "RenamedRuleVariable" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Rename rule variable \"{}\" to \"{}\"", self.from, self.to), &format!("Regelvariable \"{}\" in \"{}\" umbenennen", self.from, self.to))
    }
    fn target(&self) -> Vec<String> {
        vec![self.from.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for RenameRuleVariable
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<RenameRuleVariable>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
