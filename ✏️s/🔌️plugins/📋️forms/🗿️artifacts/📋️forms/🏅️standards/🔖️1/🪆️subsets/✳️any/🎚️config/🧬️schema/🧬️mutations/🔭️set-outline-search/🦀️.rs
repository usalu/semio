//! 🔭️ Set Outline Search in the Forms configuration channel.

use crate::forms_config::component::mutations::*;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-outline-search")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetOutlineSearch {
    pub query: String,
}

impl<Op> protocol::MutationKind<FormsConfig, Op> for SetOutlineSearch
where
    Op: protocol::Mutation<FormsConfig, Diff = FormsConfigDiff> + From<SetOutlineSearch>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "outline-search", kind: "set-outline-search", record: "SetOutlineSearch" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Search Pages and Questions", "Seiten und Fragen durchsuchen")
    }
    fn target(&self) -> Vec<String> {
        vec!["outline-search".into()]
    }
}

impl<Op> protocol::ColdMutationKind<FormsConfig, Op> for SetOutlineSearch
where
    Op: protocol::ColdMutation<FormsConfig, ReferenceDiff = FormsConfigDiff> + From<SetOutlineSearch>,
{
    fn diff(&self, _base: &FormsConfig) -> protocol::MutationOutcome<FormsConfigDiff> {
        protocol::MutationOutcome::new(FormsConfigDiff { outline_search: Some(self.query.clone()), ..Default::default() })
    }
    fn inverse(&self, base: &FormsConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(SetOutlineSearch { query: base.outline_search.clone() })])
    }
}
