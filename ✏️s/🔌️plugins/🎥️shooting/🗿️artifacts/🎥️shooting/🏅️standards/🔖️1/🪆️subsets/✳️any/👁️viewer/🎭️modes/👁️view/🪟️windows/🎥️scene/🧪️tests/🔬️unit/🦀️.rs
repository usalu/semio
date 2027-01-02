use semio_plugin::SurfaceKind;
use semio_plugin::World3dScene;
#[allow(unused_imports)]
use crate::{active_shot, is_transparent_shooting_background};
#[allow(unused_imports)]
use crate::{shooting_asset_scale, ShootingAsset, ShootingCamera, ShootingShot, ShootingSnapshot};
#[allow(unused_imports)]
use semio_framework_pack_json::json;
#[allow(unused_imports)]
use semio_framework_pack_json::Value;
#[allow(unused_imports)]
use semio_plugin::world3d_mesh_id_from_url;
#[allow(unused_imports)]
use semio_plugin::world3d_meshes_json_from_kinds_and_urls;
#[allow(unused_imports)]
use semio_plugin::world3d_scene;
#[allow(unused_imports)]
use semio_plugin::world3d_selection_json;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::WindowKindDefinition;
#[allow(unused_imports)]
use semio_plugin::WindowOptions;
#[allow(unused_imports)]
use semio_plugin::WorldSunConfig;
#[allow(unused_imports)]
use std::collections::HashSet;
use crate::viewer::shooting::modes::view::windows::scene::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_world_3d_surface_and_body_key() {
    let def = definition();
    assert_eq!(def.body_key, BODY_KEY);
    assert!(matches!(def.surface_kind, SurfaceKind::World3d));
}

#[semio_framework_async_macros::async_test]
async fn render_frames_the_active_model_of_the_default_document() {
    let snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let node = render(&snapshot, active_shot(&snapshot), semio_plugin::Locale::En).expect("viewer scene");
    let scene: World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assembled scene");
    assert!(scene.meshes_json.contains("/mesh/🧊️base.glb"));
    let fit: Value = semio_framework_pack_json::parse(scene.fit_json.as_deref().expect("a viewer frames its model"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fit json");
    assert_eq!(fit.get("enabled").and_then(Value::as_bool), Some(true));
    assert_eq!(fit.get("revision").and_then(Value::as_u64), Some(u64::from(crate::standards::v1::subsets::any::io::text::snapshot::shooting_model_framing_revision(&snapshot))));
    assert!(scene.camera_json.contains("preserveCamera"));
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("retire viewer scene");
}

#[test]
fn section_cap_carries_authored_fill() {
    let snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let mut shot = crate::active_shot(&snapshot).unwrap().clone();
    for (fill, expected) in [("#E02040", "#E02040"), ("#1aF", "#11aaFF")] {
        shot.section = Some(crate::ShootingSection { origin: [0.0; 3], normal: [0.0, 1.0, 0.0], hatch: "solid".into(), fill: Some(fill.into()) });
        let cap = section_options(&shot).unwrap().section.unwrap().cap.unwrap();
        assert_eq!(cap.color.unwrap().as_str(), expected);
    }
    shot.section.as_mut().unwrap().fill = None;
    assert!(section_options(&shot).unwrap().section.unwrap().cap.unwrap().color.is_none());
}


#[test]
fn viewer_shows_ordered_shot_sources_and_marks_cutters() {
    let cases: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🎥️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let asset = |id: &str| ShootingAsset { id: id.into(), name: id.into(), url: format!("{id}.glb"), format: "glb".into(), origin: [0.0; 3], orientation: None, scale: None };
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    snapshot.assets = vec![asset("a"), asset("b")];
    snapshot.active_asset_id = "a".into();
    for case in cases["cases"].as_array().unwrap() {
        let mut shot = active_shot(&snapshot).unwrap().clone();
        shot.sources = case["sources"].as_array().map(|sources| sources.iter().map(|entry| crate::ShootingShotSource {
            asset_id: entry["id"].as_str().unwrap().into(), role: (entry["role"] == "cutter").then(|| "cutter".into()), opacity: entry["opacity"].as_f64(),
        }).collect());
        let node = render(&snapshot, Some(&shot), semio_plugin::Locale::En).expect("viewer scene");
        let scene: World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assembled scene");
        let instances: serde_json::Value = serde_json::from_str(&scene.instances_json).unwrap();
        let actual = instances.as_array().unwrap().iter().map(|instance| instance["id"].as_str().unwrap()).collect::<Vec<_>>();
        let expected = case["expected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>();
        let highlighted = instances.as_array().unwrap().iter().filter(|instance| instance["highlighted"] == true).map(|instance| instance["id"].as_str().unwrap()).collect::<Vec<_>>();
        let expected_highlight = case["highlighted"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(actual, expected);
        assert_eq!(highlighted, expected_highlight);
        let opacity = instances.as_array().unwrap().iter().map(|instance| instance["opacity"].as_f64().unwrap()).collect::<Vec<_>>();
        let expected_opacity = case["opacities"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect::<Vec<_>>();
        assert_eq!(opacity, expected_opacity);
        let meshes: serde_json::Value = serde_json::from_str(&scene.meshes_json).unwrap();
        assert_eq!(meshes.as_array().unwrap().len(), expected.len() + 1);
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("retire viewer scene");
    }
}
