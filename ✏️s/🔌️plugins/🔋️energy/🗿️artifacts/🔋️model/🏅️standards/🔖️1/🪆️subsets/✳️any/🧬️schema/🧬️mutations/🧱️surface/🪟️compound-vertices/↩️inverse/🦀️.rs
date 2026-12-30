//! ↩️ Captures the exact original host and aperture rings in original row order.
use super::{reference::validate, CompoundApertureVertices, ReplaceSurfaceWithApertures};
use crate::snapshot::reference::EnergyModelSnapshot;

/// 🪟️ Produces one semantic inverse only for an admitted, changed compound replacement.
pub fn inverse<Op: From<ReplaceSurfaceWithApertures>>(payload: &ReplaceSurfaceWithApertures, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if !matches!(validate(payload, base), Ok(true)) { return Ok(Vec::new()); }
    let surface = base.model.surfaces.iter().find(|row| row.id == payload.id).expect("validated surface");
    let apertures = base.model.fenestrations.iter().filter(|row| payload.apertures.iter().any(|replacement| replacement.id == row.id)).map(|row| CompoundApertureVertices { id: row.id, new_vertices_m: row.vertices_m.clone() }).collect();
    Ok(vec![Op::from(ReplaceSurfaceWithApertures { id: payload.id, new_vertices_m: surface.vertices_m.clone(), apertures })])
}
