from pathlib import Path
import hashlib, json, sys

base = Path("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine")
changes = {
"🔄️air_exchange/🦀️.rs": [
("    WindAndStack,\n}", "    WindAndStack,\n    PerExteriorWallArea,\n}"),
("zone_volume_m3: f64, exterior_area_m2: f64, outdoor_temp_c", "zone_volume_m3: f64, exterior_area_m2: f64, exterior_wall_area_m2: f64, outdoor_temp_c"),
("        InfiltrationMethod::PerExteriorArea => sf * spec.flow_per_exterior_area_m3_s_m2 * exterior_area_m2,\n", "        InfiltrationMethod::PerExteriorArea => sf * spec.flow_per_exterior_area_m3_s_m2 * exterior_area_m2,\n        InfiltrationMethod::PerExteriorWallArea => sf * spec.flow_per_exterior_area_m3_s_m2 * exterior_wall_area_m2,\n"),
("zone_volume_m3: f64, exterior_area_m2: f64, t_zone_c", "zone_volume_m3: f64, exterior_area_m2: f64, exterior_wall_area_m2: f64, t_zone_c"),
("zone_volume_m3, exterior_area_m2, t_out_c", "zone_volume_m3, exterior_area_m2, exterior_wall_area_m2, t_out_c"),
],
"🧠️precompute/🧾️records-and-precomputed-model/🦀️.rs": [
("    pub exterior_area_m2: f64,\n", "    pub exterior_area_m2: f64,\n    pub exterior_wall_area_m2: f64,\n"),
],
"🧠️precompute/🏗️precompute-builder/🦀️.rs": [
("        if matches!(surface.outside_boundary_condition, OutsideBoundary::OutdoorAir) { geometry.exterior_area_m2 += gross; }", "        if matches!(surface.outside_boundary_condition, OutsideBoundary::OutdoorAir) {\n            geometry.exterior_area_m2 += gross;\n            if matches!(surface.class, SurfaceClass::ExteriorWall) { geometry.exterior_wall_area_m2 += gross; }\n        }"),
],
"🌰️kernel/🧭️zone-preparation/🦀️.rs": [
("zone.volume_m3, geometry.exterior_area_m2, self.weather", "zone.volume_m3, geometry.exterior_area_m2, geometry.exterior_wall_area_m2, self.weather"),
],
"🔄️air_exchange/🧪️tests/🔬️unit/🦀️.rs": [
("infiltration_flow_m3_s(&spec, 200.0, 50.0, 5.0", "infiltration_flow_m3_s(&spec, 200.0, 50.0, 30.0, 5.0"),
],
}

changes["🔄️air_exchange/🧪️tests/🔬️unit/🦀️.rs"].append(("use crate::units::P_STD;\n", """use crate::units::P_STD;

#[test]
fn wall_and_all_exterior_methods_use_distinct_gross_bases() {
    let mut spec = InfiltrationSpec {
        method: InfiltrationMethod::PerExteriorWallArea, schedule_factor: 0.5, ach: 0.0,
        flow_per_exterior_area_m3_s_m2: 0.00018, effective_leakage_area_m2: 0.0,
        discharge_coefficient: 0.0, constant_coefficient: 0.0, temperature_coefficient: 0.0,
        velocity_coefficient: 0.0, velocity_squared_coefficient: 0.0, stack_height_m: 0.0,
    };
    let ventilation = VentilationSpec { design_flow_m3_s: 0.0, schedule_factor: 1.0, heat_recovery_effectiveness: 0.0, fan_heat_gain_w: 0.0, supply_temp_c: None };
    let wall = infiltration_flow_m3_s(&spec, 106.0, 54.0, 36.0, 5.0, 22.0, 3.0, P_STD);
    assert!((wall - 0.00324).abs() < 1e-12);
    let combined = compute_air_exchange(&spec, &ventilation, 106.0, 54.0, 36.0, 22.0, 0.008, 5.0, 0.004, 3.0, P_STD);
    assert!((combined.infiltration_flow_m3_s - wall).abs() < 1e-12);
    assert_eq!(infiltration_flow_m3_s(&spec, 106.0, 54.0, 0.0, 5.0, 22.0, 3.0, P_STD), 0.0);
    spec.method = InfiltrationMethod::PerExteriorArea;
    assert!((infiltration_flow_m3_s(&spec, 106.0, 54.0, 36.0, 5.0, 22.0, 3.0, P_STD) - 0.00486).abs() < 1e-12);
}
"""))
changes["🧠️precompute/🧪️tests/🔬️unit/🦀️.rs"] = [("use crate::schedule::ScheduleId;\n", """use crate::schedule::ScheduleId;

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
""")]

manifest = Path(__file__).with_suffix(".preimage.json")
if "--freeze" in sys.argv:
    if manifest.exists(): raise SystemExit("manifest already exists")
    manifest.write_text(json.dumps({name: hashlib.sha256((base/name).read_bytes()).hexdigest() for name in changes}, indent=2)+"\n")
    print("preimage frozen")
    raise SystemExit
expected = json.loads(manifest.read_text())
output = {}
for name, edits in changes.items():
    path = base/name
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != expected[name]: raise SystemExit("preimage changed: "+name)
    text = data.decode()
    for before, after in edits:
        if text.count(before) != 1: raise SystemExit("ambiguous anchor: "+name+" "+before)
        text = text.replace(before, after)
    output[path] = text
if "--apply" in sys.argv:
    for path, text in output.items(): path.write_text(text)
    print("applied", len(output), "source owners")
else:
    print("verified", len(output), "exact source preimages and all anchors; no edits")
