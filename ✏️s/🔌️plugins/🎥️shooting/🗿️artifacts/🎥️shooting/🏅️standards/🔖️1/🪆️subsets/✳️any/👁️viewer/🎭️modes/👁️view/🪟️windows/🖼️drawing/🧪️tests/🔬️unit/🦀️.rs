use crate::viewer::shooting::modes::view::windows::drawing::*;
use semio_plugin::{IconRenderScene, SurfaceKind, WindowMeasure};
use serde_json::Value;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn document(fixture: &Value) -> crate::ShootingSnapshot {
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let mut second = snapshot.shots[0].clone();
    second.id = fixture["shots"][1].as_str().unwrap().into();
    second.label = "Second".into();
    snapshot.shots[0].id = fixture["shots"][0].as_str().unwrap().into();
    snapshot.shots.push(second);
    snapshot.active_shot_id = fixture["active"].as_str().unwrap().into();
    snapshot
}

#[test]
fn the_chooser_shows_the_chosen_shot_and_presses_its_toggle() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let snapshot = document(&fixture);
    for case in fixture["cases"].as_array().unwrap() {
        let chosen: Vec<String> = case["chosen"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect();
        let shown = case["shown"].as_str().unwrap();
        assert_eq!(chosen_shot(&snapshot, &chosen).map(|shot| shot.id.as_str()), Some(shown), "{}", case["id"]);
        let measures = window_measures(&snapshot, &chosen, "viewer", semio_plugin::Locale::De);
        let [WindowMeasure::Group { label, children, .. }] = measures.as_slice() else { panic!("one shot group") };
        assert_eq!(label, "Aufnahme");
        let pressed: Vec<&str> = children.iter().filter_map(|child| match child { WindowMeasure::Toggle { id, pressed: true, .. } => Some(id.as_str()), _ => None }).collect();
        assert_eq!(pressed, [format!("shooting.view.shot.{shown}")], "{}", case["id"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn render_asks_for_the_drawing_of_the_active_asset() {
    let snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let node = render(&snapshot, &[], semio_plugin::Locale::En).expect("viewer drawing");
    let scene: IconRenderScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assembled drawing");
    let request: Value = serde_json::from_str(&scene.request_json).unwrap();
    assert_eq!(request["assetUrl"], serde_json::json!("/mesh/🧊️base.glb"));
    assert!(scene.footer.is_some());
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("retire viewer drawing");
}

#[test]
fn definition_declares_the_drawing_surface() {
    let definition = definition();
    assert_eq!(definition.body_key, BODY_KEY);
    assert!(matches!(definition.surface_kind, SurfaceKind::IconRender));
}
