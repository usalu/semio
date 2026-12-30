//! 🧩️ Assigns a shot's ordered asset selection or restores active-asset inheritance.
use crate::diff::ShootingDiff;
use crate::{ShootingShotSource, ShootingSnapshot};
use protocol::{MutationKind, SemanticDescriptor};

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SetShotSources {
    pub id: String,
    #[value(required)]
    pub sources: Option<Vec<ShootingShotSource>>,
}

impl<Op> MutationKind<ShootingSnapshot, Op> for SetShotSources
where Op: protocol::Mutation<ShootingSnapshot, Diff = ShootingDiff> + From<SetShotSources> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "shot-sources", kind: "set-shot-sources", record: "SetShotSources" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set sources of shot \"{}\"", self.id), &format!("Quellen der Aufnahme \"{}\" festlegen", self.id))
    }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<ShootingSnapshot, Op> for SetShotSources
where Op: protocol::ColdMutation<ShootingSnapshot, ReferenceDiff = ShootingDiff> + From<SetShotSources> {
    fn diff(&self, base: &ShootingSnapshot) -> protocol::MutationOutcome<ShootingDiff> { super::diff::diff(self, base) }
    fn inverse(&self, base: &ShootingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { super::inverse::inverse(self, base) }
}
