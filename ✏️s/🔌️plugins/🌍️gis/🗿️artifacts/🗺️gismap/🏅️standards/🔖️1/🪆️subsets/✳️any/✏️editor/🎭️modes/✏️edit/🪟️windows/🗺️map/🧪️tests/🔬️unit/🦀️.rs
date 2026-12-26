use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::modes::edit::windows::map::config::MapWindowConfig;
use semio_plugin::SurfaceKind;
#[allow(unused_imports)]
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::terminology::Gis2dPlayLabels;
#[allow(unused_imports)]
use semio_s_artifact_gis_gismap_gis2d::{editor::gis2d::constants_and_io::Gis2dInteractionSnapshot, editor::gis2d::constants_and_io::GIS_MAP_LAYER_IDS};
#[allow(unused_imports)]
use semio_s_artifact_gis_gismap_gis2d::tile_coordinates::gis_policy::gis_map_scene_descriptor_json;
#[allow(unused_imports)]
use semio_plugin::plugin_app_close_prelude::SurfaceKind as ContractSurfaceKind;
#[allow(unused_imports)]
use semio_plugin::scene_surface;
#[allow(unused_imports)]
use semio_plugin::BuiltNode;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::TiledMapScene;
#[allow(unused_imports)]
use semio_plugin::UiAssemblyResult;
#[allow(unused_imports)]
use semio_plugin::WindowKindDefinition;
#[allow(unused_imports)]
use semio_plugin::WindowMeasure;
#[allow(unused_imports)]
use semio_plugin::WindowOptions;
#[allow(unused_imports)]
use semio_framework_surface::tiled_map::clamp_map_layer_weight;
#[allow(unused_imports)]
use std::collections::HashMap;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::modes::edit::windows::map::*;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::terminology::gis2d_labels;
use crate::unit_tests::context::{app, close, main_window_measures, render as render_body, render_tiled_map_scene, Gis2dTestApp};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::{GIS2D_FEATURE_GRANULARITY, GIS2D_INTERACTION_DOMAIN};
use semio_s_artifact_gis_gismap_gis2d::GisMapSnapshot;
use semio_plugin::artifact_app_laws::meta;
use semio_plugin::{PluginApp, INTERACTION_HOVER_ACTION_ID, INTERACTION_SELECT_ACTION_ID};

/// 🕹️ Dispatches one framework-injected interaction verb against the `"features"` domain with the
/// exact wire payload `TiledMapHost` sends (`emitFeatureSelection`/the hover effect), then settles
/// the reserved job it spawns so the next render reads the published interaction state.
async fn interact(app: &mut Gis2dTestApp, action: &str, args: serde_json::Value) {
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, Some(semio_framework_value::DslValue::from(&args)), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|error| panic!("{action} admission: {error:?}"));
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.unwrap_or_else(|error| panic!("{action} settles its reserved job: {error:?}"));
}

fn feature_targets(ids: &[&str]) -> String {
    let targets: Vec<serde_json::Value> = ids.iter().map(|id| serde_json::json!({ "granularity": GIS2D_FEATURE_GRANULARITY, "id": id })).collect();
    serde_json::to_string(&targets).expect("targets json")
}

/// 🕹️ The selection law: after `TiledMapHost`'s `interactionSelect` lands on a feature id, the very
/// next rendered scene marks that feature selected — the round trip that silently failed while the
/// host dispatched the deleted `setFeatureSelection` verb and the window never read the domain.
#[semio_framework_async_macros::async_test]
async fn an_interaction_select_marks_the_feature_selected_in_the_rendered_scene() {
    let mut app = app().await;
    let position_id = app.snapshot().expect("projection").positions.first().expect("fixture position").id.clone();
    let before = render_tiled_map_scene(&mut app, GIS2D_PLAY_BODY_COMPOSITE).await;
    assert_eq!(before.selection_json, r#"{"positions":[],"regions":[],"routes":[]}"#, "a fresh map has nothing selected");
    drop(before);
    interact(&mut app, INTERACTION_SELECT_ACTION_ID, serde_json::json!({ "domainId": GIS2D_INTERACTION_DOMAIN, "targets": feature_targets(&[position_id.as_str()]), "merge": "replace", "method": "pick" })).await;
    let after = render_tiled_map_scene(&mut app, GIS2D_PLAY_BODY_COMPOSITE).await;
    assert_eq!(after.selection_json, format!(r#"{{"positions":["{position_id}"],"regions":[],"routes":[]}}"#), "the picked position is marked selected on the surface the host repaints from");
    drop(after);
    close(&mut app);
}

/// 🐁️ The hover law: `interactionHover` on the `"pointer"` channel reaches the scene as the
/// `{kind, id}` record `TiledMapHost`'s popup reads.
#[semio_framework_async_macros::async_test]
async fn an_interaction_hover_reaches_the_scene_as_the_popup_record() {
    let mut app = app().await;
    let route_id = app.snapshot().expect("projection").routes.first().expect("fixture route").id.clone();
    let before = render_tiled_map_scene(&mut app, GIS2D_PLAY_BODY_COMPOSITE).await;
    assert_eq!(before.hover_json, "null", "a fresh map hovers nothing");
    drop(before);
    interact(&mut app, INTERACTION_HOVER_ACTION_ID, serde_json::json!({ "domainId": GIS2D_INTERACTION_DOMAIN, "channel": "pointer", "targets": feature_targets(&[route_id.as_str()]) })).await;
    let after = render_tiled_map_scene(&mut app, GIS2D_PLAY_BODY_COMPOSITE).await;
    assert_eq!(serde_json::from_str::<serde_json::Value>(&after.hover_json).expect("hover json"), serde_json::json!({ "kind": "route", "id": route_id }), "the hovered route reaches the popup lane with its own kind");
    drop(after);
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn renders_gis_map_scene() {
    let mut app = app().await;
    assert!(render_body(&mut app, GIS2D_PLAY_BODY_COMPOSITE).await.contains("tiled-map"));
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn render_canvas_uses_absolute_tile_urls_when_env_set() {
    unsafe { std::env::set_var("SEMIO_ASSET_BASE_URL", "http://127.0.0.1:6141") };
    let mut app = app().await;
    let scene = render_tiled_map_scene(&mut app, GIS2D_PLAY_BODY_COMPOSITE).await;
    assert_eq!(scene.tile_url_template, "http://127.0.0.1:6141/osm/{z}/{x}/{y}.png");
    assert_eq!(scene.vector_tile_url_template, "http://127.0.0.1:6141/vt/{z}/{x}/{y}.pbf");
    unsafe { std::env::remove_var("SEMIO_ASSET_BASE_URL") };
    drop(scene);
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_window_collects_every_option_node_exactly_once() {
    let config = MapWindowConfig::default();
    let document = GisMapSnapshot::default();
    let measures = window_measures(&document, &config, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    assert_eq!(measures.len(), 6, "3 selects, the layers and layer-weights groups and the snapping toggle");
    let mut app = app().await;
    assert_eq!(main_window_measures(&mut app).await.len(), measures.len(), "the app routes the same set under the window id");
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_definition_binds_the_tiled_map_surface_to_the_composite_body() {
    let definition = definition();
    assert_eq!(definition.id, GIS2D_PLAY_WINDOW_MAIN);
    assert_eq!(definition.body_key, GIS2D_PLAY_BODY_COMPOSITE);
    assert!(matches!(definition.surface_kind, SurfaceKind::TiledMap));
    assert!(definition.options.measures.is_empty(), "measures are config-derived per frame, never frozen into the manifest");
}

#[test]
fn no_utility_shortcut_shadows_a_map_feature_key_or_another_utility() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪛️map-tool/🔣️.json")).expect("fixture json");
    let mut taken: Vec<&str> = fixture["featureKeys"].as_array().expect("keys").iter().map(|key| key.as_str().expect("key")).collect();
    for (id, _, _, _, key) in semio_s_artifact_gis_gismap_gis2d::editor::gis2d::modes::edit::windows::map::UTILITIES {
        assert!(!taken.contains(&key), "{id}: {key}");
        taken.push(key);
    }
}

#[test]
fn each_utility_selects_its_editing_tool_and_selection_method() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪛️map-tool/🔣️.json")).expect("fixture json");
    for case in fixture["cases"].as_array().expect("cases") {
        let expected = (case["tool"].as_str().expect("tool"), case["selectionMethod"].as_str().expect("method"));
        assert_eq!(semio_s_artifact_gis_gismap_gis2d::editor::gis2d::modes::edit::windows::map::map_tool(case["utility"].as_str()), expected, "{case}");
    }
}
