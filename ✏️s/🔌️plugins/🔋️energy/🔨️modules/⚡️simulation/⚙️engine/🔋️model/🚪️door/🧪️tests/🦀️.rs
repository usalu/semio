//! 🧪️ The door laws, against the language-neutral cases beside this file.

use super::*;

const CASES: &str = include_str!("🧫️fixtures/🔣️.json");

fn points(value: &serde_json::Value) -> Vec<[f64; 3]> {
    value.as_array().unwrap().iter().map(|point| std::array::from_fn(|axis| point[axis].as_f64().unwrap())).collect()
}

fn number(value: &serde_json::Value, key: &str) -> f64 {
    value[key].as_f64().unwrap()
}

fn id(value: &serde_json::Value, key: &str) -> EntityId {
    EntityId(value[key].as_u64().unwrap() as u32)
}

fn model(case: &serde_json::Value, wall: &[[f64; 3]]) -> Model {
    let material = Material { id: EntityId(1), name: "BOARD".into(), roughness: SurfaceRoughness::MediumRough, thickness_m: 0.012, conductivity_w_m_k: 0.16, density_kg_m3: 950.0, specific_heat_j_kg_k: 840.0, thermal_absorptance: 0.9, solar_absorptance: 0.6, visible_absorptance: 0.6 };
    let pane = GlazingMaterial { id: EntityId(5), name: "PANE".into(), thickness_m: 0.003, conductivity_w_m_k: 1.06, solar_transmittance: 0.837, solar_reflectance_front: 0.075, solar_reflectance_back: 0.075, visible_transmittance: 0.898, visible_reflectance_front: 0.081, visible_reflectance_back: 0.081, infrared_transmittance: 0.0, infrared_emissivity_front: 0.84, infrared_emissivity_back: 0.84 };
    let construction = |identifier, layers: &[u32]| Construction { id: EntityId(identifier), name: format!("C{identifier}"), layer_material_ids: layers.iter().copied().map(EntityId).collect() };
    let surfaces = case["surfaces"].as_array().unwrap().iter().map(|surface| Surface {
        id: id(surface, "id"),
        name: "WALL".into(),
        zone_id: EntityId(1),
        class: SurfaceClass::ExteriorWall,
        vertices_m: wall.to_vec(),
        construction_id: EntityId(2),
        outside_boundary_condition: surface["boundary"]["Interzone"].as_u64().map_or(OutsideBoundary::OutdoorAir, |partner| OutsideBoundary::Interzone(EntityId(partner as u32))),
        sun_exposed: true,
        wind_exposed: true,
        multiplier: 1,
    });
    let doors = case["doors"].as_array().unwrap().iter().map(|door| Door { id: id(door, "id"), name: "DOOR".into(), surface_id: id(door, "surface_id"), construction_id: id(door, "construction_id"), area_m2: number(door, "area_m2"), height_m: number(door, "height_m"), sill_height_m: number(door, "sill_height_m"), vertices_m: points(&door["vertices_m"]) });
    let fenestrations = case["fenestrations"].as_array().into_iter().flatten().map(|window| Fenestration {
        id: id(window, "id"), name: "WINDOW".into(), surface_id: id(window, "surface_id"), area_m2: number(window, "area_m2"),
        height_m: 2.0, sill_height_m: 0.0, u_value_w_m2k: 2.0, shgc: 0.5, vlt: 0.5, frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.0, overhang_offset_m: 0.0, fin_depth_m: 0.0, fin_offset_m: 0.0, glazing_construction_id: None, vertices_m: Vec::new(),
    });
    Model { materials: vec![material], glazing_materials: vec![pane], constructions: vec![construction(2, &[1]), construction(6, &[5]), construction(8, &[1, 5])], surfaces: surfaces.collect(), fenestrations: fenestrations.collect(), doors: doors.collect(), ..Model::default() }
}

#[test]
fn every_case_is_refused_by_exactly_its_rules() {
    let cases: serde_json::Value = serde_json::from_str(CASES).unwrap();
    let wall = points(&cases["wall"]);
    assert_eq!(FENESTRATION_PLANE_TOLERANCE_M, number(&cases, "planeToleranceMeters"));
    assert_eq!(OPENING_AREA_TOLERANCE_M2, number(&cases, "areaToleranceSquareMeters"));
    for case in cases["rules"].as_array().unwrap() {
        let found: Vec<(String, u64)> = model(case, &wall).door_refusals().iter().map(|refusal| (refusal.rule.id().to_string(), u64::from(refusal.entity))).collect();
        let expected: Vec<(String, u64)> = case["refusals"].as_array().unwrap().iter().map(|entry| (entry[0].as_str().unwrap().to_string(), entry[1].as_u64().unwrap())).collect();
        assert_eq!(found, expected, "{}", case["name"]);
    }
}

#[test]
fn a_glazing_stack_makes_a_door_glazed() {
    let cases: serde_json::Value = serde_json::from_str(CASES).unwrap();
    let wall = points(&cases["wall"]);
    for (index, glazed) in [(0, false), (1, true)] {
        let model = model(&cases["rules"][index], &wall);
        assert_eq!(model.door_is_glazed(&model.doors[0]), glazed);
    }
}


#[test]
fn authored_doors_must_stay_inside_the_host() {
    let source: serde_json::Value = serde_json::from_str(CASES).unwrap();
    let containment: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️sim/🧪️tests/🧫️fixtures/window-containment.json")).unwrap();
    let ring = |row: &serde_json::Value| row.as_array().unwrap().iter().map(|point| {
        [point[0].as_f64().unwrap(), point[1].as_f64().unwrap(), 0.0]
    }).collect::<Vec<_>>();
    for case in containment["cases"].as_array().unwrap() {
        let host = ring(&case["host"]);
        let mut model = model(&source["rules"][0], &host);
        let door = &mut model.doors[0];
        door.vertices_m = ring(&case["window"]);
        assert_eq!(door.polygon_fits(&model.surfaces[0]), case["contained"].as_bool().unwrap(), "{}", case["id"]);
    }
}


#[test]
fn authored_rectangular_doors_and_windows_report_overlap() {
    let source: serde_json::Value = serde_json::from_str(CASES).unwrap();
    let wall = points(&source["wall"]);
    let mut model = model(&source["rules"][0], &wall);
    let ring = |left, right| vec![[left, 0.0, 0.0], [right, 0.0, 0.0], [right, 0.0, 2.0], [left, 0.0, 2.0]];
    model.doors[0].vertices_m = ring(1.0, 2.0);
    model.doors[0].area_m2 = 2.0;
    let mut second = model.doors[0].clone();
    second.id = EntityId(8);
    second.vertices_m = ring(1.5, 2.5);
    model.doors.push(second);
    assert!(model.door_refusals().iter().any(|issue| issue.rule == ModelRule::OpeningOverlap && issue.entity == 3));
    model.doors[1].vertices_m = ring(2.0, 3.0);
    assert!(!model.door_refusals().iter().any(|issue| issue.rule == ModelRule::OpeningOverlap));
    let door = model.doors.pop().unwrap();
    model.fenestrations.push(Fenestration {
        id: door.id, name: "WINDOW".into(), surface_id: door.surface_id, area_m2: door.area_m2,
        height_m: 2.0, sill_height_m: 0.0, u_value_w_m2k: 2.0, shgc: 0.5, vlt: 0.5,
        frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.0, overhang_offset_m: 0.0, fin_depth_m: 0.0, fin_offset_m: 0.0,
        glazing_construction_id: None, vertices_m: ring(1.5, 2.5),
    });
    assert!(model.door_refusals().iter().any(|issue| issue.rule == ModelRule::OpeningOverlap && issue.entity == 3));
    model.fenestrations[0].vertices_m = vec![[1.5, 0.0, 0.0], [2.5, 0.0, 0.0], [1.5, 0.0, 2.0]];
    assert!(!model.door_refusals().iter().any(|issue| issue.rule == ModelRule::OpeningOverlap));
}
