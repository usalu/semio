//! 📄️ Sets the local waiting-copies page.

use super::{Nest3dTransient, Nest3dTransientDiff};

/// 📄️ Sets the local waiting-copies page.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "set-waiting-page")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetWaitingPage {
    pub waiting_page: u32,
}

impl<Op> protocol::MutationKind<Nest3dTransient, Op> for SetWaitingPage
where
    Op: protocol::Mutation<Nest3dTransient, Diff = Nest3dTransientDiff> + From<SetWaitingPage>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "waiting-page", kind: "set-waiting-page", record: "SetWaitingPage" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set Waiting Page", "Seite wartender Stücke setzen") }
    fn target(&self) -> Vec<String> { vec!["waiting-page".into()] }
}

impl<Op> protocol::ColdMutationKind<Nest3dTransient, Op> for SetWaitingPage
where
    Op: protocol::ColdMutation<Nest3dTransient, ReferenceDiff = Nest3dTransientDiff> + From<SetWaitingPage>,
{
    fn diff(&self, base: &Nest3dTransient) -> protocol::MutationOutcome<Nest3dTransientDiff> {
        let diff = Nest3dTransientDiff { waiting_page: (base.waiting_page != self.waiting_page).then_some(self.waiting_page), ..Default::default() };
        if protocol::DiffAlgebra::<Nest3dTransient>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The mutation changes nothing. / Die Mutation ändert nichts.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Nest3dTransient) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(SetWaitingPage { waiting_page: base.waiting_page })])
    }
}
