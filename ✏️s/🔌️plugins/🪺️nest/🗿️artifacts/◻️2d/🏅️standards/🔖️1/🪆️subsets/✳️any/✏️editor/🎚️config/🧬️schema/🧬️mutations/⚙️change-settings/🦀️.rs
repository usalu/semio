//! ⚙️ Changes pin on drop, snapping, labels and the active tool.

use super::{Nest2dConfig, Nest2dConfigDiff};

/// ⚙️ Changes pin on drop, snapping, labels and the active tool.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "change-settings")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeSettings {
    pub pin_on_drop: bool,
    pub snapping: bool,
    pub show_labels: bool,
    pub active_tool: String,
}

impl<Op> protocol::MutationKind<Nest2dConfig, Op> for ChangeSettings
where
    Op: protocol::Mutation<Nest2dConfig, Diff = Nest2dConfigDiff> + From<ChangeSettings>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "settings", kind: "change-settings", record: "ChangeSettings" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Editor Settings", "Editor-Einstellungen ändern")
    }
    fn target(&self) -> Vec<String> {
        vec!["settings".into()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dConfig, Op> for ChangeSettings
where
    Op: protocol::ColdMutation<Nest2dConfig, ReferenceDiff = Nest2dConfigDiff> + From<ChangeSettings>,
{
    fn diff(&self, base: &Nest2dConfig) -> protocol::MutationOutcome<Nest2dConfigDiff> {
        let diff = Nest2dConfigDiff { pin_on_drop: (base.pin_on_drop != self.pin_on_drop).then(|| self.pin_on_drop.clone()), snapping: (base.snapping != self.snapping).then(|| self.snapping.clone()), show_labels: (base.show_labels != self.show_labels).then(|| self.show_labels.clone()), active_tool: (base.active_tool != self.active_tool).then(|| self.active_tool.clone()), ..Default::default() };
        if protocol::DiffAlgebra::<Nest2dConfig>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The mutation changes nothing. / Die Mutation ändert nichts.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Nest2dConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(ChangeSettings { pin_on_drop: base.pin_on_drop.clone(), snapping: base.snapping.clone(), show_labels: base.show_labels.clone(), active_tool: base.active_tool.clone() })])
    }
}
