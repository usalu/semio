use semio_plugin::ActionKind;
use semio_plugin::InteractiveJobClassification;
use semio_plugin::SurfaceKind;
use semio_plugin::TiledMapScene;
#[allow(unused_imports)]
use crate::tile_coordinates::gis_policy::gis_map_scene_descriptor_json;
#[allow(unused_imports)]
use crate::GisMapSnapshot;
#[allow(unused_imports)]
use semio_plugin::plugin_app_close_prelude::SurfaceKind as ContractSurfaceKind;
#[allow(unused_imports)]
use semio_plugin::scene_surface;
#[allow(unused_imports)]
use semio_plugin::ActionArgDef;
#[allow(unused_imports)]
use semio_plugin::ActionDefinition;
#[allow(unused_imports)]
use semio_plugin::BuiltNode;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::UiAssemblyResult;
#[allow(unused_imports)]
use semio_plugin::WindowKindDefinition;
#[allow(unused_imports)]
use semio_plugin::WindowOptions;
use crate::viewer::gismap::modes::view::windows::map::{GIS_MAP_VIEW_DEFAULT_CAMERA_JSON};
use crate::viewer::gismap::modes::view::windows::map::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_a_tiled_map_window() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
    assert_eq!(def.surface_kind, SurfaceKind::TiledMap);
}

/// ⚖️ LAW: the read-only map window declares the host's camera verb, with its `camera` argument, as a
/// `Migrated` view action — undeclared, the shell dropped every pan (S15, session 11).
#[semio_framework_async_macros::async_test]
async fn the_map_window_declares_the_hosts_camera_verb() {
    let def = definition();
    let action = def.actions.iter().find(|action| action.id == SET_CAMERA_ACTION_ID).expect("the viewer map window declares setCamera");
    assert!(matches!(action.kind, ActionKind::View), "a camera is a view action, never a document mutation");
    assert_eq!(action.semantics.execution.interactive_job, InteractiveJobClassification::Migrated);
    assert!(action.args.iter().any(|arg| arg.id == "camera"), "the host's camera argument survives effective_action_args");
}

/// ⚖️ LAW: an unpanned window publishes the default camera the host fits to the world; a retained
/// camera is published exactly.
#[semio_framework_async_macros::async_test]
async fn render_publishes_the_default_camera_until_the_window_retains_one() {
    let document = GisMapSnapshot::default();
    let unpanned = semio_plugin::artifact_app_laws::built_surface_scene::<TiledMapScene>(&render(&document, None, &Marks::default(), semio_plugin::Locale::En).expect("render")).expect("tiled map scene");
    assert_eq!(unpanned.camera_json, GIS_MAP_VIEW_DEFAULT_CAMERA_JSON);
    let window = config::GisMapViewerWindowConfig { camera: config::GisMapViewerCamera { x: 12.0, y: -4.5, zoom: 2.0, ..Default::default() }, ..Default::default() };
    let panned = semio_plugin::artifact_app_laws::built_surface_scene::<TiledMapScene>(&render(&document, Some(&window), &Marks::default(), semio_plugin::Locale::En).expect("render")).expect("tiled map scene");
    assert_eq!(panned.camera_json, window.camera.scene_camera_json());
}

/// ⚖️ LAW: an unpanned window frames what the map holds, holes and all layers included, so a map opens where its features are.
#[semio_framework_async_macros::async_test]
async fn an_unpanned_window_frames_the_features() {
    let feature = |data: serde_json::Value| semio_s_artifact_gis_gismap_snapshot::MapFeature { id: data["id"].as_str().expect("id").into(), data: semio_framework_value::DslValue::from(&data) };
    let document = GisMapSnapshot {
        positions: vec![feature(serde_json::json!({ "id": "p", "lon": 7.4, "lat": 46.9 }))],
        routes: vec![feature(serde_json::json!({ "id": "r", "points": [[8.0, 47.0], [8.5, 47.5]] }))],
        ..Default::default()
    };
    let (centre, span) = crate::tile_coordinates::gis_policy::gis_map_camera_box(&[[7.4, 46.9], [8.5, 47.5]]).expect("box");
    let camera = content_camera(&document).expect("camera");
    assert_eq!(([camera.x, camera.y], [camera.span_x, camera.span_y]), (centre, span));
    let scene = semio_plugin::artifact_app_laws::built_surface_scene::<TiledMapScene>(&render(&document, None, &Marks::default(), semio_plugin::Locale::En).expect("render")).expect("tiled map scene");
    assert_eq!(scene.camera_json, camera.scene_camera_json());
}

/// ⚖️ LAW: the map descriptor carries the neutral coordinate exactly as the third-party `geojson` crate spells it, with or without a
/// retained camera, and an empty interaction marks nothing.
#[semio_framework_async_macros::async_test]
async fn the_viewer_map_scene_matches_geojson_and_marks_nothing_without_an_interaction() {
    let mut document = GisMapSnapshot::default();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("viewer coordinate fixture");
    let id = fixture["id"].as_str().unwrap();
    let label = fixture["label"].as_str().unwrap();
    let coordinates: Vec<f64> = serde_json::from_value(fixture["coordinates"].clone()).unwrap();
    let reference = geojson::Geometry::new_point(coordinates.clone());
    let expected_coordinates = serde_json::to_value(reference).unwrap()["coordinates"].clone();
    document.positions.push(semio_s_artifact_gis_gismap_snapshot::MapFeature { id: id.into(), data: semio_framework_value::DslValue::from(serde_json::json!({ "id": id, "label": label, "lon": coordinates[0], "lat": coordinates[1] })) });
    let window = config::GisMapViewerWindowConfig { camera: config::GisMapViewerCamera { x: 1.0, y: 2.0, zoom: 3.0, ..Default::default() }, ..Default::default() };
    for retained in [None, Some(&window)] {
        let scene = semio_plugin::artifact_app_laws::built_surface_scene::<TiledMapScene>(&render(&document, retained, &Marks::default(), semio_plugin::Locale::En).expect("render")).expect("tiled map scene");
        let descriptor: serde_json::Value = serde_json::from_str(&scene.map_descriptor_json).expect("valid map descriptor");
        let positions = descriptor["overlays"]["positions"].as_array().expect("position overlays");
        let matching: Vec<_> = positions.iter().filter(|position| position["id"] == id).collect();
        assert_eq!(matching.len(), 1);
        assert_eq!(matching[0]["label"], label);
        assert_eq!(matching[0]["coordinates"], serde_json::json!([expected_coordinates]));
        assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.selection_json).unwrap(), serde_json::json!({ "positions": [], "routes": [], "regions": [] }));
        assert_eq!(scene.hover_json, "null");
    }
}

/// ⚖️ LAW: hidden layers, display modes and the marked feature of the neutral fixture reach the scene.
#[semio_framework_async_macros::async_test]
async fn render_publishes_layers_modes_selection_and_hover() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("viewer coordinate fixture");
    let id = fixture["id"].as_str().unwrap().to_string();
    let mut document = GisMapSnapshot::default();
    document.positions.push(semio_s_artifact_gis_gismap_snapshot::MapFeature { id: id.clone(), data: semio_framework_value::DslValue::from(serde_json::json!({ "id": id, "lon": fixture["coordinates"][0], "lat": fixture["coordinates"][1] })) });
    let window = config::GisMapViewerWindowConfig { hidden_layers: vec!["roads".into()], render_mode: "vector".into(), vector_style: "figureGround".into(), ..Default::default() };
    let marks = Marks { selected: vec![id.clone()], hovered: vec![id.clone()] };
    let scene = semio_plugin::artifact_app_laws::built_surface_scene::<TiledMapScene>(&render(&document, Some(&window), &marks, semio_plugin::Locale::De).expect("render")).expect("tiled map scene");
    assert_eq!((scene.render_mode.as_str(), scene.vector_style.as_str(), scene.camera_json.as_str()), ("vector", "figureGround", content_camera(&document).expect("camera").scene_camera_json().as_str()));
    let visibility: serde_json::Value = serde_json::from_str(&scene.layer_visibility_json).unwrap();
    assert_eq!((visibility["roads"].as_bool(), visibility["water"].as_bool()), (Some(false), Some(true)));
    assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.selection_json).unwrap()["positions"], serde_json::json!([id]));
    assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.hover_json).unwrap(), serde_json::json!({ "kind": "position", "id": id }));
    let focused = focus_camera(&document, &id).expect("a position is focusable");
    assert!(focused.is_valid() && focused.framed && focused.focus && (focused.span_x, focused.span_y) == (0.0, 0.0));
    let world = world_camera();
    assert!(world.is_valid() && world.framed && !world.focus && world.span_x > 0.0);
    assert!(focus_camera(&document, "absent").is_none());
}
