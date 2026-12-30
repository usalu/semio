//! 🔺️ Builds one reference diff only after the entire original and candidate group is valid.
use super::{reference::validate, ReplaceSurfaceWithApertures};
use crate::{diff::{FenestrationPatch, ModelPatch, ReferenceEnergyModelDiff, SurfacePatch}, diff_patch::{FieldPatch, Rows}, snapshot::reference::EnergyModelSnapshot};

/// 🪟️ Replaces the host and all authored aperture rings in one private reference delta.
pub fn diff(payload: &ReplaceSurfaceWithApertures, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<ReferenceEnergyModelDiff> {
    match validate(payload, base) {
        Err(outcome) => return outcome,
        Ok(false) => return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Surface {} and its apertures already have these polygons.", payload.id.0)),
        Ok(true) => {}
    }
    let mut fenestrations = Rows::default();
    for replacement in &payload.apertures {
        let row = base.model.fenestrations.iter().find(|row| row.id == replacement.id).expect("validated aperture");
        if row.vertices_m != replacement.new_vertices_m {
            fenestrations.absorb(Rows::modifying(FenestrationPatch { vertices_m: Some(replacement.new_vertices_m.clone()), ..FenestrationPatch::of(replacement.id) }));
        }
    }
    let surface = base.model.surfaces.iter().find(|row| row.id == payload.id).expect("validated surface");
    let surfaces = if surface.vertices_m == payload.new_vertices_m { Rows::default() } else { Rows::modifying(SurfacePatch { vertices_m: Some(payload.new_vertices_m.clone()), ..SurfacePatch::of(payload.id) }) };
    protocol::MutationOutcome::new(ReferenceEnergyModelDiff::of(ModelPatch { surfaces, fenestrations, ..Default::default() }))
}
