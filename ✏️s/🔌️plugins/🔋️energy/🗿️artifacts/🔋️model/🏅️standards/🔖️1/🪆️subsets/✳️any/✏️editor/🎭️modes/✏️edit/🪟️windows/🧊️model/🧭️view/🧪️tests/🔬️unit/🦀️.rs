//! 🧪️ The view poses, window targets and view transitions against the language-agnostic fixtures.

use super::*;
use crate::model::{EntityId, SurfaceClass};
use crate::scene::{EnergySceneShading, EnergySceneSurface, EnergySceneWindow, EnergySceneZone};
use semio_ui_locale::{Locale, Terminology};
use serde_json::Value;

type Rings = Vec<Vec<[f64; 3]>>;

/// 🧱️ The geometry of one fixture case.
struct Geometry {
    surfaces: Rings,
    fenestrations: Rings,
    shading: Rings,
}

impl Geometry {
    fn of(case: &Value) -> Self {
        let rings = |key: &str| serde_json::from_value::<Rings>(case[key].clone()).expect("rings of points");
        Self { surfaces: rings("surfaces"), fenestrations: rings("fenestrations"), shading: rings("shading") }
    }
}

impl EnergySceneModel for Geometry {
    fn name(&self) -> &str {
        "fixture"
    }
    fn surfaces(&self) -> impl Iterator<Item = EnergySceneSurface<'_>> {
        self.surfaces.iter().map(|ring| EnergySceneSurface { id: EntityId(1), zone_id: EntityId(1), name: "surface", class: SurfaceClass::ExteriorWall, vertices_m: ring })
    }
    fn fenestrations(&self) -> impl Iterator<Item = EnergySceneWindow<'_>> {
        self.fenestrations.iter().map(|ring| EnergySceneWindow { id: EntityId(2), surface_id: EntityId(1), name: "window", area_m2: 1.0, height_m: 1.0, sill_height_m: 0.0, overhang_depth_m: 0.0, overhang_offset_m: 0.0, fin_depth_m: 0.0, fin_offset_m: 0.0, vertices_m: ring })
    }
    fn doors(&self) -> impl Iterator<Item = crate::scene::EnergySceneDoor<'_>> { std::iter::empty() }
    fn shading_surfaces(&self) -> impl Iterator<Item = EnergySceneShading<'_>> {
        self.shading.iter().map(|ring| EnergySceneShading { id: EntityId(3), name: "shading", vertices_m: ring })
    }
    fn zones(&self) -> impl Iterator<Item = EnergySceneZone<'_>> {
        std::iter::empty()
    }
}

fn plan_fixture() -> Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧭️plan-pose/🔣️.json")).expect("the plan pose fixture is json")
}

fn command_fixture() -> Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧭️view-commands/🔣️.json")).expect("the view command fixture is json")
}

fn assert_pose(pose: EnergyModelCameraPose, expected: &Value, tolerance: f64, name: &str) {
    let point = |key: &str| serde_json::from_value::<[f64; 3]>(expected[key].clone()).expect("a point");
    for (actual, expected) in pose.position.iter().chain(&pose.target).zip(point("position").iter().chain(&point("target"))) {
        assert!((actual - expected).abs() <= tolerance, "{name}: {actual} != {expected}");
    }
    assert_eq!(pose.zoom, expected["zoom"].as_f64().expect("zoom"), "{name}");
    assert!(pose.is_valid(), "{name}");
}

#[test]
fn plan_poses_match_the_fixture() {
    let fixture = plan_fixture();
    let tolerance = fixture["tolerance"].as_f64().expect("tolerance");
    for case in fixture["cases"].as_array().expect("cases") {
        assert_pose(plan_pose(&Geometry::of(case)), &case["expected"], tolerance, case["name"].as_str().expect("name"));
    }
}

#[test]
fn model_poses_match_the_fixture_and_the_default_scene_camera() {
    let fixture = command_fixture();
    let tolerance = fixture["tolerance"].as_f64().expect("tolerance");
    for case in fixture["poses"].as_array().expect("poses") {
        let geometry = Geometry::of(case);
        let pose = model_pose(&geometry);
        assert_pose(pose, &case["expected"], tolerance, case["name"].as_str().expect("name"));
        assert_eq!(pose.scene_camera_json(), crate::scene::energy_model_camera_json(&geometry));
    }
}

#[test]
fn view_commands_address_the_calling_focused_or_every_model_window() {
    for case in command_fixture()["targets"].as_array().expect("targets") {
        let view = ViewModel {
            window_id: case["windowId"].as_str().map(str::to_owned),
            focused_window_id: case["focusedWindowId"].as_str().map(str::to_owned),
            window_instances: case["windows"]
                .as_array()
                .expect("windows")
                .iter()
                .map(|window| semio_framework::ViewWindowInstance { id: window["id"].as_str().expect("id").into(), window_kind_id: window["kind"].as_str().expect("kind").into() })
                .collect(),
            ..ViewModel::new(Locale::En, Terminology::Native)
        };
        let expected: Vec<&str> = case["expected"].as_array().expect("expected").iter().map(|id| id.as_str().expect("id")).collect();
        assert_eq!(targets(&view), expected, "{}", case["name"]);
        match mutations(true, &Geometry::of(&plan_fixture()["cases"][1]), Some(&view)) {
            Ok(writes) => assert_eq!(writes.iter().map(WindowConfigMutation::window_id).collect::<Vec<_>>(), expected, "{}", case["name"]),
            Err(fault) => {
                assert!(expected.is_empty(), "{}", case["name"]);
                assert_eq!(fault.code.as_str(), "energy.model.3d.window-required");
            }
        }
    }
    assert!(mutations(false, &Geometry::of(&plan_fixture()["cases"][0]), None).is_err());
}

#[test]
fn a_window_goes_to_plan_and_back_to_the_pose_it_left() {
    let fixture = command_fixture();
    let tolerance = fixture["tolerance"].as_f64().expect("tolerance");
    let geometry = Geometry::of(&plan_fixture()["cases"][1]);
    let mut window = EnergyModelWindowConfig::default();
    for step in fixture["transitions"].as_array().expect("transitions") {
        let name = step["name"].as_str().expect("name");
        match step["action"].as_str().expect("action") {
            "set-camera" => window.camera = Some(serde_json::from_value(step["camera"].clone()).expect("a pose")),
            action => {
                let plan = action == VIEW_PLAN_ACTION_ID;
                let before = window.camera;
                let (camera, view) = ShowView { plan, preset: if plan { plan_pose(&geometry) } else { model_pose(&geometry) } }.applied(&window);
                assert_ne!(Some(camera), before, "{name}: every view command publishes a new camera");
                window.camera = Some(camera);
                window.view = view;
            }
        }
        assert_pose(window.camera.expect("a camera"), &step["expected"]["camera"], tolerance, name);
        assert_eq!(window.view.plan, step["expected"]["plan"].as_bool().expect("plan"), "{name}");
        let mut scene = crate::scene::energy_model_scene(&geometry, &crate::scene::EnergySceneStyle { selected_ids: &[], hovered_ids: &[], overlay: None }, None);
        apply(&mut scene, &window);
        let camera: Value = serde_json::from_str(&scene.camera_json).expect("camera json");
        assert_eq!(camera["projection"]["mode"]["kind"] == "orthographic", window.view.plan, "{name}");
        assert_eq!(camera["up"], if window.view.plan { serde_json::json!([0.0, 1.0, 0.0]) } else { serde_json::json!([0.0, 0.0, 1.0]) }, "{name}");
        assert_eq!(scene.fit_json.is_some(), step["expected"]["autoFit"].as_bool().expect("autoFit"), "{name}");
    }
}

#[test]
fn the_draw_window_tool_says_in_the_plan_how_to_go_on() {
    let labels = super::super::actions::command_definitions().into_iter().find(|command| command.id == crate::editor_commands::ADD_WINDOW_ACTION_ID).expect("the typed twin of the window tool").label;
    for case in command_fixture()["hints"].as_array().expect("hints") {
        let locale = if case["locale"] == "de" { Locale::De } else { Locale::En };
        let mut window = EnergyModelWindowConfig::default();
        window.view.plan = case["plan"].as_bool().expect("plan");
        let hint = plan_hint(Some(&window), Tool::of(case["utility"].as_str()), locale);
        assert_eq!(hint, case["expected"].as_str(), "{case}");
        assert!(hint.map_or(true, |hint| hint.contains(labels.resolve(Terminology::Native, locale))), "{case}");
    }
    assert_eq!(plan_hint(None, Tool::DrawWindow, Locale::En), None);
}

#[test]
fn view_commands_and_keys_match_the_fixtures_in_both_languages() {
    let definitions = command_definitions();
    let expected = command_fixture();
    let rows = expected["commands"].as_array().expect("commands");
    assert_eq!(definitions.len(), rows.len());
    for (definition, row) in definitions.iter().zip(rows) {
        assert_eq!(definition.id, row["action"].as_str().expect("action"));
        assert_eq!(definition.label.resolve(Terminology::Native, Locale::En), row["label"]["en"].as_str().expect("en"));
        assert_eq!(definition.label.resolve(Terminology::Native, Locale::De), row["label"]["de"].as_str().expect("de"));
        assert!(KEYBINDINGS.contains(&(row["keybinding"].as_str().expect("keys"), definition.id.as_str())));
    }
    assert_eq!(plan_fixture()["command"], rows[0]);
}
