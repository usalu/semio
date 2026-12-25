//! 🧊️ Whole-value reference semantics of `move-selection`.
use super::MoveSelection;
use crate::{diff::ReferenceEnergyModelDiff as EnergyModelDiff, snapshot::reference::EnergyModelSnapshot};

impl<Op> protocol::MutationKind<EnergyModelSnapshot, Op> for MoveSelection
where
    Op: protocol::Mutation<EnergyModelSnapshot, Diff = EnergyModelDiff> + From<MoveSelection>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "move", entity: "selection", kind: "move-selection", record: "MovedSelection" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let [x, y, z] = self.offset_m;
        semio_ui_locale::LocalizedLabel::native(&format!("Move {} objects by {x}, {y}, {z} m", self.ids.len()), &format!("{} Objekte um {x}, {y}, {z} m verschieben", self.ids.len()))
    }

    fn target(&self) -> Vec<String> {
        self.ids.iter().map(|id| id.0.to_string()).collect()
    }
}

impl<Op> protocol::ColdMutationKind<EnergyModelSnapshot, Op> for MoveSelection
where
    Op: protocol::ColdMutation<EnergyModelSnapshot, ReferenceDiff = EnergyModelDiff>
        + From<MoveSelection>
        + From<crate::surface_properties_mutations::ReplaceSurfaceVertices>
        + From<crate::surface_properties_mutations::ChangeSurfaceClass>
        + From<crate::boundary_mutations::ChangeSurfaceBoundaryCondition>
        + From<crate::boundary_mutations::ChangeSurfaceSunExposed>
        + From<crate::boundary_mutations::ChangeSurfaceWindExposed>
        + From<crate::boundary_mutations::ConnectSurfaces>
        + From<crate::fenestration_geometry_mutations::ReplaceFenestrationVertices>
        + From<crate::fenestration_geometry_mutations::ChangeFenestrationSillHeight>
        + From<crate::fenestration_geometry_mutations::ChangeFenestrationHeight>
        + From<crate::fenestration_geometry_mutations::ChangeFenestrationArea>
        + From<crate::zone_mutations::ChangeZoneVolume>,
{
    fn diff(&self, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
