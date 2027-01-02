use super::*;
use crate::model::{EntityId, SurfaceClass};
use crate::gestures::building::{Building, Refusal as GestureRefusal};
use crate::gestures::session::{preview, snap_footprint, Tool, DRAW_ZONE_UTILITY};
use crate::transient::EnergyModelWindowTransient;
use serde_json::Value;

struct Fixture {
    surfaces: Vec<(u32, u32, Vec<[f64; 3]>)>,
    windows: Vec<(u32, u32, Vec<[f64; 3]>)>,
    doors: Vec<(u32, u32, Vec<[f64; 3]>)>,
    shading: Vec<(u32, Vec<[f64; 3]>)>,
    zones: Vec<u32>,
}

fn source() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/👁️zone-visibility/🔣️.json")).expect("fixture")
}

fn ids(value: &Value) -> Vec<u32> {
    value.as_array().expect("array").iter().map(|id| id.as_u64().expect("id") as u32).collect()
}

fn number(value: &Value, key: &str) -> u32 {
    value[key].as_u64().expect("id") as u32
}

fn ring(value: &Value) -> Vec<[f64; 3]> {
    value["vertices"].as_array().expect("ring").iter().map(|point| std::array::from_fn(|axis| point[axis].as_f64().expect("coordinate"))).collect()
}

fn fixture(source: &Value) -> Fixture {
    let rows = |key: &str| source["model"][key].as_array().expect("rows").clone();
    Fixture {
        surfaces: rows("surfaces").iter().map(|row| (number(row, "id"), number(row, "zone"), ring(row))).collect(),
        windows: rows("windows").iter().map(|row| (number(row, "id"), number(row, "surface"), ring(row))).collect(),
        doors: Vec::new(),
        shading: rows("shading").iter().map(|row| (number(row, "id"), ring(row))).collect(),
        zones: ids(&source["model"]["zones"]),
    }
}

impl EnergySceneModel for Fixture {
    fn name(&self) -> &str {
        "fixture"
    }
    fn surfaces(&self) -> impl Iterator<Item = EnergySceneSurface<'_>> {
        self.surfaces.iter().map(|(id, zone, ring)| EnergySceneSurface { id: EntityId(*id), zone_id: EntityId(*zone), name: "surface", class: SurfaceClass::ExteriorWall, vertices_m: ring })
    }
    fn fenestrations(&self) -> impl Iterator<Item = EnergySceneWindow<'_>> {
        self.windows.iter().map(|(id, surface, ring)| EnergySceneWindow { id: EntityId(*id), surface_id: EntityId(*surface), name: "window", area_m2: 1.0, height_m: 1.0, sill_height_m: 1.0, overhang_depth_m: 0.0, overhang_offset_m: 0.0, fin_depth_m: 0.0, fin_offset_m: 0.0, vertices_m: ring })
    }
    fn doors(&self) -> impl Iterator<Item = EnergySceneDoor<'_>> { self.doors.iter().map(|(id, surface, ring)| EnergySceneDoor { id: EntityId(*id), surface_id: EntityId(*surface), name: "door", area_m2: 2.0, height_m: 2.0, sill_height_m: 0.0, vertices_m: ring }) }
    fn shading_surfaces(&self) -> impl Iterator<Item = EnergySceneShading<'_>> {
        self.shading.iter().map(|(id, ring)| EnergySceneShading { id: EntityId(*id), name: "shading", vertices_m: ring })
    }
    fn zones(&self) -> impl Iterator<Item = EnergySceneZone<'_>> {
        self.zones.iter().map(|id| EnergySceneZone { id: EntityId(*id), name: "zone" })
    }
}

fn verb(name: &str) -> Verb {
    Verb::of(name).expect("verb")
}

#[test]
fn every_case_of_the_fixture_holds() {
    let source = source();
    let model = fixture(&source);
    for case in source["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let selected = selected_zones(&model, &ids(&case["selection"]));
        let hidden = ids(&case["hidden"]);
        match hidden_after(verb(case["verb"].as_str().expect("verb")), &model.zones, &selected, &hidden) {
            Err(refused) => assert_eq!(Some(refused.code()), case["expect"]["refusal"].as_str(), "{name}"),
            Ok(next) => {
                assert_eq!(next, ids(&case["expect"]["hidden"]), "{name}");
                let visible = Visible::new(&model, &next);
                let scene = visible.scene(&EnergySceneStyle::default(), Some(("model", "surface")));
                let whole = crate::scene::energy_model_scene(&model, &EnergySceneStyle::default(), Some(("model", "surface")));
                assert_eq!(scene.camera_json, whole.camera_json, "{name}");
                assert_eq!(scene.fit_json, whole.fit_json, "{name}");
                assert_eq!(scene.selection_json, whole.selection_json, "{name}");
                let instances: Value = serde_json::from_str(&scene.instances_json).expect("instances");
                let mut drawn: Vec<u32> = instances.as_array().expect("instances").iter().map(|row| row["id"].as_str().expect("id").parse().expect("number")).collect();
                drawn.sort_unstable();
                assert_eq!(drawn, ids(&case["expect"]["drawn"]), "{name}");
                assert_eq!(visible.selection(&ids(&case["selection"])), ids(&case["expect"]["grabbable"]), "{name}");
                for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
                    assert_eq!(visible.notice(locale).as_deref(), case["expect"]["notice"][key].as_str(), "{name}");
                }
            }
        }
    }
}

#[test]
fn the_caption_joins_the_results_and_the_notice() {
    let model = fixture(&source());
    let nothing = Visible::new(&model, &[]);
    let one = Visible::new(&model, &[model.zones[0]]);
    assert_eq!(nothing.caption(None, Locale::En), None);
    assert_eq!(nothing.caption(Some("Heating"), Locale::En).as_deref(), Some("Heating"));
    assert_eq!(one.caption(None, Locale::De), one.notice(Locale::De));
    assert!(one.caption(Some("Heating"), Locale::En).expect("caption").starts_with("Heating · 1 zone hidden"));
}

#[test]
fn isolating_more_zones_than_the_bound_is_refused() {
    let zones: Vec<u32> = (1..=MAXIMUM_HIDDEN_ZONES as u32 + 2).collect();
    assert_eq!(hidden_after(Verb::Isolate, &zones, &[1], &[]), Err(Refusal::TooManyZones));
    assert_eq!(hidden_after(Verb::Isolate, &zones, &[1, 2], &[]).map(|next| next.len()), Ok(MAXIMUM_HIDDEN_ZONES));
}

#[test]
fn every_verb_has_one_free_key() {
    assert_eq!(KEYBINDINGS.iter().map(|(_, action)| *action).collect::<Vec<_>>(), Verb::ALL.map(Verb::action_id));
    assert_eq!(action_definitions().len(), Verb::ALL.len());
}

#[test]
fn drawing_snaps_only_to_visible_zones() {
    let source = source();
    let model = fixture(&source);
    for case in source["snaps"].as_array().expect("snaps") {
        let name = case["name"].as_str().expect("name");
        let number = |value: &Value| value.as_f64().expect("number");
        let mut building = Building::of(&model);
        building.concealed = ids(&case["hidden"]);
        let at = snap_footprint(&building, [number(&case["at"][0]), number(&case["at"][1])], number(&case["base"]), None, number(&case["reach"]));
        for axis in 0..2 {
            assert!((at[axis] - number(&case["expect"][axis])).abs() < 1e-9, "{name}: {at:?}");
        }
    }
}

#[test]
fn the_preview_of_a_footprint_sees_hidden_zones() {
    let source = source();
    let model = fixture(&source);
    for case in source["overlaps"].as_array().expect("overlaps") {
        let name = case["name"].as_str().expect("name");
        let number = |value: &Value| value.as_f64().expect("number");
        let base = number(&case["base"]);
        let corner = |key: &str| vec![number(&case[key][0]), number(&case[key][1]), base];
        let mut building = Building::of(&model);
        building.concealed = ids(&case["hidden"]);
        let state = EnergyModelWindowTransient { tool: DRAW_ZONE_UTILITY.into(), points: corner("from"), cursor: corner("to"), held: true, height: number(&case["height"]), base, ..Default::default() };
        let shown = preview(&state, &building, Tool::DrawZone, &[], Locale::En);
        assert_eq!(shown.refusal.map(GestureRefusal::code), case["expect"]["refusal"].as_str(), "{name}");
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            assert_eq!(shown.refusal.map(|refusal| refusal.message(locale)), case["expect"]["message"][key].as_str(), "{name}");
        }
    }
}


#[test]
fn door_selection_and_zone_visibility_follow_host() {
    let mut model = fixture(&source());
    let (host, zone, _) = model.surfaces[0].clone();
    model.doors.push((9000, host, vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 2.0], [0.0, 0.0, 2.0]]));
    assert_eq!(selected_zones_for_targets(&model, &[String::from("d9000")]), vec![zone]);
    let visible = Visible::new(&model, &[zone]);
    assert!(visible.doors().next().is_none());
    assert_eq!(visible.selection(&[9000]), vec![9000]);
}

#[test]
fn hidden_geometry_never_reaches_result_paint() {
    use crate::scene::EnergySceneColors;
    use std::cell::RefCell;
    struct Paints(RefCell<Vec<u32>>);
    impl EnergySceneColors for Paints {
        fn color(&self, id: u32) -> Option<[f64; 3]> {
            self.0.borrow_mut().push(id);
            None
        }
    }

    let model = fixture(&source());
    let hidden = model.zones[0];
    let visible = Visible::new(&model, &[hidden]);
    let overlay = Paints(RefCell::new(Vec::new()));
    let style = EnergySceneStyle { overlay: Some(&overlay), ..EnergySceneStyle::default() };
    let _ = visible.scene(&style, None);
    let painted = overlay.0.into_inner();
    assert!(!painted.is_empty());
    assert!(painted.iter().all(|id| !visible.concealed.contains(id)));
}
