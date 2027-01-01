use crate::editor::shooting::modes::edit::windows::scene::options;
use semio_framework_pack_json::json;
use semio_framework_pack_json::{parse, Value};
use semio_plugin::SurfaceKind;
#[allow(unused_imports)]
use crate::editor::shooting::config::ShootingConfig;
#[allow(unused_imports)]
use crate::editor::shooting::terminology::ShootingLabels;
#[allow(unused_imports)]
use crate::is_transparent_shooting_background;
#[allow(unused_imports)]
use crate::{shooting_asset_scale, ShootingAsset, ShootingShot, ShootingSnapshot};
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
use semio_plugin::WindowEngagement;
#[allow(unused_imports)]
use semio_plugin::WindowEngagementInput;
#[allow(unused_imports)]
use semio_plugin::WindowEngagementPossible;
#[allow(unused_imports)]
use semio_plugin::WindowEngagementStatus;
#[allow(unused_imports)]
use semio_plugin::WindowKindDefinition;
#[allow(unused_imports)]
use semio_plugin::WindowMeasure;
#[allow(unused_imports)]
use semio_plugin::WindowOptions;
#[allow(unused_imports)]
use semio_plugin::World3dScene;
#[allow(unused_imports)]
use semio_plugin::WorldSunConfig;
#[allow(unused_imports)]
use std::collections::HashSet;
use crate::editor::shooting::modes::edit::windows::scene::*;
use crate::editor::shooting::transient::ShootingTransient;
use crate::editor::shooting::unit_tests::context::{scene_window_measures, shooting_app};

#[semio_framework_async_macros::async_test]
async fn renders_world_model_scene() {
    let mut app = shooting_app().await;
    let scene = crate::editor::shooting::unit_tests::context::world_scene(&mut app).await;
    let environment: Value = parse(scene.environment_json.as_deref().unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(environment["sun"]["azimuth"], json!(45.0));
    assert_eq!(environment["material"]["roughness"], json!(1.0));
    let frame: Value = parse(scene.frame_json.as_deref().unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(frame["width"], json!(256));
    assert_eq!(frame["shape"], json!("rectangle"));
    let fit: Value = parse(scene.fit_json.as_deref().unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(fit["enabled"], json!(true));
    assert_eq!((scene.domain_id.as_deref(), scene.domain_granularity_id.as_deref()), (Some("assets"), Some("asset")));
    let camera: Value = parse(&scene.camera_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(camera["zoom"], json!(1.0));
    assert_eq!(camera["projection"], json!({ "mode": { "kind": "threePoint", "fov": camera["fov"] }, "orientation": { "type": "free" } }));
    assert_eq!(camera["projectionFrame"], json!("preserveCamera"));
}

#[semio_framework_async_macros::async_test]
async fn model_scene_uses_asset_mesh_urls() {
    let mut app = shooting_app().await;
    let scene = crate::editor::shooting::unit_tests::context::world_scene(&mut app).await;
    assert!(scene.meshes_json.contains("mesh:🧊️base"));
    assert!(scene.meshes_json.contains("/mesh/🧊️base.glb"));
}

#[semio_framework_async_macros::async_test]
async fn window_measures_surface_the_scene_options_and_camera_views() {
    let mut app = shooting_app().await;
    let measures = scene_window_measures(&mut app).await;
    assert_eq!(measures.len(), 9);
}

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_world_3d_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, SHOOTING_PLAY_BODY_SCENE);
    assert!(matches!(definition.surface_kind, SurfaceKind::World3d));
    assert!(definition.options.measures.is_empty(), "measures are config-derived per frame, never frozen into the manifest");
}

#[test]
fn inline_mesh_identity_uses_stable_asset_id() {
    let asset = ShootingAsset { id: "asset-7".into(), name: "inline".into(), url: format!("data:model/gltf-binary;base64,{}", "QUJD".repeat(1000)), format: "glb".into(), origin: [0.0; 3], orientation: None, scale: None };
    assert_eq!(crate::standards::v1::subsets::any::io::text::snapshot::shooting_asset_mesh_id(&asset), "mesh:shooting:asset-7");
}

#[test]
fn the_scene_shows_the_active_asset_and_a_picked_group_with_it() {
    let asset = |id: &str| ShootingAsset { id: id.into(), name: id.into(), url: String::new(), format: "glb".into(), origin: [0.0; 3], orientation: None, scale: None };
    let snapshot = ShootingSnapshot { assets: vec![asset("a"), asset("b"), asset("c")], active_asset_id: "b".into(), ..Default::default() };
    let shown = |selected: &[&str]| shown_assets(&snapshot, &selected.iter().map(|id| id.to_string()).collect::<Vec<_>>()).into_iter().map(|asset| asset.id.clone()).collect::<Vec<_>>();
    assert_eq!(shown(&[]), ["b"]);
    assert_eq!(shown(&["a"]), ["a", "b"]);
    assert_eq!(shown(&["a", "c"]), ["a", "b", "c"]);
}

#[test]
fn scene_meshes_follow_the_visible_assets() {
    let cases: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎭️modes/✏️edit/🪟️windows/🎥️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let assets = cases["assets"].as_array().unwrap().iter().map(|entry| ShootingAsset {
        id: entry["id"].as_str().unwrap().into(), name: String::new(), url: entry["url"].as_str().unwrap().into(), format: "glb".into(), origin: [0.0; 3], orientation: None, scale: None,
    }).collect();
    let snapshot = ShootingSnapshot { assets, active_asset_id: "a".into(), ..Default::default() };
    for case in cases["cases"].as_array().unwrap() {
        let selected = case["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let meshes: serde_json::Value = serde_json::from_str(&super::world_meshes_json(&snapshot, &selected, &ShootingTransient::default())).unwrap();
        let urls = meshes.as_array().unwrap().iter().filter_map(|mesh| mesh["url"].as_str()).collect::<Vec<_>>();
        let expected = case["urls"].as_array().unwrap().iter().map(|url| url.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(urls, expected);
    }
}

/// 🎯️ Handles need picked assets and a transform utility, sit at the centre of the picked models, and the payload answers
/// with the picked ids, so that a cleared selection reaches the host.
#[test]
fn transform_handles_follow_the_picked_models() {
    let asset = |id: &str, x: f64| ShootingAsset { id: id.into(), name: id.into(), url: format!("{id}.glb"), format: "glb".into(), origin: [x, 2.0, 0.0], orientation: None, scale: None };
    let snapshot = ShootingSnapshot { assets: vec![asset("a", 0.0), asset("b", 4.0)], ..Default::default() };
    let picked = ["a".to_string(), "b".to_string()];
    let read = ShootingTransient::default().with_report(&crate::editor::shooting::transient::layers_token("a.glb"), &[], false, &[0.0, 0.0, 400.0, 2.0, 2.0, 420.0]);
    let shown = |utility: &str, selected: &[String]| parse(&world_selection_json(&snapshot, utility, selected, &read.models), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(crate::editor::shooting::ui_helpers_and_io::gumball_pivot(&snapshot, &picked, &[]), Some([2.0, 2.0, 0.0]));
    assert_eq!(crate::editor::shooting::ui_helpers_and_io::gumball_pivot(&snapshot, &picked[..1], &read.models), Some([1.0, 3.0, 410.0]));
    assert_eq!((shown("move", &picked)["gumballActive"].clone(), shown("move", &[])["gumballActive"].clone(), shown("", &picked)["gumballActive"].clone()), (json!(true), json!(false), json!(false)));
    assert_eq!((shown("move", &picked)["ids"].clone(), shown("move", &[])["ids"].clone()), (json!(["a", "b"]), json!([])));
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
fn cutter_contributors_remain_pickable_and_use_the_world_highlight_style() {
    let cases: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎭️modes/✏️edit/🪟️windows/🎥️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let assets = cases["assets"].as_array().unwrap().iter().map(|entry| ShootingAsset {
        id: entry["id"].as_str().unwrap().into(), name: String::new(), url: entry["url"].as_str().unwrap().into(), format: "glb".into(), origin: [0.0; 3], orientation: None, scale: None,
    }).collect();
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    snapshot.assets = assets;
    snapshot.active_asset_id = "a".into();
    let shot_id = snapshot.active_shot_id.clone();
    for case in cases["sourceStyles"].as_array().unwrap() {
        let selected = case["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let sources = case["sources"].as_array().unwrap().iter().map(|entry| crate::ShootingShotSource {
            asset_id: entry["id"].as_str().unwrap().into(), role: (entry["role"] == "cutter").then(|| "cutter".into()), opacity: entry["opacity"].as_f64(),
        }).collect();
        snapshot.shots.iter_mut().find(|shot| shot.id == shot_id).unwrap().sources = Some(sources);
        let instances: serde_json::Value = serde_json::from_str(&super::world_instances_json(&snapshot, &selected)).unwrap();
        let shot = snapshot.shots.iter().find(|shot| shot.id == shot_id).unwrap();
        let contributors = crate::standards::v1::subsets::any::io::text::snapshot::shooting_shot_assets(&snapshot, shot).unwrap();
        for (instance, contributor) in instances.as_array().unwrap().iter().zip(contributors.iter()) {
            assert_eq!(instance["id"], contributor.asset.id.as_str());
            if let Some(opacity) = contributor.opacity { assert_eq!(instance["opacity"], opacity); }
        }
        let highlighted = instances.as_array().unwrap().iter().filter(|instance| instance["highlighted"] == true).map(|instance| instance["id"].as_str().unwrap()).collect::<Vec<_>>();
        let expected = case["highlighted"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(highlighted, expected);
        for instance in instances.as_array().unwrap() {
            let id = instance["id"].as_str().unwrap();
            assert_eq!(instance["opacity"], case["opacities"][id]);
        }
        assert!(instances.as_array().unwrap().iter().all(|instance| instance["disabled"] != true && instance["provisional"] != true));
        let selection: serde_json::Value = serde_json::from_str(&world_selection_json(&snapshot, "move", &selected, &[])).unwrap();
        assert_eq!(selection["ids"], json!(selected));
    }
}


#[test]
fn changing_contributors_refits_the_scene_but_opacity_keeps_the_view() {
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let cfg = ShootingConfig::default();
    let active = snapshot.active_asset_id.clone();
    let shot_id = snapshot.active_shot_id.clone();
    let original = framing_revision(&snapshot, &cfg);
    let shot = snapshot.shots.iter_mut().find(|shot| shot.id == shot_id).unwrap();
    shot.sources = Some(vec![crate::ShootingShotSource { asset_id: active, role: None, opacity: None }]);
    let explicit = framing_revision(&snapshot, &cfg);
    assert_ne!(original, explicit);
    snapshot.shots.iter_mut().find(|shot| shot.id == shot_id).unwrap().sources.as_mut().unwrap()[0].opacity = Some(0.5);
    assert_eq!(explicit, framing_revision(&snapshot, &cfg));
    snapshot.shots.iter_mut().find(|shot| shot.id == shot_id).unwrap().sources = Some(vec![]);
    assert_ne!(explicit, framing_revision(&snapshot, &cfg));
}

#[test]
fn explicit_sources_control_scene_instances_and_meshes() {
    let cases: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎭️modes/✏️edit/🪟️windows/🎥️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    snapshot.assets = cases["assets"].as_array().unwrap().iter().map(|entry| ShootingAsset {
        id: entry["id"].as_str().unwrap().into(), name: String::new(), url: entry["url"].as_str().unwrap().into(), format: "glb".into(), origin: [0.0; 3], orientation: None, scale: None,
    }).collect();
    snapshot.active_asset_id = "a".into();
    let shot_id = snapshot.active_shot_id.clone();
    for case in cases["sourceVisibility"].as_array().unwrap() {
        let selected = case["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        snapshot.shots.iter_mut().find(|shot| shot.id == shot_id).unwrap().sources = Some(case["sources"].as_array().unwrap().iter().map(|id| crate::ShootingShotSource { asset_id: id.as_str().unwrap().into(), role: None, opacity: None }).collect());
        let instances: serde_json::Value = serde_json::from_str(&world_instances_json(&snapshot, &selected)).unwrap();
        let ids = instances.as_array().unwrap().iter().map(|instance| instance["id"].as_str().unwrap()).collect::<Vec<_>>();
        let expected_ids = case["ids"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(ids, expected_ids);
        let shot = snapshot.shots.iter().find(|shot| shot.id == shot_id).unwrap();
        let drawing_ids = crate::standards::v1::subsets::any::io::text::snapshot::shooting_shot_assets(&snapshot, shot).unwrap().iter().map(|model| model.asset.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids, drawing_ids);
        let meshes: serde_json::Value = serde_json::from_str(&world_meshes_json(&snapshot, &selected, &ShootingTransient::default())).unwrap();
        let urls = meshes.as_array().unwrap().iter().filter_map(|mesh| mesh["url"].as_str()).collect::<Vec<_>>();
        let expected_urls = case["urls"].as_array().unwrap().iter().map(|url| url.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(urls, expected_urls);
        if case["sources"].as_array().unwrap().is_empty() {
            let labels = &ShootingLabels::NATIVE_EN;
            assert_eq!(window_measures(&snapshot, true, labels).len(), 9);
            assert!(engagement(&snapshot, labels).session_active.unwrap());
            let selection: serde_json::Value = serde_json::from_str(&world_selection_json(&snapshot, "move", &selected, &[])).unwrap();
            assert_eq!(selection["ids"], json!(selected));
        }
    }
}
