//! 🥪️ Changes the section plane and the loading step of one pane.

use super::{Nest3dConfig, Nest3dConfigDiff};

/// 🥪️ Changes the section plane and the loading step of one pane.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "change-view")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeView {
    pub section_axis: String,
    pub section_fraction: f64,
    pub load_step: u64,
    pub target_reveal: String,
}

impl<Op> protocol::MutationKind<Nest3dConfig, Op> for ChangeView
where
    Op: protocol::Mutation<Nest3dConfig, Diff = Nest3dConfigDiff> + From<ChangeView>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "view", kind: "change-view", record: "ChangeView" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change View", "Ansicht ändern")
    }
    fn target(&self) -> Vec<String> {
        vec!["view".into()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest3dConfig, Op> for ChangeView
where
    Op: protocol::ColdMutation<Nest3dConfig, ReferenceDiff = Nest3dConfigDiff> + From<ChangeView>,
{
    fn diff(&self, base: &Nest3dConfig) -> protocol::MutationOutcome<Nest3dConfigDiff> {
        let diff = Nest3dConfigDiff { section_axis: (base.section_axis != self.section_axis).then(|| self.section_axis.clone()), section_fraction: (base.section_fraction != self.section_fraction).then(|| self.section_fraction.clone()), load_step: (base.load_step != self.load_step).then(|| self.load_step.clone()), target_reveal: (base.target_reveal != self.target_reveal).then(|| self.target_reveal.clone()), ..Default::default() };
        if protocol::DiffAlgebra::<Nest3dConfig>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The mutation changes nothing. / Die Mutation ändert nichts.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Nest3dConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(ChangeView { section_axis: base.section_axis.clone(), section_fraction: base.section_fraction.clone(), load_step: base.load_step.clone(), target_reveal: base.target_reveal.clone() })])
    }
}
