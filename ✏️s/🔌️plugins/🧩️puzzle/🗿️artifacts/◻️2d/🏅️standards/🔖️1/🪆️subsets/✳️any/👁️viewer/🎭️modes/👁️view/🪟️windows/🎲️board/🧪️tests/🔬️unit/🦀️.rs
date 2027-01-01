use crate::{standards::v1::subsets::any::schema::records::Puzzle2dNode, Puzzle2dSnapshot};
use semio_plugin::MeshWindowKit;
#[allow(unused_imports)]
use semio_plugin::{mesh_from_kind, world3d_camera_json, world3d_selection_json, MeshView, WindowKindDefinition, WindowKit};
use crate::viewer::puzzle2d::modes::view::windows::board::{world_instances_json};
use crate::viewer::puzzle2d::modes::view::windows::board::*;

#[test]
fn definition_declares_the_shared_mesh_window_kit() {
    let def = definition();
    assert_eq!(def.id, MeshWindowKit::KIND_ID);
}

#[test]
fn render_produces_a_scene_node_for_the_default_document() {
    let document = Puzzle2dSnapshot::default();
    let _node = render(&document, semio_plugin::Locale::En);
}

#[test]
fn render_places_rectangle_and_circle_nodes_at_their_real_positions() {
    let mut document = Puzzle2dSnapshot::default();
    document.nodes.push(Puzzle2dNode { id: "n1".into(), shape: Some("circle".into()), x: 10.0, y: 20.0, radius: Some(5.0), ..Default::default() });
    document.nodes.push(Puzzle2dNode { id: "n2".into(), shape: Some("rectangle".into()), x: 30.0, y: 40.0, width: Some(12.0), height: Some(8.0), ..Default::default() });
    let json = world_instances_json(&document);
    assert!(json.contains("\"id\":\"n1\""));
    assert!(json.contains("\"meshId\":\"sphere\""));
    assert!(json.contains("\"id\":\"n2\""));
    assert!(json.contains("\"meshId\":\"box\""));
}

#[test]
fn flat_viewer_preserves_cycle_and_parallel_edges() {
    let document: Puzzle2dSnapshot = serde_json::from_str(include_str!("graph.json")).expect("neutral graph fixture");
    let scene = flat_scene(&document);
    let snapshot: serde_json::Value = serde_json::from_str(&scene.snapshot_json).expect("board snapshot");
    assert_eq!(snapshot["nodes"].as_array().unwrap().len(), 2);
    let edges = snapshot["edges"].as_array().unwrap();
    assert_eq!(edges.len(), 3);
    for (edge,id,source,target) in [(0,"e1","a:p","b:p"),(1,"e2","a:p","b:p"),(2,"e3","b:p","a:p")] {
        assert_eq!(edges[edge]["id"], id);assert_eq!(edges[edge]["source"], source);assert_eq!(edges[edge]["target"], target);
    }
    assert!(!scene.interactive && !scene.selectable_nodes && !scene.selectable_edges && !scene.selectable_handles);
    assert!(matches!(flat_definition().surface_kind, semio_plugin::SurfaceKind::Board2d));
    for locale in semio_ui_locale::Locale::ALL { let view = semio_plugin::ViewModel::new(locale, semio_plugin::Terminology::Native); assert!(matches!(render_flat(&document, &view).expect("flat board surface").component, semio_plugin::plugin_app_close_prelude::Component::Surface(_))); }
}

#[test]
fn flat_board_uses_addressed_pages_or_localized_refusal() {
    use semio_plugin::plugin_app_close_prelude::{Component, window_resource};
    let source = format!(r#"{{"nodes":[],"edges":[],"padding":"{}"}}"#, "x".repeat(3_000_000));
    let scene = semio_plugin::Board2dScene::base(source, "{}".into(), false);
    let mut view = semio_plugin::ViewModel::new(semio_plugin::Locale::De, semio_plugin::Terminology::Native);
    view.window_id = Some("flat-window".into());
    assert!(matches!(publish_flat(scene.clone(), &view).unwrap().component, Component::Text(_)));
    view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: FLAT_BODY_KEY.into(), node_key: window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: 0, rows: 0 });
    let surface = publish_flat(scene, &view).unwrap();
    assert!(matches!(surface.component, Component::Surface(_)));
    let lane = surface.children.iter().find(|child| child.key.as_str() == semio_ui_scene::Board2dSceneLane::Snapshot.body_key()).unwrap();
    assert!(lane.children.iter().any(|child| window_resource::WindowResourcePage::parse(child.key.as_str()).is_some()));
}
