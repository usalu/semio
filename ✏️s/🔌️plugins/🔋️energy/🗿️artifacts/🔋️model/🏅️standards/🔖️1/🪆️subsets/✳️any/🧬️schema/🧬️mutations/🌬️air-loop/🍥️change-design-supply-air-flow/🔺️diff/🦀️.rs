//! 🔺️ Sparse diff builder for `ChangeAirLoopDesignSupplyAirFlow` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelAirLoopPatch, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::ChangeAirLoopDesignSupplyAirFlow, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let Some(existing) = base.model.air_loops.iter().find(|item| item.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Air loop {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    };
    if !payload.new_design_supply_air_flow_m3_s.is_finite() || payload.new_design_supply_air_flow_m3_s <= 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("A design supply air flow must be a positive finite number, got {}.", payload.new_design_supply_air_flow_m3_s), [payload.id.0.to_string()]);
    }
    if existing.design_supply_air_flow_m3_s == payload.new_design_supply_air_flow_m3_s {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Air loop {} already has that design supply air flow.", payload.id.0));
    }
    if base.model.air_system_designs.iter().any(|row| row.air_loop_id == payload.id) {
        return protocol::MutationOutcome::error("mutation.target-referenced", "Remove the central-air design before changing this setting.", [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { air_loops: Rows::modifying(ModelAirLoopPatch { design_supply_air_flow_m3_s: Some(payload.new_design_supply_air_flow_m3_s), ..ModelAirLoopPatch::of(payload.id) }), ..Default::default() }))
}
//#endregion 🔖️Diff
