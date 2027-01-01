use super::*;
use crate::model::*;
use crate::schedule::ScheduleId;

#[test]
fn direct_build_refuses_rejected_backing_even_after_completion() {
    let model = crate::model::test_model_single_zone();
    let cases: serde_json::Value = serde_json::from_str(include_str!("../backing-refusal.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut saved = serde_json::to_value(PrecomputeBuilder::new(60, 60)).unwrap();
        saved["stage"] = case["stage"].clone();
        match case["faultSource"].as_str().unwrap() {
            "builder" => saved["backing_rejected"] = true.into(),
            "zoneTable" => saved["output"]["zone_geometry"]["faulted"] = true.into(),
            _ => unreachable!(),
        }
        let builder: PrecomputeBuilder = serde_json::from_value(saved).unwrap();
        let refusal = PrecomputedModel::build_with_builder(&model, builder).unwrap_err();
        assert_eq!(refusal.rule.id(), case["expected"].as_str().unwrap());
        assert_eq!(refusal.entity, 0);
    }
}

#[test]
fn wall_basis_uses_gross_qualifying_surfaces_in_direct_and_funded_precompute() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../wall-basis.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut model = crate::model::test_model_single_zone();
        model.surfaces[0].class = match case["class"].as_str().unwrap() {
            "ExteriorWall" => SurfaceClass::ExteriorWall, "InteriorWall" => SurfaceClass::InteriorWall,
            "Roof" => SurfaceClass::Roof, "Floor" => SurfaceClass::Floor, _ => unreachable!(),
        };
        model.surfaces[0].outside_boundary_condition = match case["boundary"].as_str().unwrap() {
            "OutdoorAir" => OutsideBoundary::OutdoorAir, "Ground" => OutsideBoundary::Ground, _ => unreachable!(),
        };
        if case["opening"].as_bool().unwrap() {
            model.fenestrations.push(Fenestration {
                id: EntityId(31), name: "window".into(), surface_id: EntityId(30),
                u_value_w_m2k: 2.0, shgc: 0.5, vlt: 0.5, area_m2: 1.0, height_m: 1.0, sill_height_m: 1.0,
                frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0, overhang_depth_m: 0.0,
                overhang_offset_m: 0.0, fin_depth_m: 0.0, fin_offset_m: 0.0, glazing_construction_id: None,
                vertices_m: vec![[1.,0.,1.],[2.,0.,1.],[2.,0.,2.],[1.,0.,2.]],
            });
        }
        let direct = PrecomputedModel::build(&model, 60, 60).unwrap();
        let mut surfaces = FixedTable::default();
        surfaces.admit(1).unwrap();
        surfaces.insert(EntityId(30), 30.0).unwrap();
        let mut windows = FixedTable::default();
        windows.admit(model.fenestrations.len()).unwrap();
        if !model.fenestrations.is_empty() { windows.insert(EntityId(31), 1.0).unwrap(); }
        let mut builder = PrecomputeBuilder::new(60, 60);
        let grant = semio_framework_value::RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };
        for _ in 0..10_000 {
            if builder.is_complete() { break; }
            builder.step_with_geometry_funded(&model, &surfaces, &windows, grant).unwrap();
        }
        assert!(builder.is_complete());
        assert!(!builder.backing_rejected());
        let paid = builder.finish();
        for pre in [&direct, &paid] {
            if case["opening"].as_bool().unwrap() {
                assert!((pre.surfaces.get(&EntityId(30)).unwrap().area_m2 - 29.0).abs() < 1e-9);
            }
            let zone = pre.zone_geometry.get(&EntityId(1)).unwrap();
            assert!((zone.exterior_wall_area_m2 - case["wall"].as_f64().unwrap()).abs() < 1e-9, "{}", case["name"]);
            assert!((zone.exterior_area_m2 - case["exterior"].as_f64().unwrap()).abs() < 1e-9, "{}", case["name"]);
        }
    }
}

#[test]
fn precompute_builds_surface_chains() {
    let model = crate::model::test_model_single_zone();
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    assert!(pre.surfaces.get(&EntityId(30)).is_some_and(|surface| surface.chain.nodes() >= 2));
    assert!(pre.zone_geometry.contains_key(&EntityId(1)));
}

/// 🧪️ Cached concave rings survive precompute serialization and retain the independent fixture's shadow.
#[test]
fn concave_solar_cache_survives_roundtrip() {
    let mut model = crate::model::test_model_single_zone();
    let surface = model.surfaces.iter_mut().find(|surface| surface.id == EntityId(30)).unwrap();
    surface.vertices_m = vec![[0.,0.,0.],[3.,0.,0.],[3.,1.,0.],[1.,1.,0.],[1.,3.,0.],[0.,3.,0.]];
    model.shading_surfaces.push(ShadingSurface {
        id: EntityId(80), name: "rectangle".into(),
        vertices_m: vec![[0.5,0.5,1.],[2.5,0.5,1.],[2.5,2.5,1.],[0.5,2.5,1.]],
        transmittance_schedule_id: None,
    });
    let pre = PrecomputedModel::build(&model, 60, 60).unwrap();
    let encoded = serde_json::to_string(&pre).unwrap();
    let restored: PrecomputedModel = serde_json::from_str(&encoded).unwrap();
    let surface = restored.surfaces.get(&EntityId(30)).unwrap();
    assert!(!surface.solar_triangles.is_empty());
    assert!(restored.caster_triangles[0].is_empty());
    let receiver = PreparedRing { vertices: &surface.polygon, triangles: &surface.solar_triangles };
    let caster = PreparedRing { vertices: &restored.casters[0], triangles: &restored.caster_triangles[0] };
    let shadow = solar::try_prepared_shadowed_area_m2(receiver, surface.normal, std::iter::once(caster), [0.,0.,1.]).unwrap().unwrap();
    assert!((shadow - 1.75).abs() < 1e-9);
}

/// 🧪️ Diffuse preparation reports clipping capacity as a model refusal.
#[test]
fn sky_shading_capacity_refuses_model() {
    let mut model = crate::model::test_model_single_zone();
    let surface = model.surfaces.iter_mut().find(|surface| surface.id == EntityId(30)).unwrap();
    surface.vertices_m = (0..49).map(|i| {
        let a = 2. * std::f64::consts::PI * i as f64 / 49.;
        [a.cos(), a.sin(), 0.]
    }).collect();
    surface.sun_exposed = true;
    surface.outside_boundary_condition = OutsideBoundary::OutdoorAir;
    model.shading_surfaces.push(ShadingSurface {
        id: EntityId(80), name: "shade".into(),
        vertices_m: vec![[-2.,-2.,1.],[2.,-2.,1.],[2.,2.,1.],[-2.,2.,1.]],
        transmittance_schedule_id: None,
    });
    let result = PrecomputedModel::build(&model, 60, 60);
    assert!(matches!(result, Err(model::ModelRefusal { rule: model::ModelRule::SolarGeometry, entity: 30 })));
}

#[test]
fn thermostat_overrides_default_setpoints() {
    let mut model = crate::model::test_model_single_zone();
    model.thermostats.push(Thermostat { id: EntityId(50), zone_id: EntityId(1), heating_setpoint_schedule_id: ScheduleId(1), cooling_setpoint_schedule_id: ScheduleId(1), heating_throttle_range_k: 3.0, cooling_throttle_range_k: 4.0 });
    let pre = PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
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
        builder.step(&model).expect("valid precompute input");
    }
    assert_eq!(builder.stage(), PrecomputeStage::Projections);
    for expected in [1, 2] {
        builder.step(&model).expect("valid precompute input");
        let signature = builder.retained_wire_signature();
        assert_eq!((signature[1], signature[4]), (0, expected));
    }
    builder.step(&model).expect("valid precompute input");
    let signature = builder.retained_wire_signature();
    assert_eq!((signature[1], signature[4]), (1, 0));
    for _ in 0..10_000 {
        if builder.is_complete() { break; }
        builder.step(&model).expect("valid precompute input");
    }
    assert!(builder.is_complete());
    assert!(!builder.backing_rejected());
    let pre = builder.finish();
    assert_eq!(pre.windows.get(&EntityId(31)).unwrap().polygon, polygon);
    assert!(pre.casters.is_empty());
}

#[test]
fn negative_projection_depth_is_a_typed_direct_precompute_refusal() {
    for (overhang, fin) in [(-0.5, 0.0), (0.0, -0.5)] {
        let mut model = crate::model::test_model_single_zone();
        model.fenestrations.push(Fenestration {
            id: EntityId(31), name: "shaded-triangle".into(), surface_id: EntityId(30),
            u_value_w_m2k: 2.0, shgc: 0.5, vlt: 0.5, area_m2: 1.0, height_m: 1.0, sill_height_m: 1.0,
            frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0, overhang_depth_m: overhang,
            overhang_offset_m: 0.0, fin_depth_m: fin, fin_offset_m: 0.0, glazing_construction_id: None,
            vertices_m: vec![[1.0, 0.0, 1.0], [3.0, 0.0, 1.0], [1.0, 0.0, 2.0]],
        });
        let expected = model::ModelRefusal { rule: model::ModelRule::UnsupportedFenestrationProjection, entity: 31 };
        let mut builder = PrecomputeBuilder::new(60, 60);
        for _ in 0..10_000 {
            if builder.stage() == PrecomputeStage::Projections { break; }
            builder.step(&model).unwrap();
        }
        assert_eq!(builder.stage(), PrecomputeStage::Projections);
        let before = builder.retained_wire_signature();
        assert_eq!(builder.step(&model), Err(expected));
        assert_eq!(builder.step_with_geometry(&model, &FixedTable::default(), &FixedTable::default()), Err(expected));
        assert_eq!(builder.retained_wire_signature(), before);
        assert!(!builder.backing_rejected());
        assert!(matches!(PrecomputedModel::build(&model, 60, 60), Err(error) if error == expected));
    }
}

#[test]
fn the_projection_stage_scans_one_window_vertex_per_step_then_emits_three_casters() {
    let mut model = crate::model::test_model_single_zone();
    model.surfaces[0].vertices_m = vec![[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 0.0, 3.0], [0.0, 0.0, 3.0]];
    model.fenestrations.push(Fenestration {
        id: EntityId(31), name: "shaded-triangle".into(), surface_id: EntityId(30),
        u_value_w_m2k: 2.0, shgc: 0.5, vlt: 0.5, area_m2: 1.0, height_m: 1.0, sill_height_m: 1.0,
        frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.5, overhang_offset_m: 0.25,
        fin_depth_m: 0.5, fin_offset_m: 0.25, glazing_construction_id: None,
        vertices_m: vec![[3.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 0.0, 2.0]],
    });
    let mut builder = PrecomputeBuilder::new(60, 60);
    while builder.stage() != PrecomputeStage::Projections {
        assert!(!builder.is_complete());
        builder.step(&model).unwrap();
    }
    for vertex in 1..=3 {
        builder.step(&model).unwrap();
        let signature = builder.retained_wire_signature();
        assert_eq!((signature[4], signature[5], signature[8]), (0, 0, vertex));
    }
    for emitted in 1..=3 {
        builder.step(&model).unwrap();
        assert_eq!(builder.retained_wire_signature()[5], emitted);
    }
    while !builder.is_complete() {
        builder.step(&model).unwrap();
    }
    assert!(!builder.backing_rejected());
    let pre = builder.finish();
    assert_eq!(pre.casters[0], [[1.0, 0.0, 2.25], [1.0, -0.5, 2.25], [3.0, -0.5, 2.25], [3.0, 0.0, 2.25]]);
    assert!(pre.casters[1].iter().all(|point| point[0] == 0.75));
    assert!(pre.casters[2].iter().all(|point| point[0] == 3.25));
    let window = pre.windows.get(&EntityId(31)).unwrap();
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let shadow = crate::solar::try_shadowed_area_m2(&window.polygon, window.normal, pre.casters.iter().map(Vec::as_slice), [0.0, -diagonal, diagonal]).unwrap().unwrap();
    assert!((shadow - 0.0625).abs() < 1e-10);
}

/// 🚪️ Every door is refused before a precompute owner is changed.
#[test]
fn door_thermal_admission_is_shared_by_direct_and_incremental_precompute() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../door-thermal.fixture.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut model = crate::model::test_model_single_zone();
        for id in case["doors"].as_array().unwrap() {
            model.doors.push(Door { id: EntityId(id.as_u64().unwrap() as u32), name: "door".into(), surface_id: EntityId(30), construction_id: model.surfaces[0].construction_id, area_m2: 1.0, height_m: 2.0, sill_height_m: 0.0, vertices_m: Vec::new() });
        }
        if case["refusal"].is_null() {
            assert!(PrecomputedModel::build(&model, 60, 60).is_ok());
            continue;
        }
        let expected = model::ModelRefusal { rule: model::ModelRule::DoorThermalUnsupported, entity: case["refusal"]["entity"].as_u64().unwrap() as u32 };
        assert_eq!(expected.rule.id(), case["refusal"]["rule"].as_str().unwrap());
        let mut builder = PrecomputeBuilder::new(60, 60);
        let before = builder.retained_wire_signature();
        assert_eq!(builder.step(&model), Err(expected));
        assert_eq!(builder.step_with_geometry(&model, &FixedTable::default(), &FixedTable::default()), Err(expected));
        assert_eq!(builder.retained_wire_signature(), before);
        assert!(matches!(PrecomputedModel::build(&model, 60, 60), Err(error) if error == expected));
    }
}


#[test]
fn opaque_construction_preserves_layer_thermal_properties() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/opaque-chain.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut model = crate::model::test_model_single_zone();
        let template = model.materials[0].clone();
        model.materials.clear();
        let mut layers = Vec::new();
        for (index, row) in case["layers"].as_array().unwrap().iter().enumerate() {
            let mut material = template.clone();
            material.id = EntityId(1000 + index as u32);
            material.thickness_m = row["thickness"].as_f64().unwrap();
            material.conductivity_w_m_k = row["conductivity"].as_f64().unwrap();
            material.density_kg_m3 = row["density"].as_f64().unwrap();
            material.specific_heat_j_kg_k = row["heat"].as_f64().unwrap();
            material.solar_absorptance = 0.2 + index as f64 * 0.1;
            layers.push(material.id);
            model.materials.push(material);
        }
        let mut construction = model.constructions[0].clone();
        construction.id = EntityId(900);
        construction.layer_material_ids = layers;
        model.constructions = vec![construction];
        let mut materials = FixedTable::default();
        materials.admit(model.materials.len()).unwrap();
        for (index, material) in model.materials.iter().enumerate() {
            materials.insert(material.id, index).unwrap();
        }
        let mut constructions = FixedTable::default();
        constructions.admit(1).unwrap();
        constructions.insert(EntityId(900), 0).unwrap();
        let built = precompute_builder::opaque_construction(&model, &materials, &constructions, EntityId(900), 3600.0).unwrap();
        let mut cursor = precompute_builder::OpaqueConstructionCursor::new(EntityId(900), 3600.0);
        let full = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let denied = semio_framework_value::RetainedCloneGrant { maximum_items: 0, ..full };
        for _ in 0..64 {
            let saved = serde_json::to_string(&cursor).unwrap();
            assert!(cursor.step_funded(&model, &materials, &constructions, denied).unwrap().is_none());
            assert_eq!(serde_json::to_string(&cursor).unwrap(), saved);
            let progress = cursor.step_funded(&model, &materials, &constructions, full).unwrap().unwrap();
            assert_eq!((progress.copied_items, progress.copied_bytes, progress.retained_capacity_bytes, progress.released_bytes), (1, 0, 0, 0));
            cursor = serde_json::from_str(&serde_json::to_string(&cursor).unwrap()).unwrap();
            if cursor.is_complete() { break; }
        }
        assert!(cursor.is_complete());
        assert_eq!(cursor.completed_layers(), model.materials.len());
        let staged = cursor.finish().unwrap();
        assert_eq!(staged.nodes, built.chain.nodes());
        assert_eq!(staged.outside_solar_absorptance, built.outside_solar_absorptance);
        assert_eq!(staged.inside_solar_absorptance, built.inside_solar_absorptance);
        let conductance = case["conductance"].as_f64().unwrap();
        let capacity = case["capacity"].as_f64().unwrap();
        assert!((built.chain.conductance_w_m2k() - conductance).abs() < 1e-10, "{}", case["name"]);
        assert!((built.chain.capacitance_j_m2k.iter().sum::<f64>() - capacity).abs() < 1e-8, "{}", case["name"]);
        assert_eq!(built.outside_solar_absorptance, model.materials.first().unwrap().solar_absorptance);
        assert_eq!(built.inside_solar_absorptance, model.materials.last().unwrap().solar_absorptance);
        model.surfaces[0].construction_id = EntityId(900);
        let precomputed = PrecomputedModel::build(&model, 60, 60).unwrap();
        let host = precomputed.surfaces.get(&model.surfaces[0].id).unwrap();
        assert_eq!(host.chain.conductance_w_m2k, built.chain.conductance_w_m2k);
        assert_eq!(host.chain.capacitance_j_m2k, built.chain.capacitance_j_m2k);
        assert_eq!(host.outside_solar_absorptance, built.outside_solar_absorptance);
        assert_eq!(host.inside_solar_absorptance, built.inside_solar_absorptance);
    }
}




#[test]
fn empty_opaque_construction_retains_the_existing_fallback() {
    let model = crate::model::test_model_single_zone();
    let mut materials = FixedTable::default();
    materials.admit(0).unwrap();
    let mut constructions = FixedTable::default();
    constructions.admit(0).unwrap();
    let built = precompute_builder::opaque_construction(&model, &materials, &constructions, EntityId(999), 3600.0).unwrap();
    assert_eq!(built.chain.nodes(), 2);
    assert_eq!(built.chain.conductance_w_m2k, vec![1_000_000.0]);
    assert_eq!(built.chain.capacitance_j_m2k, vec![0.0, 0.0]);
    assert_eq!((built.outside_solar_absorptance, built.inside_solar_absorptance), (0.7, 0.7));
}


#[test]
fn surface_precompute_quotes_one_assembly_layer_per_turn() {
    let mut model = crate::model::test_model_single_zone();
    let first = model.constructions[0].layer_material_ids[0];
    model.constructions[0].layer_material_ids.push(first);
    let mut builder = PrecomputeBuilder::new(60, 60);
    while builder.stage() != PrecomputeStage::Surfaces {
        builder.step(&model).unwrap();
    }
    builder.step(&model).unwrap();
    assert_eq!((builder.retained_wire_signature()[14], builder.retained_wire_signature()[15]), (1, 0));
    for completed in 1..=2 {
        builder.step(&model).unwrap();
        assert_eq!((builder.retained_wire_signature()[14], builder.retained_wire_signature()[15]), (1, completed));
        builder = serde_json::from_str(&serde_json::to_string(&builder).unwrap()).unwrap();
    }
    builder.step(&model).unwrap();
    assert_eq!((builder.retained_wire_signature()[14], builder.retained_wire_signature()[16]), (1, 1));
    builder.step(&model).unwrap();
    assert_eq!(builder.retained_wire_signature()[14], 0);
    while !builder.is_complete() { builder.step(&model).unwrap(); }
    let precomputed = builder.finish();
    assert!(precomputed.surfaces.get(&EntityId(30)).unwrap().chain.nodes() >= 3);
}


#[test]
fn funded_surface_quote_keeps_the_owner_when_denied() {
    let model = crate::model::test_model_single_zone();
    let mut builder = PrecomputeBuilder::new(60, 60);
    while builder.stage() != PrecomputeStage::Surfaces { builder.step(&model).unwrap(); }
    let mut surfaces = FixedTable::default();
    surfaces.admit(1).unwrap();
    surfaces.insert(EntityId(30), 30.0).unwrap();
    let mut windows = FixedTable::default();
    windows.admit(0).unwrap();
    let granted = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    for _ in 0..3 {
        let saved = serde_json::to_string(&builder).unwrap();
        let signature = builder.retained_wire_signature();
        let denied = semio_framework_value::RetainedCloneGrant { maximum_items: 0, ..granted };
        assert!(builder.step_with_geometry_funded(&model, &surfaces, &windows, denied).unwrap().is_none());
        assert_eq!(builder.retained_wire_signature(), signature);
        assert_eq!(serde_json::to_string(&builder).unwrap(), saved);
        let receipt = builder.step_with_geometry_funded(&model, &surfaces, &windows, granted).unwrap().unwrap();
        assert_eq!((receipt.copied_items, receipt.copied_bytes, receipt.retained_capacity_bytes, receipt.released_bytes), (1, 0, 0, 0));
        builder = serde_json::from_str(&serde_json::to_string(&builder).unwrap()).unwrap();
    }
    assert_eq!((builder.retained_wire_signature()[14], builder.retained_wire_signature()[16]), (1, 1));
    let saved = serde_json::to_string(&builder).unwrap();
    let denied = semio_framework_value::RetainedCloneGrant { maximum_items: 0, ..granted };
    assert!(builder.step_with_geometry_funded(&model, &surfaces, &windows, denied).unwrap().is_none());
    assert_eq!(serde_json::to_string(&builder).unwrap(), saved);
    let without_capacity = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: 4096, ..granted };
    assert!(builder.step_with_geometry_funded(&model, &surfaces, &windows, without_capacity).unwrap().is_none());
    assert_eq!(serde_json::to_string(&builder).unwrap(), saved);
    let funded = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, ..granted };
    let receipt = builder.step_with_geometry_funded(&model, &surfaces, &windows, funded).unwrap().unwrap();
    assert_eq!(receipt.copied_items, 1);
    assert_eq!(receipt.copied_bytes, model.surfaces[0].vertices_m.len() * std::mem::size_of::<[f64; 3]>());
    assert!(receipt.retained_capacity_bytes >= receipt.copied_bytes);
    assert!(receipt.fits(funded));
    assert_eq!(builder.retained_wire_signature()[14], 0);
}

/// 🚪️ The EnergyPlus exterior fixture retains separate host and door areas and assemblies.
#[test]
fn opaque_door_partition_matches_energyplus_distinct_assemblies() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/door-exterior-thermal.json")).unwrap();
    let value = |key: &str| fixture[key].as_f64().unwrap();
    let mut model = crate::model::test_model_single_zone();
    let width = value("wallWidthM");
    let height = value("wallHeightM");
    model.surfaces[0].vertices_m = vec![[0.,0.,0.],[width,0.,0.],[width,0.,height],[0.,0.,height]];
    model.surfaces[0].sun_exposed = false;
    model.materials[0].thickness_m = value("wallResistanceM2KW");
    model.materials[0].conductivity_w_m_k = 1.;
    model.materials[0].density_kg_m3 = 0.;
    let mut material = model.materials[0].clone();
    material.id = EntityId(11);
    material.thickness_m = value("doorResistanceM2KW");
    model.materials.push(material);
    model.constructions.push(Construction { id: EntityId(21), name: "Door".into(), layer_material_ids: vec![EntityId(11)] });
    let mut pre = PrecomputedModel::build(&model, 60, 60).unwrap();
    let ring = fixture["doorRingM"].as_array().unwrap().iter().map(|point| {
        let p = point.as_array().unwrap();
        [p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap()]
    }).collect();
    model.doors.push(Door { id: EntityId(29), name: "Door".into(), surface_id: EntityId(30),
        construction_id: EntityId(21), area_m2: 2., height_m: 2., sill_height_m: 0., vertices_m: ring });
    pre.stage_single_opaque_door(&model).unwrap();
    let host = pre.surfaces.get(&EntityId(30)).unwrap();
    let door = pre.opaque_doors.get(&EntityId(29)).unwrap();
    assert!((host.gross_area_m2 - width * height).abs() < 1e-8);
    assert!((host.area_m2 - value("referenceHostAreaM2")).abs() < 1e-8);
    assert!((door.area_m2 - value("referenceDoorAreaM2")).abs() < 1e-8);
    assert!((host.chain.conductance_w_m2k() - 1. / value("wallResistanceM2KW")).abs() < 1e-9);
    assert!((door.chain.conductance_w_m2k() - 1. / value("doorResistanceM2KW")).abs() < 1e-9);
    assert_ne!(door.chain.conductance_w_m2k(), host.chain.conductance_w_m2k());
    let order: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/opaque-state-order.json")).unwrap();
    let expected = order["order"].as_array().unwrap();
    assert_eq!(pre.opaque_state_entry(0, 0).unwrap(), Some((EntityId(expected[0]["id"].as_u64().unwrap() as u32), door.chain.nodes(), OpaqueStateKind::Door)));
    assert_eq!(pre.opaque_state_entry(0, 1).unwrap(), Some((EntityId(expected[1]["id"].as_u64().unwrap() as u32), host.chain.nodes(), OpaqueStateKind::Surface)));
    assert_eq!(pre.opaque_state_entry(1, 1).unwrap(), None);
    assert_eq!(pre.opaque_state_entry(2, 1), Err(OpaqueStateOrderError::CursorOutOfBounds));
    let mut conflicting = pre.clone(); conflicting.opaque_doors = FixedTable::default();
    conflicting.opaque_doors.admit(1).unwrap(); conflicting.opaque_doors.insert(EntityId(30), door.clone()).unwrap();
    assert_eq!(conflicting.opaque_state_entry(0, 0), Err(OpaqueStateOrderError::IdentityConflict(EntityId(30))));
    assert!(pre.stage_single_opaque_door(&model).is_err());
}

/// 🪟️ Mixed windows and doors share the same ordered host bays as the scene.
#[test]
fn mixed_opening_bays_count_doors_after_windows() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/mixed-opening-bays.json")).unwrap();
    let mut model = crate::model::test_model_single_zone();
    let window = Fenestration {
        id: EntityId(31), name: "First".into(), surface_id: EntityId(30),
        u_value_w_m2k: 2., shgc: 0.5, vlt: 0.5, area_m2: 1., height_m: 1., sill_height_m: 1.,
        frame_conductance_w_k: 0., divider_conductance_w_k: 0., overhang_depth_m: 0., overhang_offset_m: 0.,
        fin_depth_m: 0., fin_offset_m: 0., glazing_construction_id: None, vertices_m: Vec::new(),
    };
    model.fenestrations.push(window.clone());
    let mut second = window;
    second.id = EntityId(32);
    model.fenestrations.push(second);
    let centre = |polygon: Vec<[f64; 3]>| polygon.iter().map(|point| point[0]).sum::<f64>() / polygon.len() as f64;
    let without = fixture["withoutDoorCentersM"].as_array().unwrap();
    for (index, window) in model.fenestrations.iter().enumerate() {
        assert!((centre(model_fenestration_polygon(&model, window)) - without[index].as_f64().unwrap()).abs() < 1e-10);
    }
    let mut builder = PrecomputeBuilder::new(60, 60);
    for _ in 0..10_000 {
        if builder.stage() == PrecomputeStage::CountWindowHosts { break; }
        builder.step(&model).unwrap();
    }
    assert_eq!(builder.stage(), PrecomputeStage::CountWindowHosts);
    model.doors.push(Door { id: EntityId(33), name: "Door".into(), surface_id: EntityId(30),
        construction_id: EntityId(20), area_m2: 1., height_m: 2., sill_height_m: 0., vertices_m: Vec::new() });
    let expected = fixture["windowCentersM"].as_array().unwrap();
    for (index, window) in model.fenestrations.iter().enumerate() {
        assert!((centre(model_fenestration_polygon(&model, window)) - expected[index].as_f64().unwrap()).abs() < 1e-10);
    }
    for _ in 0..4 { builder.step_count_window_hosts(&model); }
    assert_eq!(builder.stage(), PrecomputeStage::Windows);
    builder.set_stage_for_gate(PrecomputeStage::Complete);
    let pre = builder.finish();
    assert_eq!(pre.surfaces.get(&EntityId(30)).unwrap().opening_count, 3);
}
