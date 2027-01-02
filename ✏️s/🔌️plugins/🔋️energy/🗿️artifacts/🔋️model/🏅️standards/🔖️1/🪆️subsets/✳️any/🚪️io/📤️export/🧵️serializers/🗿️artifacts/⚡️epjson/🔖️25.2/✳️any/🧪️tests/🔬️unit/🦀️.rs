use super::*;
use semio_framework_test_fixtures::fixture_path;

fn case(name: &str) -> Model {
    crate::bestest::model(name).expect("bestest case")
}

#[semio_framework_async_macros::async_test]
async fn writes_every_contract_object_type_for_case_600() {
    let (document, diagnostics) = encode_model_with_diagnostics(&case("600"));
    let Value::Object(root) = &document else { panic!("epJSON root must be an object") };
    for required in [
        "Version",
        "SimulationControl",
        "Building",
        "ShadowCalculation",
        "Site:Location",
        "GlobalGeometryRules",
        "Timestep",
        "RunPeriod",
        "ScheduleTypeLimits",
        "Schedule:Constant",
        "Material",
        "Material:NoMass",
        "WindowMaterial:Glazing",
        "WindowMaterial:Gas",
        "WindowMaterial:SimpleGlazingSystem",
        "Construction",
        "Zone",
        "BuildingSurface:Detailed",
        "FenestrationSurface:Detailed",
        "ZoneInfiltration:DesignFlowRate",
        "ElectricEquipment",
        "ThermostatSetpoint:DualSetpoint",
        "ZoneControl:Thermostat",
        "ZoneHVAC:IdealLoadsAirSystem",
        "ZoneHVAC:EquipmentList",
        "ZoneHVAC:EquipmentConnections",
        "NodeList",
        "Output:Variable",
        "Output:Meter",
        "Output:SQLite",
    ] {
        assert!(root.contains_key(required), "case 600 epJSON is missing {required}");
    }
    assert!(diagnostics.is_empty(), "case 600 must export without refusals, got {diagnostics:?}");
}

#[semio_framework_async_macros::async_test]
async fn places_the_two_ashrae_140_south_windows_where_the_standard_puts_them() {
    let model = case("600");
    let south = model.surfaces.iter().find(|surface| surface.name == "South Wall").expect("south wall");
    let hosted: Vec<&Fenestration> = model.fenestrations.iter().filter(|window| window.surface_id == south.id).collect();
    assert_eq!(hosted.len(), 2, "case 600 has two south windows");
    let mut spans = Vec::new();
    for (index, window) in hosted.iter().enumerate() {
        let rectangle = aperture_rectangle(south, window, index, hosted.len()).expect("rectangle");
        let xs: Vec<f64> = rectangle.iter().map(|vertex| vertex[0]).collect();
        let zs: Vec<f64> = rectangle.iter().map(|vertex| vertex[2]).collect();
        spans.push((xs.iter().cloned().fold(f64::INFINITY, f64::min), xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max), zs.iter().cloned().fold(f64::INFINITY, f64::min), zs.iter().cloned().fold(f64::NEG_INFINITY, f64::max)));
    }
    spans.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("finite"));
    for (index, expected) in [(0.5, 3.5), (4.5, 7.5)].iter().enumerate() {
        assert!((spans[index].0 - expected.0).abs() < 1e-6, "window {index} starts at {} not {}", spans[index].0, expected.0);
        assert!((spans[index].1 - expected.1).abs() < 1e-6, "window {index} ends at {} not {}", spans[index].1, expected.1);
        assert!((spans[index].2 - 0.2).abs() < 1e-6, "window {index} sill is {}", spans[index].2);
        assert!((spans[index].3 - 2.2).abs() < 1e-6, "window {index} head is {}", spans[index].3);
    }
}

#[semio_framework_async_macros::async_test]
async fn outward_normals_survive_the_documented_counterclockwise_winding() {
    let model = case("600");
    let expected: [(&str, [f64; 3]); 6] = [("South Wall", [0.0, -1.0, 0.0]), ("East Wall", [1.0, 0.0, 0.0]), ("North Wall", [0.0, 1.0, 0.0]), ("West Wall", [-1.0, 0.0, 0.0]), ("Roof", [0.0, 0.0, 1.0]), ("Floor", [0.0, 0.0, -1.0])];
    for (name, normal) in expected {
        let surface = model.surfaces.iter().find(|surface| surface.name == name).expect("surface");
        let computed = surface_normal(&surface.vertices_m).expect("normal");
        for axis in 0..3 {
            assert!((computed[axis] - normal[axis]).abs() < 1e-9, "{name} normal {computed:?} != {normal:?}");
        }
    }
}

fn object<'a>(root: &'a Object, kind: &str, name: &str) -> &'a Object {
    let Some(Value::Object(group)) = root.get(kind) else { panic!("{kind} is missing") };
    let Some(Value::Object(entry)) = group.get(name) else { panic!("{kind} {name:?} is missing") };
    entry
}

fn corner(entry: &Object, index: usize) -> Vec3 {
    let read = |axis: &str| entry.get(&format!("vertex_{index}_{axis}_coordinate")).and_then(Value::as_f64).expect("aperture corner");
    [read("x"), read("y"), read("z")]
}

fn first_vertex(entry: &Object) -> Vec3 {
    let Some(Value::Array(vertices)) = entry.get("vertices") else { panic!("vertices") };
    let Some(Value::Object(vertex)) = vertices.first() else { panic!("first vertex") };
    let read = |key: &str| vertex.get(key).and_then(Value::as_f64).expect("coordinate");
    [read("vertex_x_coordinate"), read("vertex_y_coordinate"), read("vertex_z_coordinate")]
}

/// 💨️ The engine runs `ScheduledAch` as schedule × rate, so the document states a constant design
/// flow whatever the model's (unused) coefficient fields hold — case 600 carries zeros there.
#[semio_framework_async_macros::async_test]
async fn a_scheduled_air_change_rate_is_a_constant_design_flow() {
    let model = case("600");
    assert!(model.infiltrations.iter().all(|entry| entry.constant_term_coefficient == 0.0), "case 600's infiltration carries the unused zero coefficients");
    let Value::Object(root) = encode_model(&model) else { panic!("object") };
    let Some(Value::Object(group)) = root.get("ZoneInfiltration:DesignFlowRate") else { panic!("infiltration") };
    for (_, value) in group.iter() {
        let Value::Object(entry) = value else { panic!("object") };
        let read = |key: &str| entry.get(key).and_then(Value::as_f64).expect("coefficient");
        assert_eq!([read("constant_term_coefficient"), read("temperature_term_coefficient"), read("velocity_term_coefficient"), read("velocity_squared_term_coefficient")], CONSTANT_DESIGN_FLOW_COEFFICIENTS);
    }
}

/// 🪟️ Case 600's windows name the two-pane `Double Clear Glazing` stack, so their apertures are that
/// stack; the simple-glazing fallback travels as a material only, with no construction of its own.
#[semio_framework_async_macros::async_test]
async fn a_window_with_a_glazing_construction_is_its_layered_stack() {
    let model = case("600");
    let Value::Object(root) = encode_model(&model) else { panic!("object") };
    for window in &model.fenestrations {
        let stack = glazing_stack(&model, window).expect("case 600 binds its windows to a glazing construction");
        assert_eq!(object(&root, "FenestrationSurface:Detailed", &window.name).get("construction_name").and_then(Value::as_str), Some(stack.name.as_str()));
        let Some(Value::Object(constructions)) = root.get("Construction") else { panic!("Construction") };
        assert!(!constructions.contains_key(&glazing_construction_name(&window.name)), "{}: a bound window writes no simple-glazing construction", window.name);
        assert_eq!(object(&root, "WindowMaterial:SimpleGlazingSystem", &glazing_material_name(&window.name)).get("u_factor").and_then(Value::as_f64), Some(window.u_value_w_m2k));
    }
    let unbound = Model { fenestrations: model.fenestrations.iter().cloned().map(|window| Fenestration { glazing_construction_id: None, ..window }).collect(), ..model.clone() };
    let Value::Object(root) = encode_model(&unbound) else { panic!("object") };
    for window in &unbound.fenestrations {
        assert_eq!(object(&root, "FenestrationSurface:Detailed", &window.name).get("construction_name").and_then(Value::as_str), Some(glazing_construction_name(&window.name).as_str()));
    }
}

/// 📐️ Every ring starts at its upper-left corner seen from outside — exactly where NREL's own ASHRAE
/// 140 encoding (honeybee → OpenStudio, the committed reference's producer) starts it.
#[semio_framework_async_macros::async_test]
async fn every_ring_starts_at_its_upper_left_corner_seen_from_outside() {
    let model = case("600");
    let Value::Object(root) = encode_model(&model) else { panic!("object") };
    for (surface, expected) in [("South Wall", [0.0, 0.0, 2.7]), ("East Wall", [8.0, 0.0, 2.7]), ("North Wall", [8.0, 6.0, 2.7]), ("West Wall", [0.0, 6.0, 2.7]), ("Roof", [0.0, 6.0, 2.7]), ("Floor", [8.0, 6.0, 0.0])] {
        let first = first_vertex(object(&root, "BuildingSurface:Detailed", surface));
        assert!((0..3).all(|axis| (first[axis] - expected[axis]).abs() < 1e-9), "{surface} starts at {first:?}, not its upper-left corner {expected:?}");
    }
    for (window, upper_left, lower_left) in [("South Window West", [0.5, 0.0, 2.2], [0.5, 0.0, 0.2]), ("South Window East", [4.5, 0.0, 2.2], [4.5, 0.0, 0.2])] {
        let entry = object(&root, "FenestrationSurface:Detailed", window);
        for (index, expected) in [(1, upper_left), (2, lower_left)] {
            let found = corner(entry, index);
            assert!((0..3).all(|axis| (found[axis] - expected[axis]).abs() < 1e-9), "{window} corner {index} is {found:?}, not {expected:?}");
        }
    }
    for surface in &model.surfaces {
        let rotated = upper_left_first(&surface.vertices_m);
        let offset = rotated.iter().position(|vertex| *vertex == surface.vertices_m[0]).expect("a rotation keeps every vertex");
        assert!((0..rotated.len()).all(|index| rotated[(offset + index) % rotated.len()] == surface.vertices_m[index]), "{} keeps its winding", surface.name);
    }
}

#[semio_framework_async_macros::async_test]
async fn massless_ashrae_140_insulation_becomes_material_no_mass() {
    let model = case("600");
    let insulation = model.materials.iter().find(|material| material.name == "Floor Insulation").expect("floor insulation");
    assert!(is_massless(insulation), "the standard tabulates this layer with zero density and specific heat");
    let Value::Object(root) = encode_model(&model) else { panic!("object") };
    let Some(Value::Object(no_mass)) = root.get("Material:NoMass") else { panic!("Material:NoMass") };
    let Some(Value::Object(entry)) = no_mass.get("Floor Insulation") else { panic!("Floor Insulation") };
    let resistance = entry.get("thermal_resistance").and_then(Value::as_f64).expect("resistance");
    assert!((resistance - insulation.thickness_m / insulation.conductivity_w_m_k).abs() < 1e-9, "R must be thickness/conductivity, got {resistance}");
}

#[semio_framework_async_macros::async_test]
async fn a_free_float_case_writes_no_hvac_at_all() {
    let Value::Object(root) = encode_model(&case("600FF")) else { panic!("object") };
    for absent in ["ZoneHVAC:IdealLoadsAirSystem", "ZoneControl:Thermostat", "ThermostatSetpoint:DualSetpoint", "ZoneHVAC:EquipmentList"] {
        assert!(!root.contains_key(absent), "600FF must not carry {absent}");
    }
}

//#region 🧫️Fixtures
/// 🧫️ The cases whose exported document is COMMITTED, so `oracle-epjson` and its dashboard command
/// `@semio-tech/energy-oracle-py:oracle-epjson` have a real file to hand EnergyPlus without first
/// running a Rust test, and so a reviewer can read the document the codec actually writes.
/// Exactly the four the `🏛️export-epjson-runs-in-energyplus` case simulates.
const COMMITTED_EPJSON_CASES: [&str; 4] = ["600", "600FF", "900", "900FF"];

fn epjson_fixture_path(case: &str) -> std::path::PathBuf {
    fixture_path!("../../../../🧪️tests/🧫️fixtures").join(format!("🏛️bestest-{case}")).join("⚡️model.epJSON")
}

fn exported(name: &str) -> String {
    format!("{}\n", semio_framework_pack_json::to_string_pretty(&encode_model(&case(name))))
}

/// 🧫️ THE generator, inert unless `SEMIO_ENERGY_EPJSON_REGENERATE` is set, so a normal
/// `cargo test` can never make the guard below pass by rewriting what it checks.
#[test]
fn regenerate_committed_epjson_fixtures() {
    if std::env::var_os("SEMIO_ENERGY_EPJSON_REGENERATE").is_none() {
        return;
    }
    for name in COMMITTED_EPJSON_CASES {
        let path = epjson_fixture_path(name);
        std::fs::create_dir_all(path.parent().expect("fixture directory")).expect("fixture directory is writable");
        std::fs::write(&path, exported(name)).expect("fixture is writable");
    }
}

/// 🧫️ Every committed document must be byte-identical to what the codec writes today.
#[test]
fn committed_epjson_fixtures_match_the_codec() {
    for name in COMMITTED_EPJSON_CASES {
        let path = epjson_fixture_path(name);
        let committed = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("committed epJSON {} is missing: {error} — rerun with SEMIO_ENERGY_EPJSON_REGENERATE=1", path.display()));
        assert_eq!(committed, exported(name), "committed epJSON for case {name} is stale — rerun with SEMIO_ENERGY_EPJSON_REGENERATE=1");
    }
}
//#endregion 🧫️Fixtures

#[semio_framework_async_macros::async_test]
async fn a_time_series_schedule_is_reported_rather_than_dropped() {
    let mut model = case("600");
    model.schedules.time_series.push(crate::schedule::TimeSeriesSchedule { id: ScheduleId(99), values: vec![1.0, 2.0], timestep_seconds: 3600 });
    let (_, diagnostics) = encode_model_with_diagnostics(&model);
    assert!(diagnostics.iter().any(|diagnostic| diagnostic.code.as_str() == "epjson.schedule.time-series-unsupported"), "expected a structured refusal, got {diagnostics:?}");
}

#[test]
fn strict_exports_refuse_unrepresented_central_air_before_writing() {
    use crate::model::{AirSystemDesign, ModelAirLoop};
    use crate::schedule::ScheduleId;
    let rows = semio_framework_pack_json::parse(include_str!("central-air-refusal.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in rows.as_array().unwrap() {
        let mut model=case("600");
        if row.get("loop").and_then(Value::as_bool)==Some(true) {
            model.air_loops.push(ModelAirLoop{id:EntityId(400),name:"Central".into(),supply_node_id:1,return_node_id:2,design_supply_air_flow_m3_s:0.5,terminal_zone_ids:vec![model.zones[0].id]});
        }
        if row.get("design").and_then(Value::as_bool)==Some(true) {
            model.air_system_designs.push(AirSystemDesign{id:EntityId(401),air_loop_id:EntityId(400),availability_schedule_id:ScheduleId(1),setpoint_manager_id:EntityId(402),minimum_supply_temperature_c:12.0,maximum_supply_temperature_c:36.0,fan_pressure_pa:300.0,fan_efficiency:0.6,heating:None,cooling:None,economizer:None,heat_recovery_effectiveness:None,terminals:Vec::new()});
        }
        let rejected=row.get("refuse").and_then(Value::as_bool).unwrap();
        let json=semio_framework_pack_json::to_json_string(&model);
        let epjson=epjson_from_model_json(&json);
        let idf=crate::idf::idf_from_model_json(&json);
        assert_eq!(epjson.is_err(),rejected,"{row:?}");assert_eq!(idf.is_err(),rejected,"{row:?}");
        let snapshot=EnergyModelSnapshot::from_model(&model).unwrap();
        assert_eq!(serialize_bytes_noticed(&snapshot).is_err(),rejected,"{row:?}");
        assert_eq!(crate::idf::serialize_bytes(&snapshot).is_err(),rejected,"{row:?}");
        if rejected {
            for message in [epjson.unwrap_err(),idf.unwrap_err()] {
                assert!(message.contains("central air") && message.contains("zentrale"),"{message}");
            }
            let (_,diagnostics)=encode_model_with_diagnostics(&model);
            assert!(diagnostics.iter().any(|d| d.code.as_str()=="epjson.air-system-design-unsupported" || d.code.as_str()=="epjson.entity.not-written"));
        }
    }
}

#[test]
fn strict_exports_refuse_unrepresented_mechanical_ventilation() {
    let rows = semio_framework_pack_json::parse(include_str!("../../../../../../../🧫️fixtures/night-ventilation-refusal.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in rows.as_array().unwrap() {
        let name = row.get("case").and_then(Value::as_str).unwrap();
        let rejected = row.get("refuse").and_then(Value::as_bool).unwrap();
        let model = case(name);
        let (_, diagnostics) = encode_model_with_diagnostics(&model);
        let has_refusal = diagnostics.iter().any(|diagnostic| diagnostic.code.as_str() == "epjson.mechanical-ventilation-unsupported");
        assert_eq!(has_refusal, rejected, "BESTEST {name}");

        let json = semio_framework_pack_json::to_json_string(&model);
        assert_eq!(epjson_from_model_json(&json).is_err(), rejected, "BESTEST {name}");
        assert_eq!(crate::idf::idf_from_model_json(&json).is_err(), rejected, "BESTEST {name}");

        let snapshot = EnergyModelSnapshot::from_model(&model).unwrap();
        assert_eq!(serialize_bytes_noticed(&snapshot).is_err(), rejected, "BESTEST {name}");
        assert_eq!(crate::idf::serialize_bytes(&snapshot).is_err(), rejected, "BESTEST {name}");
    }
}


#[test]
fn authored_openings_export_as_valid_triangles_without_losing_area() {
    let mut model = case("600");
    model.fenestrations.truncate(1);
    let window = &mut model.fenestrations[0];
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/concave-opening.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let scale = fixture.get("feetToMeters").and_then(Value::as_f64).unwrap();
    window.vertices_m = fixture.get("pointsFeet").and_then(Value::as_array).unwrap().iter().map(|point| {
        let point = point.as_array().unwrap();
        std::array::from_fn(|axis| point[axis].as_f64().unwrap() * scale)
    }).collect();
    let name = window.name.clone();
    let construction = glazing_stack(&model, &model.fenestrations[0]).unwrap().name.clone();
    let window = &model.fenestrations[0];
    let host = model.surfaces.iter().find(|surface| surface.id == window.surface_id).unwrap().name.clone();
    let (document, diagnostics) = encode_model_with_diagnostics(&model);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let json = semio_framework_pack_json::to_json_string(&model);
    let idf = crate::idf::idf_from_model_json(&json).expect("valid IDF");
    let records = crate::idf::parse_records(&idf).unwrap();
    let converted = crate::idf::records_to_epjson(&records, crate::idf::DICTIONARY).unwrap().value;
    let converted = converted.get("FenestrationSurface:Detailed").and_then(Value::as_object).unwrap();
    let Value::Object(root) = document else { panic!("root") };
    let Some(Value::Object(apertures)) = root.get("FenestrationSurface:Detailed") else { panic!("apertures") };
    assert_eq!(apertures.len(), 6);
    let mut area = 0.0;
    for (key, value) in apertures.iter() {
        assert!(key.starts_with(&name));
        let Value::Object(fields) = value else { panic!("fields") };
        let idf_fields = converted.get(key).and_then(Value::as_object).unwrap();
        for index in 1..=3 { assert_eq!(corner(fields, index), corner(idf_fields, index)); }
        assert_eq!(idf_fields.get("number_of_vertices").and_then(Value::as_f64), Some(3.0));
        assert_eq!(fields.get("number_of_vertices").and_then(Value::as_f64), Some(3.0));
        assert!(!fields.contains_key("vertex_4_x_coordinate") && !fields.contains_key("vertex_5_x_coordinate"));
        assert_eq!(fields.get("building_surface_name").and_then(Value::as_str), Some(host.as_str()));
        assert_eq!(fields.get("construction_name").and_then(Value::as_str), Some(construction.as_str()));
        let [a, b, c] = [corner(fields, 1), corner(fields, 2), corner(fields, 3)];
        area += ((b[0]-a[0])*(c[2]-a[2])-(b[2]-a[2])*(c[0]-a[0])).abs()/2.0;
    }
    assert!((area - fixture.get("areaM2").and_then(Value::as_f64).unwrap()).abs() < 1e-9, "area {area}");
}

#[test]
fn triangles_and_shaded_complex_openings_are_exported() {
    let mut model = case("600");
    model.fenestrations.truncate(1);
    model.fenestrations[0].vertices_m = vec![[1.0,0.0,0.4],[4.0,0.0,0.4],[3.0,0.0,2.4]];
    let (doc, notices) = encode_model_with_diagnostics(&model);
    assert!(notices.is_empty(), "{notices:?}");
    let Value::Object(root) = doc else { panic!("root") };
    let fields = object(&root, "FenestrationSurface:Detailed", &model.fenestrations[0].name);
    assert_eq!(fields.get("number_of_vertices").and_then(Value::as_f64), Some(3.0));
    model.fenestrations[0].overhang_depth_m = 0.5;
    let (triangle, notices) = encode_model_with_diagnostics(&model);
    assert!(notices.is_empty(), "{notices:?}");
    assert_eq!(triangle.get("Shading:Building:Detailed").and_then(Value::as_object).unwrap().len(), 1);
    model.fenestrations[0].vertices_m = vec![[1.0,0.0,0.4],[4.0,0.0,0.4],[4.0,0.0,2.4],[3.0,0.0,2.4],[3.0,0.0,1.4],[1.0,0.0,1.4]];
    model.fenestrations[0].overhang_depth_m = 0.5;
    model.fenestrations[0].fin_depth_m = 0.25;
    let (doc, notices) = encode_model_with_diagnostics(&model);
    assert!(notices.is_empty(), "{notices:?}");
    let Value::Object(root) = doc else { panic!("root") };
    let shades = root.get("Shading:Building:Detailed").and_then(Value::as_object).unwrap();
    assert_eq!(shades.len(), 3);
    assert!(!root.contains_key("Shading:Overhang:Projection") && !root.contains_key("Shading:Fin:Projection"));
    let name = &model.fenestrations[0].name;
    let overhang = object(&root, "Shading:Building:Detailed", &format!("{name} Projection 1"));
    let Value::Array(vertices) = overhang.get("vertices").unwrap() else { panic!("vertices") };
    let points: Vec<Vec3> = vertices.iter().map(|vertex| {
        let vertex = vertex.as_object().unwrap();
        ["vertex_x_coordinate", "vertex_y_coordinate", "vertex_z_coordinate"].map(|key| vertex.get(key).and_then(Value::as_f64).unwrap())
    }).collect();
    assert_eq!(points, vec![[1.0,0.0,2.4],[1.0,-0.5,2.4],[4.0,-0.5,2.4],[4.0,0.0,2.4]]);
    let fin = object(&root, "Shading:Building:Detailed", &format!("{name} Projection 2"));
    let Value::Array(vertices) = fin.get("vertices").unwrap() else { panic!("vertices") };
    let tip = vertices[2].as_object().unwrap();
    assert_eq!(tip.get("vertex_x_coordinate").and_then(Value::as_f64), Some(1.0));
    assert_eq!(tip.get("vertex_y_coordinate").and_then(Value::as_f64), Some(-0.25));
    assert_eq!(tip.get("vertex_z_coordinate").and_then(Value::as_f64), Some(2.4));
    let json = semio_framework_pack_json::to_json_string(&model);
    assert!(epjson_from_model_json(&json).is_ok());
    assert!(crate::idf::idf_from_model_json(&json).is_ok());
}


#[test]
fn concave_quadrilateral_is_split_and_nonplanar_geometry_refused() {
    let mut model = case("600");
    model.fenestrations.truncate(1);
    model.fenestrations[0].vertices_m = vec![[1.0,0.0,0.4],[4.0,0.0,0.4],[2.0,0.0,1.0],[1.0,0.0,2.4]];
    let (doc, notices) = encode_model_with_diagnostics(&model);
    assert!(notices.is_empty(), "{notices:?}");
    let Value::Object(root) = doc else { panic!("root") };
    let Some(Value::Object(group)) = root.get("FenestrationSurface:Detailed") else { panic!("group") };
    assert_eq!(group.len(), 2);
    model.fenestrations[0].vertices_m[2][1] = 0.1;
    let (_, notices) = encode_model_with_diagnostics(&model);
    assert!(notices.iter().any(|d| d.code.as_str() == "epjson.fenestration.geometry-unsupported"));
    let json = semio_framework_pack_json::to_json_string(&model);
    assert!(epjson_from_model_json(&json).is_err());
    assert!(crate::idf::idf_from_model_json(&json).is_err());
}


#[test]
fn projection_depths_use_authored_rectangle_dimensions() {
    let mut model = case("600");
    model.fenestrations.truncate(1);
    let window = &mut model.fenestrations[0];
    window.vertices_m = vec![[1.0,0.0,0.4],[4.0,0.0,0.4],[4.0,0.0,2.4],[1.0,0.0,2.4]];
    window.height_m = 1.0;
    window.overhang_depth_m = 0.6;
    window.fin_depth_m = 0.9;
    let name = window.name.clone();
    let (doc, notices) = encode_model_with_diagnostics(&model);
    assert!(notices.is_empty(), "{notices:?}");
    let Value::Object(root) = doc else { panic!("root") };
    let overhang = object(&root, "Shading:Overhang:Projection", &format!("{name} Overhang"));
    let fins = object(&root, "Shading:Fin:Projection", &format!("{name} Fins"));
    assert!((overhang.get("depth_as_fraction_of_window_door_height").and_then(Value::as_f64).unwrap() - 0.3).abs() < 1e-12);
    for key in ["left_depth_as_fraction_of_window_door_width", "right_depth_as_fraction_of_window_door_width"] {
        assert!((fins.get(key).and_then(Value::as_f64).unwrap() - 0.3).abs() < 1e-12);
    }
}


#[test]
fn concave_doors_have_reciprocal_energyplus_openings() {
    let mut model = case("600");
    let host_id = model.fenestrations[0].surface_id;
    model.fenestrations.clear();
    let host = model.surfaces.iter_mut().find(|surface| surface.id == host_id).unwrap();
    let partner_id = EntityId(950_001);
    let mut adjacent = host.clone();
    adjacent.id = partner_id;
    adjacent.name = "Adjacent wall".into();
    adjacent.vertices_m.reverse();
    adjacent.outside_boundary_condition = OutsideBoundary::Interzone(host_id);
    host.outside_boundary_condition = OutsideBoundary::Interzone(partner_id);
    let construction_id = host.construction_id;
    let host_name = host.name.clone();
    let mut adjacent_zone = model.zones[0].clone();
    adjacent_zone.id = EntityId(950_002);
    adjacent_zone.name = "Adjacent room".into();
    adjacent.zone_id = adjacent_zone.id;
    model.zones.push(adjacent_zone);
    model.surfaces.push(adjacent);
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/concave-opening.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let scale = fixture.get("feetToMeters").and_then(Value::as_f64).unwrap();
    let area = fixture.get("areaM2").and_then(Value::as_f64).unwrap();
    let vertices_m = fixture.get("pointsFeet").and_then(Value::as_array).unwrap().iter().map(|point| {
        let point = point.as_array().unwrap();
        std::array::from_fn(|axis| point[axis].as_f64().unwrap() * scale)
    }).collect();
    model.doors.push(crate::model::Door { id: EntityId(950_003), name: "Passage".into(), surface_id: host_id, construction_id, area_m2: area, height_m: 2., sill_height_m: 0., vertices_m });
    let (document, notices) = encode_model_with_diagnostics(&model);
    assert!(notices.is_empty(), "{notices:?}");
    let apertures = document.get("FenestrationSurface:Detailed").and_then(Value::as_object).unwrap();
    assert_eq!(apertures.len(), 12);
    let mut measured = 0.0;
    for (name, value) in apertures.iter() {
        let row = value.as_object().unwrap();
        assert_eq!(row.get("surface_type").and_then(Value::as_str), Some("Door"));
        assert_eq!(row.get("number_of_vertices").and_then(Value::as_f64), Some(3.0));
        let other_name = row.get("outside_boundary_condition_object").and_then(Value::as_str).unwrap();
        let other = apertures.get(other_name).and_then(Value::as_object).unwrap();
        assert_eq!(other.get("outside_boundary_condition_object").and_then(Value::as_str), Some(name));
        let [a, b, c] = [corner(row, 1), corner(row, 2), corner(row, 3)];
        if row.get("building_surface_name").and_then(Value::as_str) == Some(host_name.as_str()) {
            measured += ((b[0]-a[0])*(c[2]-a[2])-(b[2]-a[2])*(c[0]-a[0])).abs()/2.0;
            assert_eq!(other.get("building_surface_name").and_then(Value::as_str), Some("Adjacent wall"));
        }
    }
    assert!((measured - area).abs() < 1e-9);
    let native = semio_framework_pack_json::to_json_string(&model);
    let idf = crate::idf::idf_from_model_json(&native).unwrap();
    let records = crate::idf::parse_records(&idf).unwrap();
    let converted = crate::idf::records_to_epjson(&records, crate::idf::DICTIONARY).unwrap().value;
    assert_eq!(converted.get("FenestrationSurface:Detailed").and_then(Value::as_object).unwrap().len(), apertures.len());
    let mut wrong_host = model.doors[0].clone();
    wrong_host.surface_id = partner_id;
    wrong_host.id = EntityId(950_004);
    wrong_host.name = "Duplicate passage".into();
    model.doors.push(wrong_host);
    assert!(epjson_from_model_json(&semio_framework_pack_json::to_json_string(&model)).is_err());
}

#[test]
fn wall_infiltration_exchange_requires_the_same_basis_and_a_fraction() {
    let source = include_str!("../🧫️fixtures/wall-infiltration-exchange.json");
    let cases: serde_json::Value = serde_json::from_str(source).unwrap();
    let model = crate::model::test_model_single_zone();
    for case in cases.as_array().unwrap() {
        let surfaces = case["walls"].as_array().unwrap().iter().map(|row| entry(row[0].as_str().unwrap(), [
            field("surface_type", row[1].as_str().unwrap()),
            field("outside_boundary_condition", row[2].as_str().unwrap()),
            field("zone_name", "Zone 1"),
        ]));
        let document = Object::from_iter([
            ("Zone", Value::Object(Object::from_iter([entry("Zone 1", [])]))),
            ("Schedule:Constant", Value::Object(Object::from_iter([entry("Availability", [field("hourly_value", case["fraction"].as_f64().unwrap())])]))),
            ("BuildingSurface:Detailed", Value::Object(Object::from_iter(surfaces))),
        ].into_iter().map(|(key, value)| (key.to_string(), value)));
        let exchange = WallInfiltrationExchange::from_document(&document).unwrap();
        let zones = exchange.model_zone_ids(&model, |_| "Zone 1".to_string(), |surface| surface.name.clone());
        assert_eq!(zones.get("zone 1") == Some(&EntityId(1)), case["basis"].as_bool().unwrap(), "{}", case["name"]);
        assert_eq!(exchange.supports_schedule("availability"), case["schedule"].as_bool().unwrap(), "{}", case["name"]);
    }
}
