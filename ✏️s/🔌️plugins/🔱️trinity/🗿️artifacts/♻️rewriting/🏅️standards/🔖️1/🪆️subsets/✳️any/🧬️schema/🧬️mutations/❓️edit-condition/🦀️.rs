//! ❓️ Rewriting mutation `edit-condition`: writes or clears the condition that filters matches, or the condition of one forbidden group.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// ❓️ `edit-condition` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "edit-condition")]
pub struct EditCondition {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub new_condition: Option<String>,
}

/// 🏗️ Builder of `edit-condition` for any aggregate that wraps it.
pub fn edit_condition<Op>(group: Option<String>, new_condition: Option<String>) -> Op
where
    Op: From<EditCondition>,
{
    Op::from(EditCondition { group, new_condition })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for EditCondition
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<EditCondition>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "edit", entity: "condition", kind: "edit-condition", record: "EditedCondition" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match &self.group {
            None => semio_ui_locale::LocalizedLabel::native("Edit rule condition", "Regelbedingung bearbeiten"),
            Some(group) => semio_ui_locale::LocalizedLabel::native(&format!("Edit condition of forbidden group \"{group}\""), &format!("Bedingung der Verbotsgruppe \"{group}\" bearbeiten")),
        }
    }
    fn target(&self) -> Vec<String> {
        match &self.group {
            None => vec!["condition".to_string()],
            Some(group) => vec!["groups".to_string(), group.clone()],
        }
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for EditCondition
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<EditCondition>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
