use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::inferences::phase_visibility::ViewPhase;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::SurfaceKind;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_holding;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Preview, Shape};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_tests_5::render::world::{mesh_data, overview_orbit, world_bounds};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::ElementSolid;
#[allow(unused_imports)]
use semio_plugin::DslValue;
#[allow(unused_imports)]
use semio_plugin::InteractionRef;
#[allow(unused_imports)]
use semio_plugin::WindowKindDefinition;
#[allow(unused_imports)]
use semio_plugin::WindowOptions;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::BimWorldWindowConfig;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::{scene, config, section_options, visible_solids, framing_camera, INITIAL_CAMERA, definition, WINDOW_KIND_ID, BODY_KEY, view_phase};
use protocol::Inference;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{shown_under, Shown};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::{scene_cached, scene_over, MeshCache, MeshCensus};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::empty_world;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::shows;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::looks_at;
use serde_json::Value;

fn demo() -> (ModelSnapshot, ModelInference) {
    let snapshot = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, Clone::clone);
    (snapshot, inference)
}

fn instances(scene: &semio_plugin::World3dScene) -> Vec<Value> {
    serde_json::from_str::<Vec<Value>>(&scene.instances_json).expect("instances are a JSON array")
}

fn meshes(scene: &semio_plugin::World3dScene) -> Vec<Value> {
    serde_json::from_str::<Vec<Value>>(&scene.meshes_json).expect("meshes are a JSON array")
}

#[semio_framework_async_macros::async_test]
async fn every_wall_of_the_demo_is_one_picking_instance_with_an_inline_mesh() {
    let (snapshot, inference) = demo();
    let scene = scene(&snapshot, &inference, &BimWorldWindowConfig::default(), &[], &[], 1);
    let ids: Vec<String> = instances(&scene).iter().map(|instance| instance["id"].as_str().expect("id").to_string()).collect();
    assert_eq!(ids, snapshot.walls.keys().cloned().collect::<Vec<_>>());
    for instance in instances(&scene) {
        assert_eq!(instance["interactionId"], instance["id"]);
        assert_eq!(instance["interactionGranularityId"], "wall");
    }
    for mesh in meshes(&scene) {
        let positions = mesh["data"]["positions"].as_array().expect("inline positions");
        assert!(!positions.is_empty() && positions.len() % 3 == 0);
        assert_eq!(mesh["data"]["colors"].as_array().expect("vertex colours").len() * 3, positions.len() * 4);
    }
}

#[semio_framework_async_macros::async_test]
async fn the_scene_names_the_elements_domain_so_picks_are_not_index_addressed() {
    let (snapshot, inference) = demo();
    let scene = scene(&snapshot, &inference, &BimWorldWindowConfig::default(), &[], &[], 1);
    assert_eq!(scene.domain_id.as_deref(), Some(BIM_ELEMENT_DOMAIN));
    assert!(scene.domain_granularity_id.is_some());
}

#[semio_framework_async_macros::async_test]
async fn selection_and_hover_move_only_the_selection_lane() {
    let (snapshot, inference) = demo();
    let plain = scene(&snapshot, &inference, &BimWorldWindowConfig::default(), &[], &[], 1);
    let marked = scene(&snapshot, &inference, &BimWorldWindowConfig::default(), &["w-south".to_string()], &["w-east".to_string()], 1);
    assert_eq!((&marked.meshes_json, &marked.instances_json, &marked.camera_json), (&plain.meshes_json, &plain.instances_json, &plain.camera_json));
    let selection: Value = serde_json::from_str(&marked.selection_json).expect("selection");
    assert_eq!(selection["ids"], serde_json::json!(["w-south"]));
    assert_eq!(selection["hoveredId"], "w-east");
}

#[semio_framework_async_macros::async_test]
async fn the_hide_and_isolate_rule_follows_the_shared_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🗃️hidden-elements.json")).expect("fixture");
    fn set(value: &Value) -> std::collections::BTreeSet<&str> {
        value.as_array().expect("ids").iter().map(|id| id.as_str().expect("id")).collect()
    }
    for case in fixture["rule"].as_array().expect("cases") {
        assert_eq!(shown_under(case["id"].as_str().expect("id"), case["host"].as_str(), &set(&case["hidden"]), &set(&case["isolated"])), case["shown"].as_bool().expect("shown"), "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn hidden_and_isolated_elements_are_left_out_and_counted_and_unknown_ids_are_ignored() {
    let (snapshot, inference) = demo();
    let fixture: Value = serde_json::from_str(include_str!("🗃️hidden-elements.json")).expect("fixture");
    let list = |value: &Value| value.as_array().expect("ids").iter().map(|id| id.as_str().expect("id").to_string()).collect::<Vec<_>>();
    for case in fixture["demo"].as_array().expect("cases") {
        let config = BimWorldWindowConfig { hidden_elements: list(&case["hidden"]), isolated_elements: list(&case["isolated"]), ..BimWorldWindowConfig::default() };
        let drawn: Vec<String> = instances(&scene(&snapshot, &inference, &config, &[], &[], 1)).iter().map(|instance| instance["id"].as_str().expect("id").to_string()).collect();
        assert_eq!(drawn, list(&case["drawn"]), "{case}");
        let shown = Shown::of(&snapshot, &config.hidden_elements, &config.isolated_elements);
        assert!(drawn.iter().all(|id| shown.element(id)));
        assert_eq!(shown.hidden_count() > 0, case["counted"].as_bool().expect("counted"), "{case}");
    }
}

fn expanded(meshes_json: &str, cache: &MeshCache) -> Vec<Value> {
    let mut meshes: Vec<Value> = serde_json::from_str(meshes_json).expect("meshes are a JSON array");
    for mesh in &mut meshes {
        let entry = mesh.as_object_mut().expect("an entry");
        if let Some(key) = entry.remove("content") {
            let text = cache.text(key.as_str().expect("a content key")).expect("the cache holds the named mesh");
            entry.insert("data".to_string(), serde_json::from_str(text).expect("mesh data"));
        }
    }
    meshes
}

#[semio_framework_async_macros::async_test]
async fn selection_hover_camera_and_preview_build_no_mesh_and_an_edit_builds_only_the_changed_solid() {
    let (snapshot, mut inference) = demo();
    let mut cache = MeshCache::default();
    let plain = BimWorldWindowConfig::default();
    let moved = BimWorldWindowConfig { framed: true, camera: store::Viewport3dOrbit { position: [1.0, 2.0, 3.0], target: [0.0, 0.0, 0.0], zoom: 2.0, up: None }, ..plain.clone() };
    let one = ["w-south".to_string()];
    let preview = Preview::of(vec![semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Mark::label([0.0, 0.0], "3.00 m")]);
    scene_cached(&snapshot, &inference, &plain, &[], &[], 1, &Preview::default(), Some([1; 32]), &mut cache).expect("first");
    assert_eq!(cache.census(), MeshCensus { built: 4, reused: 0, overlays: 0 });
    for (config, selection, hover, preview) in [(&plain, &one[..], &[][..], &Preview::default()), (&plain, &[][..], &one[..], &Preview::default()), (&moved, &[][..], &[][..], &Preview::default()), (&plain, &[][..], &[][..], &preview)] {
        let (cached, _) = scene_cached(&snapshot, &inference, config, selection, hover, 1, preview, Some([1; 32]), &mut cache).expect("cached");
        let uncached = scene_over(&snapshot, &inference, config, selection, hover, 1, preview);
        assert_eq!(expanded(&cached.meshes_json, &cache), meshes(&uncached));
        assert_eq!((cached.instances_json, cached.selection_json, cached.camera_json), (uncached.instances_json, uncached.selection_json, uncached.camera_json));
    }
    assert_eq!(cache.census().built, 4);
    inference.element_solids.get_mut("w-south").expect("the south wall").positions[2] += 0.25;
    let (cached, _) = scene_cached(&snapshot, &inference, &plain, &[], &[], 1, &Preview::default(), Some([2; 32]), &mut cache).expect("edited");
    assert_eq!(cache.census().built, 5, "only the edited wall is serialised again");
    assert_eq!(expanded(&cached.meshes_json, &cache), meshes(&scene(&snapshot, &inference, &plain, &[], &[], 1)));
}

#[semio_framework_async_macros::async_test]
async fn isolating_or_hiding_a_storey_filters_the_instances() {
    let (snapshot, inference) = demo();
    let count = |config: BimWorldWindowConfig| instances(&scene(&snapshot, &inference, &config, &[], &[], 1)).len();
    assert_eq!(count(BimWorldWindowConfig::default()), 4);
    assert_eq!(count(BimWorldWindowConfig { isolated_storey: "st-ground".into(), ..BimWorldWindowConfig::default() }), 4);
    assert_eq!(count(BimWorldWindowConfig { isolated_storey: "st-first".into(), ..BimWorldWindowConfig::default() }), 0);
    assert_eq!(count(BimWorldWindowConfig { hidden_storeys: vec!["st-ground".into()], ..BimWorldWindowConfig::default() }), 0);
}

#[semio_framework_async_macros::async_test]
async fn the_section_plane_exists_only_while_enabled_and_follows_the_axis() {
    let off = BimWorldWindowConfig::default();
    assert!(section_options(&off).is_none());
    let on = BimWorldWindowConfig { section_enabled: true, section_axis: "x".into(), section_offset: 2.0, ..off };
    let section = section_options(&on).and_then(|options| options.section).expect("section plane");
    assert_eq!((section.origin, section.normal), ([2.0, 0.0, 0.0], [1.0, 0.0, 0.0]));
}

#[semio_framework_async_macros::async_test]
async fn an_unnavigated_window_frames_the_content_and_a_navigated_one_keeps_its_camera() {
    let (snapshot, inference) = demo();
    let solids = visible_solids(&snapshot, &inference, &BimWorldWindowConfig::default());
    let camera = framing_camera(&solids);
    assert!(camera.target[0] > 0.0 && camera.target[0] < 8.0, "targets the middle of the 8 m house, got {:?}", camera.target);
    let navigated = BimWorldWindowConfig { framed: true, camera: store::Viewport3dOrbit { position: [1.0, 2.0, 3.0], target: [0.0, 0.0, 0.0], zoom: 1.0, up: None }, ..BimWorldWindowConfig::default() };
    let kept = scene(&snapshot, &inference, &navigated, &[], &[], 1);
    assert!(kept.camera_json.contains("\"position\":[1,2,3]") || kept.camera_json.contains("[1.0,2.0,3.0]"), "{}", kept.camera_json);
    assert_eq!(framing_camera(&[]), INITIAL_CAMERA);
}

#[semio_framework_async_macros::async_test]
async fn the_world_window_is_a_world3d_surface_bound_to_the_elements_domain() {
    let definition = definition();
    assert_eq!(definition.id, WINDOW_KIND_ID);
    assert_eq!(definition.body_key, BODY_KEY);
    assert!(matches!(definition.surface_kind, SurfaceKind::World3d));
    assert_eq!(definition.interactions.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn the_phase_filter_draws_only_the_elements_of_its_phase() {
    let (mut snapshot, _) = demo();
    snapshot.walls.get_mut("w-south").expect("wall").phase = semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Phase::Demolished;
    snapshot.walls.get_mut("w-east").expect("wall").phase = semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Phase::Existing;
    let inference = ModelInference::infer(&snapshot).expect("infers");
    let drawn = |view_phase: &str| -> Vec<String> { instances(&scene(&snapshot, &inference, &BimWorldWindowConfig { view_phase: view_phase.into(), ..BimWorldWindowConfig::default() }, &[], &[], 1)).iter().map(|instance| instance["id"].as_str().expect("id").to_string()).collect() };
    assert_eq!(drawn("").len(), 4, "an empty filter and 'all' draw every element");
    assert_eq!(drawn("all"), drawn(""));
    assert_eq!(drawn("demolished"), ["w-south"]);
    assert_eq!(drawn("existing"), ["w-east"]);
    assert_eq!(drawn("new"), ["w-north", "w-west"]);
    assert!(drawn("temporary").is_empty());
    assert_eq!(drawn("planned").len(), 4, "an unknown key filters nothing instead of hiding the model");
    assert_eq!(view_phase(&BimWorldWindowConfig { view_phase: "Demolished".into(), ..BimWorldWindowConfig::default() }), ViewPhase::Demolished);
}

#[semio_framework_async_macros::async_test]
async fn a_model_without_storeys_states_its_empty_state_in_the_3d_window_in_both_languages() {
    for labels in [&BimLabels::NATIVE_EN, &BimLabels::NATIVE_DE] {
        let state = empty_world(&ModelSnapshot::default(), labels).expect("the empty state");
        assert_eq!(state.get("message").and_then(DslValue::as_str), Some(labels.empty_model.as_str()));
        assert_eq!(state.get("actions").and_then(DslValue::as_array).map(|actions| actions.len()), Some(3));
    }
    assert!(empty_world(&demo().0, &BimLabels::NATIVE_EN).is_none());
}

#[test]
fn a_kept_camera_looks_at_the_model_only_while_its_target_lies_within_the_solids() {
    let (snapshot, inference) = demo();
    let solids = visible_solids(&snapshot, &inference, &BimWorldWindowConfig::default());
    let (minimum, maximum) = semio_s_artifact_bim_model_tests_5::render::world::world_bounds(solids.iter().map(|(_, solid)| *solid)).expect("the demo is drawn");
    let cases: Value = serde_json::from_str(include_str!("🧫️kept-camera.json")).expect("the fixture is JSON");
    for case in cases.as_array().expect("cases") {
        let target = std::array::from_fn(|axis| minimum[axis] + case["at"][axis].as_f64().expect("a fraction") * (maximum[axis] - minimum[axis]));
        let camera = store::Viewport3dOrbit { target, ..INITIAL_CAMERA };
        assert_eq!(looks_at(&camera, &solids), case["looks"].as_bool(), "{case}");
    }
    assert_eq!(looks_at(&INITIAL_CAMERA, &[]), None);
}

#[semio_framework_async_macros::async_test]
async fn the_section_box_meets_an_element_where_its_building_stands() {
    let (mut snapshot, _) = demo();
    for building in snapshot.buildings.clone().keys() {
        snapshot.buildings.get_mut(building).expect("a building").origin.x += 1000.0;
    }
    let wall = snapshot.walls.keys().next().expect("a wall").clone();
    let cut = |low: f64| BimWorldWindowConfig { section_box: vec![low, -500.0, -500.0, low + 200.0, 500.0, 500.0], ..BimWorldWindowConfig::default() };
    assert!(shows(&snapshot, &cut(900.0))(&wall));
    assert!(!shows(&snapshot, &cut(-100.0))(&wall));
}
