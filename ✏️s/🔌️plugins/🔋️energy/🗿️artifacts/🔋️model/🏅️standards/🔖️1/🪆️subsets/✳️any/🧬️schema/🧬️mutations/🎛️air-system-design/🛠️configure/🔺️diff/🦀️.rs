//! 🔺️ Cold central-air diff over one validated design change.

use super::ConfigureAirSystem;
use crate::{diff::{ModelPatch, ReferenceEnergyModelDiff}, snapshot::reference::EnergyModelSnapshot};
use protocol::MutationOutcome;

impl ConfigureAirSystem {
    /// 📏️ Computes the central-air diff against the supplied snapshot.
    pub fn reference_diff(&self, base: &EnergyModelSnapshot) -> MutationOutcome<ReferenceEnergyModelDiff> {
        let target = [self.air_loop_id.0.to_string()];
        match self.prepare(&base.model) {
            Ok(Some(change)) => MutationOutcome::new(ReferenceEnergyModelDiff::of(ModelPatch { air_system_designs: Some(change.designs), ..Default::default() })),
            Ok(None) => MutationOutcome::empty().warning("mutation.no-op", "The air system design is unchanged."),
            Err("air-design-missing-loop") => MutationOutcome::error("mutation.target-missing", "The addressed air loop does not exist.", target),
            Err("air-design-duplicate-id" | "air-design-duplicate-loop") => MutationOutcome::fatal("mutation.duplicate-id", "The central-air design or its loop has a duplicate identity.", target),
            Err("air-design-position") => MutationOutcome::error("mutation.target-missing", "The design insertion position is outside the collection.", target),
            Err(_) => MutationOutcome::fatal("mutation.invariant", "The central-air design violates its model references or physical constraints.", target),
        }
    }
}
