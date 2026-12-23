//! 🚦️ ChangeStepCondition sets the condition under which one page is shown (a `None` shows it always).
use crate::{FormsDiff, FormsSnapshot};
use crate::playbook::PlaybookExpr as FormExpr;
use protocol::{MutationKind, SemanticDescriptor};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeStepCondition {
    pub id: String,
    pub new_condition: Option<FormExpr>,
    /// 🔒️ The value an undo expects to still hold; a different one refuses the event instead of overwriting it.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<crate::schema::diff::FormsOptionalExpr>,
}

impl<Op> MutationKind<FormsSnapshot, Op> for ChangeStepCondition
where
    Op: protocol::Mutation<FormsSnapshot, Diff = FormsDiff> + From<ChangeStepCondition>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "step-condition", kind: "change-step-condition", record: "ChangedStepCondition" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change condition of step \"{}\"", self.id), &format!("Bedingung von Schritt \"{}\" ändern", self.id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<FormsSnapshot, Op> for ChangeStepCondition
where
    Op: protocol::ColdMutation<FormsSnapshot, ReferenceDiff = FormsDiff> + From<ChangeStepCondition>,
{
    fn diff(&self, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> {
        crate::standards::v1::subsets::any::schema::mutations::component::change_step_condition::diff::diff(self, base)
    }
    fn inverse(&self, base: &FormsSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        crate::standards::v1::subsets::any::schema::mutations::component::change_step_condition::inverse::inverse(self, base)
    }
}
