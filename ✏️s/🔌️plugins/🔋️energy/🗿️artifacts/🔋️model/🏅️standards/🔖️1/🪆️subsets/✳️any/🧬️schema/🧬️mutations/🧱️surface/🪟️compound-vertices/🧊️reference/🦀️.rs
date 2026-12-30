//! 🧊️ Reference semantics for the atomic host and aperture replacement.

use super::ReplaceSurfaceWithApertures;
use crate::diff::ReferenceEnergyModelDiff as EnergyModelDiff;
use crate::snapshot::reference::EnergyModelSnapshot;

type Outcome = protocol::MutationOutcome<EnergyModelDiff>;

fn valid_host(surface: &crate::model::Surface) -> bool {
    let points = &surface.vertices_m;
    let normal = crate::geometry::polygon_normal(points);
    points.len() >= 3 && points.iter().flatten().all(|coordinate| coordinate.is_finite())
        && normal.iter().all(|coordinate| coordinate.is_finite())
        && normal.iter().map(|coordinate| coordinate.abs()).sum::<f64>() >= 1e-12
        && crate::geometry::polygon_lies_on_plane(points, points, crate::model::FENESTRATION_PLANE_TOLERANCE_M)
        && surface.encloses_area()
}

pub(super) fn validate(payload: &ReplaceSurfaceWithApertures, base: &EnergyModelSnapshot) -> Result<bool, Outcome> {
    let Some(surface) = base.model.surfaces.iter().find(|row| row.id == payload.id) else {
        return Err(Outcome::error("mutation.target-missing", format!("Surface {} does not exist.", payload.id.0), [payload.id.0.to_string()]));
    };
    if base.model.surfaces.iter().filter(|row| row.id == payload.id).count() != 1 {
        return Err(Outcome::error("mutation.target-mismatch", format!("Surface {} does not have a unique identity.", payload.id.0), [payload.id.0.to_string()]));
    }
    let points = &payload.new_vertices_m;
    let host = crate::model::Surface { vertices_m: points.clone(), ..surface.clone() };
    if !valid_host(surface) {
        return Err(Outcome::fatal("mutation.invariant", "The original surface must be valid before replacing its geometry.", [payload.id.0.to_string()]));
    }
    if !valid_host(&host) {
        return Err(Outcome::fatal("mutation.invariant", "The surface polygon must be finite, planar and enclose an area.", [payload.id.0.to_string()]));
    }
    for (index, replacement) in payload.apertures.iter().enumerate() {
        if payload.apertures.iter().take(index).any(|previous| previous.id == replacement.id) {
            return Err(Outcome::error("mutation.target-mismatch", format!("Fenestration {} is listed more than once.", replacement.id.0), [replacement.id.0.to_string()]));
        }
        let Some(row) = base.model.fenestrations.iter().find(|row| row.id == replacement.id) else {
            return Err(Outcome::error("mutation.target-missing", format!("Fenestration {} does not exist.", replacement.id.0), [replacement.id.0.to_string()]));
        };
        if row.surface_id != payload.id {
            return Err(Outcome::error("mutation.target-mismatch", format!("Fenestration {} is hosted by another surface.", replacement.id.0), [replacement.id.0.to_string()]));
        }
    }
    let mut changed = surface.vertices_m != *points;
    for row in base.model.fenestrations.iter().filter(|row| row.surface_id == payload.id) {
        if base.model.fenestrations.iter().filter(|other| other.id == row.id).count() != 1 {
            return Err(Outcome::error("mutation.target-mismatch", format!("Fenestration {} does not have a unique identity.", row.id.0), [row.id.0.to_string()]));
        }
        let prior = &row.vertices_m;
        if (!prior.is_empty() && prior.len() < 3) || !prior.iter().flatten().all(|coordinate| coordinate.is_finite()) || !crate::geometry::polygon_lies_on_plane(prior, &surface.vertices_m, crate::model::FENESTRATION_PLANE_TOLERANCE_M) {
            return Err(Outcome::fatal("mutation.invariant", format!("Fenestration {} must be valid on its original host before replacement.", row.id.0), [row.id.0.to_string()]));
        }
        let replacement = payload.apertures.iter().find(|replacement| replacement.id == row.id);
        let ring = replacement.map_or(&row.vertices_m, |replacement| &replacement.new_vertices_m);
        if !ring.is_empty() && ring.len() < 3 {
            return Err(Outcome::fatal("mutation.invariant", format!("Fenestration {} needs an empty ring or at least three vertices.", row.id.0), [row.id.0.to_string()]));
        }
        if !ring.iter().flatten().all(|coordinate| coordinate.is_finite()) || !crate::geometry::polygon_lies_on_plane(ring, points, crate::model::FENESTRATION_PLANE_TOLERANCE_M) {
            return Err(Outcome::error("mutation.target-mismatch", format!("Fenestration {} must have an empty ring or a finite polygon in the candidate host plane.", row.id.0), [row.id.0.to_string()]));
        }
        changed |= replacement.is_some() && row.vertices_m != *ring;
    }
    Ok(changed)
}

impl<Op> protocol::ColdMutationKind<EnergyModelSnapshot, Op> for ReplaceSurfaceWithApertures
where Op: protocol::ColdMutation<EnergyModelSnapshot, ReferenceDiff = EnergyModelDiff> + From<Self> {
    fn diff(&self, base: &EnergyModelSnapshot) -> Outcome { super::diff::diff(self, base) }
    fn inverse(&self, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { super::inverse::inverse(self, base) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
