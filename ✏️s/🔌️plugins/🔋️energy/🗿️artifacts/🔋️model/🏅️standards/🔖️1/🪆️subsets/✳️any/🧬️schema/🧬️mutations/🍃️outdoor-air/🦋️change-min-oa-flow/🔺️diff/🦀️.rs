//! 🔺️ Sparse diff builder for `ChangeOutdoorAirSystemMinOaFlow` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch, OutdoorAirSystemPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::ChangeOutdoorAirSystemMinOaFlow, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let Some(existing) = base.model.outdoor_air_systems.iter().find(|item| item.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Outdoor air system {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    };
    if !payload.new_min_oa_flow_m3_s.is_finite() || payload.new_min_oa_flow_m3_s < 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("A minimum outdoor air flow must be a non-negative finite number, got {}.", payload.new_min_oa_flow_m3_s), [payload.id.0.to_string()]);
    }
    if existing.min_oa_flow_m3_s == payload.new_min_oa_flow_m3_s {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Outdoor air system {} already has that minimum outdoor air flow.", payload.id.0));
    }
    if base.model.air_system_designs.iter().any(|row| row.air_loop_id == existing.air_loop_id) && !base.model.air_loops.iter().any(|row| row.id == existing.air_loop_id && row.design_supply_air_flow_m3_s.is_finite() && payload.new_min_oa_flow_m3_s <= row.design_supply_air_flow_m3_s) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "Minimum outdoor-air flow cannot exceed the loop design supply flow.", [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { outdoor_air_systems: Rows::modifying(OutdoorAirSystemPatch { min_oa_flow_m3_s: Some(payload.new_min_oa_flow_m3_s), ..OutdoorAirSystemPatch::of(payload.id) }), ..Default::default() }))
}
//#endregion 🔖️Diff
