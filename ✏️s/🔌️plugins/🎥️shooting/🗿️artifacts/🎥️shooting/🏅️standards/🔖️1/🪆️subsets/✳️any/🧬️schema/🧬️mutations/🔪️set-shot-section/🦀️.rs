//! 🔪️ Assigns or clears the cut plane of a shot's plan or section drawing.

use crate::diff::ShootingDiff;
use crate::{ShootingSection, ShootingSnapshot};
use protocol::{MutationKind, SemanticDescriptor};

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SetShotSection {
    pub id: String,
    #[value(required)]
    pub section: Option<ShootingSection>,
}

impl<Op> MutationKind<ShootingSnapshot, Op> for SetShotSection
where
    Op: protocol::Mutation<ShootingSnapshot, Diff = ShootingDiff> + From<SetShotSection>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "shot-section", kind: "set-shot-section", record: "SetShotSection" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.section {
            Some(_) => semio_ui_locale::LocalizedLabel::native(&format!("Set section cut of shot \"{}\"", self.id), &format!("Schnitt der Aufnahme \"{}\" festlegen", self.id)),
            None => semio_ui_locale::LocalizedLabel::native(&format!("Clear section cut of shot \"{}\"", self.id), &format!("Schnitt der Aufnahme \"{}\" entfernen", self.id)),
        }
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<ShootingSnapshot, Op> for SetShotSection
where
    Op: protocol::ColdMutation<ShootingSnapshot, ReferenceDiff = ShootingDiff> + From<SetShotSection>,
{
    fn diff(&self, base: &ShootingSnapshot) -> protocol::MutationOutcome<ShootingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &ShootingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
