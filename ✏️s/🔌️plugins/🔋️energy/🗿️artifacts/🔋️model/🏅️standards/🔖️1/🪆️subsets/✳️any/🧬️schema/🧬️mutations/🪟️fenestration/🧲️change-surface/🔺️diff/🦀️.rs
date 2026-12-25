//! 🔺️ Sparse diff builder for `ChangeFenestrationSurface` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, FenestrationPatch, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::ChangeFenestrationSurface, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let Some(existing) = base.model.fenestrations.iter().find(|item| item.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Fenestration {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    };
    let Some(host) = base.model.surfaces.iter().find(|item| item.id == payload.new_surface_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Surface {} does not exist.", payload.new_surface_id.0), [payload.id.0.to_string()]);
    };
    if existing.surface_id == payload.new_surface_id {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Fenestration {} already has this host surface.", payload.id.0));
    }
    if !existing.polygon_fits(host) {
        return protocol::MutationOutcome::error("mutation.target-mismatch", format!("Fenestration {}: the polygon must lie in host surface {}'s own plane.", payload.id.0, host.id.0), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { fenestrations: Rows::modifying(FenestrationPatch { surface_id: Some(payload.new_surface_id), ..FenestrationPatch::of(payload.id) }), ..Default::default() }))
}
//#endregion 🔖️Diff
