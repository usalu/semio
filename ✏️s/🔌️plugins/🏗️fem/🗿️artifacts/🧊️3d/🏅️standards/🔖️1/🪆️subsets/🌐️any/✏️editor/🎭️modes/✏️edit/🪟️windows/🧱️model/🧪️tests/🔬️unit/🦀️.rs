use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model::*;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::gumball::fem3d_selection_json;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::Fem3dInteractionSnapshot;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_NODE;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_INTERACTION_DOMAIN;
use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_scene_parts;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model::config::Fem3dModelWindowConfig;
use crate::context::fem3d_app;
use crate::context::render as render_body;

#[semio_framework_async_macros::async_test]
async fn renders_fem3d_model_scene() {
    let mut app = fem3d_app();
    let json = render_body(&mut app, FEM3D_BODY_MODEL);
    assert!(json.contains("world-3d"));
}

#[semio_framework_async_macros::async_test]
async fn model_scene_renders_solid_mesh_and_oriented_member_instances_3d() {
    let mut app = fem3d_app();
    crate::context::dispatch(&mut app, semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand::SetActiveExample(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_fem_3d_io::examples::demo::ID.into() })).await;
    let snapshot = app.snapshot().expect("snapshot");
    let node = render(&snapshot, &semio_s_artifact_fem_3d_scene::viewport::INITIAL, semio_plugin::Locale::En).expect("fixture surface admission");
    let scene: semio_ui_scene::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assemble world scene");
    assert!(scene.meshes_json.contains("solid-sol1"), "expected a solid mesh for the example fixture: {}", scene.meshes_json);
    assert!(scene.instances_json.contains(":e1\",\"interactionGranularityId\":\"element\",\"meshId\":\"box\""), "expected a single oriented box instance per member keyed by the member id: {}", scene.instances_json);
    assert!(scene.instances_json.contains("\"interactionGranularityId\":\"element\""), "every member instance names its granularity: {}", scene.instances_json);
    assert!(scene.instances_json.contains(":s_00\",\"interactionGranularityId\":\"support\",\"meshId\":\"cone\""), "expected a support cone keyed by the support id: {}", scene.instances_json);
    assert!(scene.instances_json.contains(":live2:l2\"}"), "expected the nodal load arrow glyphs to redirect onto their load: {}", scene.instances_json);
    assert!(!scene.instances_json.contains("\"sphere\""), "sphere markers should be gone: {}", scene.instances_json);
    assert_eq!(scene.domain_id.as_deref(), Some(FEM3D_INTERACTION_DOMAIN), "the model window binds the fem3d interaction domain");
}

/// 🧭️ With the transform utility armed and a node selected, the selection record arms the host
/// gumball at the node with live dispatch; without a selection it stays inactive.
#[test]
fn transform_utility_arms_the_gumball_over_the_selection() {
    let doc = crate::context::Retiring::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("bundled demo loads"));
    let window = Fem3dModelWindowConfig::default();
    let armed = model_scene(&doc, &window, &Fem3dInteractionSnapshot::selecting([semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n20_l1").unwrap()]), true, semio_plugin::Locale::En).unwrap();
    let record: semio_framework_pack_json::Value = semio_framework_pack_json::parse(&armed.selection_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("selection json");
    assert_eq!(record.get("gumballActive").and_then(semio_framework_pack_json::Value::as_bool), Some(true));
    assert_eq!(record.get("gumballLiveDispatch").and_then(semio_framework_pack_json::Value::as_bool), Some(false));
    assert_eq!(record.get("transformMode").and_then(semio_framework_pack_json::Value::as_str), Some("transform"));
    let pivot: Vec<f64> = record.get("gumballTarget").and_then(semio_framework_pack_json::Value::as_array).expect("pivot").iter().filter_map(semio_framework_pack_json::Value::as_f64).collect();
    assert_eq!(pivot, vec![8.0, 0.0, 2.8]);
    let idle = model_scene(&doc, &window, &Fem3dInteractionSnapshot::default(), true, semio_plugin::Locale::En).unwrap();
    let record: semio_framework_pack_json::Value = semio_framework_pack_json::parse(&idle.selection_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("selection json");
    assert_eq!(record.get("gumballActive").and_then(semio_framework_pack_json::Value::as_bool), Some(false));
    let plain = model_scene(&doc, &window, &Fem3dInteractionSnapshot::selecting([semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n20_l1").unwrap()]), false, semio_plugin::Locale::En).unwrap();
    let record: semio_framework_pack_json::Value = semio_framework_pack_json::parse(&plain.selection_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("selection json");
    assert!(record.get("transformMode").is_none(), "no gumball descriptor without the transform utility");
    assert_eq!(record.get("ids").and_then(semio_framework_pack_json::Value::as_array).map(Vec::len), Some(1));
}

/// 🫧️ A selection command publishes no scene packet: the spine of the model scene is byte-identical before and after a pick, the only lane that differs is the overlay selection carrier, and its delta is a fraction of the structure lanes.
#[test]
fn a_selection_change_publishes_only_the_overlay_selection_lane() {
    use semio_ui_scene::SceneDoc;
    let doc = crate::context::Retiring::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("bundled demo loads"));
    let window = Fem3dModelWindowConfig::default();
    let before = model_scene(&doc, &window, &Fem3dInteractionSnapshot::default(), false, semio_plugin::Locale::En).unwrap();
    let picked = model_scene(&doc, &window, &Fem3dInteractionSnapshot::selecting([semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n20_l1").unwrap()]), false, semio_plugin::Locale::En).unwrap();
    let (before_spine, before_lanes) = before.split_lanes();
    let (picked_spine, picked_lanes) = picked.split_lanes();
    assert_eq!(before_spine.encode_pack().unwrap(), picked_spine.encode_pack().unwrap(), "no scene packet may be republished by a selection");
    let changed: Vec<&str> = before_lanes.iter().zip(&picked_lanes).filter(|(a, b)| a != b).map(|(a, _)| a.key).collect();
    assert_eq!(changed, vec![semio_ui_scene::World3dSceneLane::Selection.body_key()]);
    let delta: usize = picked_lanes.iter().filter(|lane| lane.key == semio_ui_scene::World3dSceneLane::Selection.body_key()).map(|lane| lane.payload.len()).sum();
    let structure: usize = picked_lanes.iter().filter(|lane| lane.key != semio_ui_scene::World3dSceneLane::Selection.body_key()).map(|lane| lane.payload.len()).sum();
    assert!(delta < 1024 && delta * 10 < structure, "the selection delta ({delta} B) stays bounded and small against the structure ({structure} B)");
}
