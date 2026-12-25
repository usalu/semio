//! 🔺️ Sparse diff builder for `ChangeShwSystemLossCoefficient` — built straight from the payload and BASE.

use crate::diff::{ModelPatch, ReferenceEnergyModelDiff as EnergyModelDiff, ShwSystemConfigPatch};
use crate::diff_patch::Rows;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
/// 🚫️ Whether the authored value is outside its bounds.
pub fn inadmissible(value: f64) -> bool {
    !(value.is_finite() && value >= 0.0)
}

pub fn diff(payload: &super::ChangeShwSystemLossCoefficient, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let Some(existing) = base.model.shw_systems.iter().find(|item| item.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Service hot water system {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    };
    if inadmissible(payload.new_ua_w_per_k) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Service hot water system {}: tank heat loss coefficient (W/K) must be a non-negative finite value, got {}.", payload.id.0, payload.new_ua_w_per_k), [payload.id.0.to_string()]);
    }
    if existing.ua_w_per_k == payload.new_ua_w_per_k {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Service hot water system {} already carries this value: {}.", payload.id.0, payload.new_ua_w_per_k));
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { shw_systems: Rows::modifying(ShwSystemConfigPatch { ua_w_per_k: Some(payload.new_ua_w_per_k), ..ShwSystemConfigPatch::of(payload.id) }), ..Default::default() }))
}
//#endregion 🔖️Diff
