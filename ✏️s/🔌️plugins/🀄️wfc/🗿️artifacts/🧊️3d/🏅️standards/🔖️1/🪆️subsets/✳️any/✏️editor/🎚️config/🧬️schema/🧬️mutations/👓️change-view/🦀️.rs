//! 👓️ Change View in the WFC 3D config facet — what the 3d preview shows around the selection, and how far.

use super::{Wfc3dConfig, Wfc3dConfigDiff};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(test, serde(rename_all = "camelCase", deny_unknown_fields))]
#[dsl(keyword = "change-view")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeView {
    pub view_mode: String,
    pub neighbour_depth: u32,
}

impl<Op> protocol::MutationKind<Wfc3dConfig, Op> for ChangeView
where
    Op: protocol::Mutation<Wfc3dConfig, Diff = Wfc3dConfigDiff> + From<ChangeView>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "view", kind: "change-view", record: "ChangeView" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change View", "Ansicht ändern")
    }
    fn target(&self) -> Vec<String> {
        vec!["view".into()]
    }
}

impl<Op> protocol::ColdMutationKind<Wfc3dConfig, Op> for ChangeView
where
    Op: protocol::ColdMutation<Wfc3dConfig, ReferenceDiff = Wfc3dConfigDiff> + From<ChangeView>,
{
    fn diff(&self, base: &Wfc3dConfig) -> protocol::MutationOutcome<Wfc3dConfigDiff> {
        let diff = Wfc3dConfigDiff { view_mode: (base.view_mode != self.view_mode).then(|| self.view_mode.clone()), neighbour_depth: (base.neighbour_depth != self.neighbour_depth).then_some(self.neighbour_depth), ..Default::default() };
        if protocol::DiffAlgebra::<Wfc3dConfig>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The pane already shows that view.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Wfc3dConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(ChangeView { view_mode: base.view_mode.clone(), neighbour_depth: base.neighbour_depth })])
    }
}
