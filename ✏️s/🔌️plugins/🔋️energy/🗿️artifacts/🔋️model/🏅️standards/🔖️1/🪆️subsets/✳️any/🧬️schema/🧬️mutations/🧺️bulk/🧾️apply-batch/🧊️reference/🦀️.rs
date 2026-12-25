//! 🧊️ Whole-value reference semantics of `apply-batch`.
use super::ApplyBatch;
use crate::{diff::ReferenceEnergyModelDiff as EnergyModelDiff, snapshot::reference::EnergyModelSnapshot};
use semio_framework_value::{FromValue, ToValue};

impl<Op> protocol::MutationKind<EnergyModelSnapshot, Op> for ApplyBatch
where
    Op: protocol::Mutation<EnergyModelSnapshot, Diff = EnergyModelDiff> + From<ApplyBatch>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "apply", entity: "batch", kind: "apply-batch", record: "AppliedBatch" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let count: u32 = self.groups.iter().map(|group| group.count).sum();
        semio_ui_locale::LocalizedLabel::native(&format!("Apply {count} changes"), &format!("{count} Änderungen anwenden"))
    }

    fn target(&self) -> Vec<String> {
        self.ids()
    }
}

impl<Op> protocol::ColdMutationKind<EnergyModelSnapshot, Op> for ApplyBatch
where
    Op: protocol::ColdMutation<EnergyModelSnapshot, ReferenceDiff = EnergyModelDiff> + FromValue + ToValue + From<ApplyBatch>,
{
    fn diff(&self, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
        super::diff::diff::<Op>(self, base)
    }

    fn inverse(&self, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
