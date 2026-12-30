use super::*;
use crate::model::*;
use crate::schedule::ScheduleId;

#[test]
fn precompute_builds_surface_chains() {
    let model = crate::model::test_model_single_zone();
    let pre = PrecomputedModel::build(&model, 60, 60);
    assert!(pre.surfaces.get(&EntityId(30)).is_some_and(|surface| surface.chain.nodes() >= 2));
    assert!(pre.zone_geometry.contains_key(&EntityId(1)));
}

#[test]
fn thermostat_overrides_default_setpoints() {
    let mut model = crate::model::test_model_single_zone();
    model.thermostats.push(Thermostat { id: EntityId(50), zone_id: EntityId(1), heating_setpoint_schedule_id: ScheduleId(1), cooling_setpoint_schedule_id: ScheduleId(1), heating_throttle_range_k: 3.0, cooling_throttle_range_k: 4.0 });
    let pre = PrecomputedModel::build(&model, 60, 60);
    let sp = pre.default_setpoints.get(&EntityId(1)).unwrap();
    assert!((sp.heating_throttle_k - 3.0).abs() < 1e-9);
    assert!((sp.cooling_throttle_k - 4.0).abs() < 1e-9);
}

#[test]
fn unshaded_triangular_aperture_advances_without_projection_casters() {
    let mut model = crate::model::test_model_single_zone();
    let polygon = vec![[1.0, 0.0, 1.0], [3.0, 0.0, 1.0], [1.0, 0.0, 2.0]];
    model.fenestrations.push(Fenestration {
        id: EntityId(31), name: "unshaded-triangle".into(), surface_id: EntityId(30),
        u_value_w_m2k: 2.0, shgc: 0.5, vlt: 0.5, area_m2: 1.0, height_m: 1.0, sill_height_m: 1.0,
        frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.0, overhang_offset_m: 0.0,
        fin_depth_m: 0.0, fin_offset_m: 0.0, glazing_construction_id: None, vertices_m: polygon.clone(),
    });
    let mut builder = PrecomputeBuilder::new(60, 60);
    for _ in 0..10_000 {
        if builder.stage() == PrecomputeStage::Projections { break; }
        builder.step(&model);
    }
    assert_eq!(builder.stage(), PrecomputeStage::Projections);
    for expected in [1, 2] {
        builder.step(&model);
        let signature = builder.retained_wire_signature();
        assert_eq!((signature[1], signature[4]), (0, expected));
    }
    builder.step(&model);
    let signature = builder.retained_wire_signature();
    assert_eq!((signature[1], signature[4]), (1, 0));
    for _ in 0..10_000 {
        if builder.is_complete() { break; }
        builder.step(&model);
    }
    assert!(builder.is_complete());
    assert!(!builder.backing_rejected());
    let pre = builder.finish();
    assert_eq!(pre.windows.get(&EntityId(31)).unwrap().polygon, polygon);
    assert!(pre.casters.is_empty());
}
