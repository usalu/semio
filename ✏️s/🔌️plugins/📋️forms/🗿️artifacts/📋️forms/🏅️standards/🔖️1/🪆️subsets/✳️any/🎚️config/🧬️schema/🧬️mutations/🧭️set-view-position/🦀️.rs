//! 🧭️ Set View Position in the Forms configuration channel.

use crate::forms_config::component::mutations::*;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-view-position")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetViewPosition {
    pub screen: u32,
    pub page: u32,
}

impl<Op> protocol::MutationKind<FormsConfig, Op> for SetViewPosition
where
    Op: protocol::Mutation<FormsConfig, Diff = FormsConfigDiff> + From<SetViewPosition>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "view-position", kind: "set-view-position", record: "SetViewPosition" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set View Position", "Ansichtsposition setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["view-position".into()]
    }
}

impl<Op> protocol::ColdMutationKind<FormsConfig, Op> for SetViewPosition
where
    Op: protocol::ColdMutation<FormsConfig, ReferenceDiff = FormsConfigDiff> + From<SetViewPosition>,
{
    fn diff(&self, _base: &FormsConfig) -> protocol::MutationOutcome<FormsConfigDiff> {
        protocol::MutationOutcome::new(FormsConfigDiff { viewer_screen: Some(self.screen), viewer_page: Some(self.page), ..Default::default() })
    }
    fn inverse(&self, base: &FormsConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(SetViewPosition { screen: base.viewer_screen, page: base.viewer_page })])
    }
}
