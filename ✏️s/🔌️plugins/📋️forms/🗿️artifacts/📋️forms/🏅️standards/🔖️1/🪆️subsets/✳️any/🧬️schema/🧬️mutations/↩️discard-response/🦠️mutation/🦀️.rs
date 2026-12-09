//! 📨️ DiscardResponse persists one semantic response event.
use crate::{FormsDiff, FormsSnapshot};
use protocol::{MutationKind, SemanticDescriptor};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct DiscardResponse {
    pub id: String,
}

impl<Op> MutationKind<FormsSnapshot, Op> for DiscardResponse
where
    Op: protocol::Mutation<FormsSnapshot, Diff = FormsDiff> + From<DiscardResponse>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "discard", entity: "response", kind: "discard-response", record: "DiscardedResponse" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Retract Response", "Antwort zurückziehen") }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}

impl<Op> protocol::ColdMutationKind<FormsSnapshot, Op> for DiscardResponse
where
    Op: protocol::ColdMutation<FormsSnapshot, ReferenceDiff = FormsDiff> + From<DiscardResponse> + From<crate::schema::mutations::commit_response::mutation::CommitResponse>,
{
    fn diff(&self, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> { crate::standards::v1::subsets::any::schema::mutations::component::discard_response::diff::diff(self, base) }
    fn inverse(&self, base: &FormsSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({ crate::standards::v1::subsets::any::schema::mutations::component::discard_response::inverse::inverse(self, base)? 
    })
}
}
