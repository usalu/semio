//! 🧪️ Both sides of a compound replacement must authorize its exact inverse.
use super::*;
use super::super::CompoundApertureVertices;
use crate::model::{EntityId, Fenestration, OutsideBoundary, Surface, SurfaceClass};

fn ring(x: f64) -> Vec<[f64; 3]> { vec![[x, 0.0, 0.0], [x, 2.0, 0.0], [x, 2.0, 2.0], [x, 0.0, 2.0]] }
fn fixture() -> (EnergyModelSnapshot, ReplaceSurfaceWithApertures) {
    let mut base = EnergyModelSnapshot::default();
    base.model.surfaces.push(Surface { id: EntityId(1), name: "wall".into(), zone_id: EntityId(1), class: SurfaceClass::ExteriorWall, vertices_m: ring(0.0), construction_id: EntityId(1), outside_boundary_condition: OutsideBoundary::OutdoorAir, sun_exposed: true, wind_exposed: true, multiplier: 1 });
    base.model.fenestrations.push(Fenestration { id: EntityId(2), name: "window".into(), surface_id: EntityId(1), u_value_w_m2k: 1.0, shgc: 0.5, vlt: 0.5, area_m2: 1.0, height_m: 1.0, sill_height_m: 0.0, frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0, overhang_depth_m: 0.0, overhang_offset_m: 0.0, fin_depth_m: 0.0, fin_offset_m: 0.0, glazing_construction_id: None, vertices_m: ring(0.0) });
    let payload = ReplaceSurfaceWithApertures { id: EntityId(1), new_vertices_m: ring(1.0), apertures: [CompoundApertureVertices { id: EntityId(2), new_vertices_m: ring(1.0) }].into_iter().collect() };
    (base, payload)
}

#[test]
fn validates_both_groups_and_refuses_duplicate_or_unrestorable_preimages() {
    let (mut base, mut payload) = fixture();
    assert!(matches!(validate(&payload, &base), Ok(true)));
    payload.new_vertices_m = ring(0.0);
    payload.apertures.get_mut(0).unwrap().new_vertices_m = ring(0.0);
    assert!(matches!(validate(&payload, &base), Ok(false)));
    payload.new_vertices_m = ring(1.0);
    payload.apertures.get_mut(0).unwrap().new_vertices_m = ring(1.0);
    payload.apertures.clear();
    assert!(validate(&payload, &base).is_err());
    payload.apertures.push(CompoundApertureVertices { id: EntityId(2), new_vertices_m: ring(1.0) });
    base.model.fenestrations[0].vertices_m = ring(3.0);
    assert!(validate(&payload, &base).is_err());
    base.model.fenestrations[0].vertices_m = ring(0.0);
    base.model.fenestrations.push(base.model.fenestrations[0].clone());
    assert!(validate(&payload, &base).is_err());
}
