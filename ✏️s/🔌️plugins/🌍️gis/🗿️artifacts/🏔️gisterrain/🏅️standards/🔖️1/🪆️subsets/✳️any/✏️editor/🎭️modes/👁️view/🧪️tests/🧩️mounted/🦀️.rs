//! 🧩️ Exercises the Terrain mode, window and window config through the registered editor.

use semio_s_artifact_gis_gisterrain_editor as artifact;

#[path = "../../../../🧪️tests/🧰️context/🦀️.rs"]
mod context;

mod terrain {
use semio_plugin::SurfaceKind;
use serde_json::json;
#[allow(unused_imports)]
use crate::artifact::schema::terrain_descriptor::TerrainDescriptorJson;
#[allow(unused_imports)]
use crate::artifact::standards::v1::subsets::any::io::text::snapshot::build_terrain_scene_json;
#[allow(unused_imports)]
use crate::artifact::standards::v1::subsets::any::io::text::snapshot::fixture_descriptor;
#[allow(unused_imports)]
use crate::artifact::GisTerrainSnapshot;
#[allow(unused_imports)]
use semio_plugin::plugin_app_close_prelude::SurfaceKind as ContractSurfaceKind;
#[allow(unused_imports)]
use semio_plugin::scene_surface;
#[allow(unused_imports)]
use semio_plugin::world3d_selection_json;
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
#[allow(unused_imports)]
use semio_plugin::World3dScene;
#[allow(unused_imports)]
use semio_framework_surface::terrain::projection;
#[allow(unused_imports)]
use serde_json::Value;
use crate::artifact::editor::gis3d::modes::view::windows::terrain::*;
use crate::context::{app, close, framework_action, render as render_body};

#[semio_framework_async_macros::async_test]
async fn renders_the_world_3d_terrain_scene() {
    let mut app = app().await;
    let json = render_body(&mut app, GIS3D_PLAY_BODY_COMPOSITE).await;
    assert!(json.contains("world-3d"));
    close(&mut app);
}

/// 🕹️ What is selected is marked on the terrain: everything, one feature, then nothing.
#[semio_framework_async_macros::async_test]
async fn the_selection_reaches_the_terrain_scene() {
    let mut app = app().await;
    let one = serde_json::json!({ "domainId": "features", "targets": r#"[{"granularity":"pin","id":"r_sart_tilman"}]"#, "merge": "replace" });
    for (action, args, expected) in [
        ("selectAll", None, serde_json::json!(["p_institut_de_botanique_ulg_liege", "p_lycee_block_3000", "r_sart_tilman", "g_sart_tilman"])),
        ("interactionSelect", Some(semio_framework_value::DslValue::from(&one)), serde_json::json!(["r_sart_tilman"])),
        ("clearSelection", None, serde_json::json!([])),
    ] {
        framework_action(&mut app, action, args).await;
        let json = render_body(&mut app, GIS3D_PLAY_BODY_COMPOSITE).await;
        let scene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<World3dScene>(&json).expect("terrain scene");
        let selection: Value = serde_json::from_str(&scene.selection_json).expect("selection lane");
        assert_eq!(selection["ids"], expected, "{action}");
    }
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_fixture_features_reach_the_terrain_scene() {
    let mut app = app().await;
    let json = render_body(&mut app, GIS3D_PLAY_BODY_COMPOSITE).await;
    let scene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<World3dScene>(&json).expect("terrain scene");
    let terrain: Value = serde_json::from_str(scene.terrain_json.as_deref().expect("terrain lane")).expect("terrain JSON");
    assert_eq!(terrain["overlays"]["positions"][0]["id"], "p_institut_de_botanique_ulg_liege");
    assert_eq!(terrain["overlays"]["routes"][0]["id"], "r_sart_tilman");
    assert_eq!(terrain["overlays"]["regions"][0]["id"], "g_sart_tilman");
    assert!(terrain.get("tileUrlTemplate").is_none());
    let document = app.snapshot().expect("terrain snapshot");
    let mesh = semio_s_artifact_gis_gisterrain_inferences::gis_terrain_mesh_from_snapshot(&document).expect("export mesh");
    let primitive = &mesh.meshes[0].primitives[0];
    let mut session = semio_framework_surface::terrain::TerrainSessionCore::default();
    session.set_project_origin(terrain["projectOriginLon"].as_f64().unwrap(), terrain["projectOriginLat"].as_f64().unwrap());
    session.set_exaggeration(document.exaggeration);
    assert!(session.set_elevation_grid_json(&terrain["elevationGrid"].to_string()));
    let viewport_mesh: Value = serde_json::from_str(&session.terrain_tile_mesh_json(0, 0, 0)).expect("viewport mesh");
    let positions = viewport_mesh["positions"].as_array().expect("viewport positions");
    assert_eq!(positions.len(), primitive.positions.len() * 3);
    for (point, xyz) in primitive.positions.iter().zip(positions.chunks_exact(3)) {
        for (expected, actual) in [point.x, point.y, point.z].into_iter().zip(xyz) {
            assert_eq!(expected as f32, actual.as_f64().unwrap() as f32);
        }
    }
    assert_eq!(viewport_mesh["indices"], serde_json::json!(primitive.indices));
    let draped: Value = serde_json::from_str(&session.terrain_overlay_tile_json(0, 0, 0, &terrain["overlays"].to_string())).expect("draped GIS features");
    assert!(!draped["positions"].as_array().expect("draped positions").is_empty());
    assert!(!draped["routes"][0]["segments"].as_array().expect("draped paths").is_empty());
    assert!(!draped["regions"][0]["segments"].as_array().expect("draped boundaries").is_empty());
    assert_eq!(scene.instances_json, "[]");
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_definition_binds_the_world3d_surface_to_the_composite_body() {
    let definition = definition();
    assert_eq!(definition.id, GIS3D_PLAY_WINDOW_MAIN);
    assert_eq!(definition.body_key, GIS3D_PLAY_BODY_COMPOSITE);
    assert!(matches!(definition.surface_kind, SurfaceKind::World3d));
}

#[semio_framework_async_macros::async_test]
async fn editor_utilities_and_the_data_panel_project_the_mounted_artifact() {
    use crate::artifact::editor::gis3d::{create_gis3d_app, terrain_data};
    use crate::context;
    let declaration = create_gis3d_app();
    for (id, ..) in UTILITIES {
        assert!(declaration.utilities.iter().any(|utility| utility.id == id && utility.allows_actions_while_active));
    }
    let mut mounted = app().await;
    let mut view = context::main_window_view();
    view.active_utility_id = Some("terrainSmooth".into());
    view.active_utility_by_window_id.insert(GIS3D_PLAY_WINDOW_MAIN.into(), view.active_utility_id.clone());
    let body = context::render_at(&mut mounted, GIS3D_PLAY_BODY_COMPOSITE, &view).await;
    let scene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<World3dScene>(&body).expect("terrain editor scene");
    let interaction: Value = serde_json::from_str(scene.interaction_json.as_deref().expect("interaction lane")).unwrap();
    assert_eq!(interaction["activeUtility"], "terrainSmooth");
    assert_eq!(interaction["terrainBrush"]["action"], "editElevation");
    assert!(interaction.get("terrainMovePosition").is_none());
    view.active_utility_id = Some("terrainMovePosition".into());
    view.active_utility_by_window_id.insert(GIS3D_PLAY_WINDOW_MAIN.into(), view.active_utility_id.clone());
    let body = context::render_at(&mut mounted, GIS3D_PLAY_BODY_COMPOSITE, &view).await;
    let scene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<World3dScene>(&body).expect("terrain editor scene");
    let interaction: Value = serde_json::from_str(scene.interaction_json.as_deref().expect("interaction lane")).unwrap();
    assert_eq!(interaction["terrainMovePosition"]["action"], "moveOverlayPosition");
    assert!(interaction.get("terrainBrush").is_none());
    view.active_utility_id = Some("terrainMeasure".into());
    view.active_utility_by_window_id.insert(GIS3D_PLAY_WINDOW_MAIN.into(), view.active_utility_id.clone());
    let body = context::render_at(&mut mounted, GIS3D_PLAY_BODY_COMPOSITE, &view).await;
    let scene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<World3dScene>(&body).expect("terrain editor scene");
    let interaction: Value = serde_json::from_str(scene.interaction_json.as_deref().expect("interaction lane")).unwrap();
    assert_eq!(interaction, serde_json::json!({"activeUtility": "terrainMeasure"}));
    let sections = view.for_panel();
    for section in [semio_framework::UiRefreshSection::Measures, semio_framework::UiRefreshSection::Tools] {
        let body = context::render_at(&mut mounted, section.body_key(), &sections).await;
        assert!(body.contains(section.body_key()));
    }
    let panel = context::render(&mut mounted, terrain_data::BODY).await;
    assert!(panel.contains("33 × 33"));
    assert!(panel.contains("r_sart_tilman"));
    assert!(panel.contains("Elevation Range"));
    for mut owned in [view, sections] {
        std::mem::take(&mut owned.active_utility_by_window_id).retire_cold();
    }
    close(&mut mounted);
}
}

mod config {
use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
#[allow(unused_imports)]
use serde::{Deserialize, Serialize};
use crate::artifact::editor::gis3d::modes::view::windows::terrain::config::*;
use semio_os_kernel::{ColdMutation, Mutation};
use crate::artifact::editor::gis3d::modes::view::windows::terrain::GIS3D_PLAY_BODY_COMPOSITE;
use semio_plugin::World3dScene;
use serde_json::{Value, json};

#[test]
fn gis3d_config_json_requires_the_camera_field_and_rejects_unknown_fields() {
    let decode = |text| semio_framework_pack_json::from_json_str::<GisTerrainWindowConfig>(text, semio_framework_pack_json::JsonMemberPolicy::Reject);
    assert!(decode(r#"{}"#).is_err());
    assert!(decode(r#"{"locale":"en-US"}"#).is_err());
    assert!(decode(r#"{"cameraJson":null}"#).is_err());
    assert!(decode(r#"{"cameraJson":"{}","extra":true}"#).is_err());
    assert!(decode(r#"{"cameraJson":"{}"}"#).is_ok());
}

#[semio_framework_async_macros::async_test]
async fn gis3d_config_default_uses_automatic_framing() {
    let config = GisTerrainWindowConfig::default();
    assert!(config.camera_json.is_empty());
}

#[test]
fn gis3d_camera_returns_to_the_overview_after_a_geographic_frame_change() {
    use crate::artifact::schema::terrain_descriptor::{TerrainDescriptorJson, TerrainOverlays, TerrainProjectOrigin};
    use crate::artifact::standards::v1::subsets::any::io::text::snapshot::terrain_camera_frame;

    let mut descriptor = TerrainDescriptorJson {
        schema: "gis.terrain".into(),
        project_origin: TerrainProjectOrigin { lon: 9.7, lat: 52.4 },
        overlays: TerrainOverlays::default(),
        exaggeration: 1.5,
    };
    let config = GisTerrainWindowConfig {
        camera_json: json!({ "position": [10.0, 20.0, 50.0], "terrainFrame": terrain_camera_frame(&descriptor) }).to_string(),
        ..Default::default()
    };
    let document = crate::artifact::GisTerrainSnapshot { imported_map: Some(Default::default()), ..Default::default() };
    let kept: Value = serde_json::from_str(&config.clone().scene_camera(&descriptor, &document)).unwrap();
    assert_eq!(kept, json!({ "position": [10.0, 20.0, 50.0] }));
    descriptor.project_origin.lon = 8.7;
    let framed: Value = serde_json::from_str(&config.scene_camera(&descriptor, &document)).unwrap();
    assert_eq!(framed["terrainFrame"], json!(terrain_camera_frame(&descriptor)));
}

#[semio_framework_async_macros::async_test]
async fn gis3d_config_dsl_round_trips_default_and_populated() {
    semio_os_store_test_support::assert_dsl_round_trip(&GisTerrainWindowConfig::default());
    let populated = GisTerrainWindowConfig {
        camera_json: r#"{"position":[1.0,2.0,3.0]}"#.into(),
        brush: Some(TerrainBrushSettings { radius: 7, elevation_step_millimetres: 31, smooth_strength: 65 }),
        display: Some(TerrainDisplaySettings { mode: "slope".into(), ramp: "viridis".into(), sun_azimuth_degrees: 135, sun_altitude_degrees: 30 }),
    };
    semio_os_store_test_support::assert_dsl_round_trip(&populated);
    semio_os_store_test_support::assert_dsl_pack_equivalence(&populated);
}

/// 🔢️ Reads every number as one double, so a whole height is the same value with and without its decimal point.
fn numbers(value: &Value) -> Value {
    match value {
        Value::Number(number) => json!(number.as_f64()),
        Value::Array(items) => items.iter().map(numbers).collect(),
        Value::Object(fields) => Value::Object(fields.iter().map(|(key, value)| (key.clone(), numbers(value))).collect()),
        other => other.clone(),
    }
}

fn without_fit(camera_json: &str) -> Value {
    let mut camera: Value = serde_json::from_str(camera_json).expect("camera JSON");
    camera.as_object_mut().expect("camera object").remove("fit");
    camera
}

#[semio_framework_async_macros::async_test]
async fn a_window_keeps_its_display_choice_and_fit_view_restores_the_framing_camera() {
    use crate::artifact::editor::gis3d::commands::view::set_camera;
    use crate::context::{app, close, dispatch, render};
    use crate::artifact::editor::gis3d::{Gis3dCommand, Gis3dPlayApp};
    use semio_plugin::ArtifactEditor;

    let mut running = app().await;
    let document = running.snapshot().expect("document");
    let decode = |json: &str| semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<World3dScene>(json).expect("terrain scene");
    let framed = decode(&render(&mut running, GIS3D_PLAY_BODY_COMPOSITE).await);
    for (key, value) in [("mode", json!("slope")), ("ramp", json!("viridis")), ("sunAzimuthDegrees", json!(135)), ("sunAltitudeDegrees", json!(30))] {
        let mut args = Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&json!({ key: value }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()));
        let command = Gis3dPlayApp::command_from_action("configureTerrainDisplay", &mut args, &mut None).expect("display action");
        dispatch(&mut running, command).await;
    }
    dispatch(&mut running, Gis3dCommand::SetCamera(set_camera::SetCamera { camera_json: r#"{"position":[1.0,2.0,3.0]}"#.into() })).await;
    dispatch(&mut running, Gis3dCommand::FitTerrainView(crate::artifact::editor::gis3d::commands::view::fit_terrain_view::FitTerrainView {})).await;
    let fitted = decode(&render(&mut running, GIS3D_PLAY_BODY_COMPOSITE).await);
    let terrain: Value = serde_json::from_str(fitted.terrain_json.as_deref().expect("terrain lane")).expect("terrain JSON");
    assert_eq!([terrain["displayMode"].as_str(), terrain["colorRamp"].as_str()], [Some("slope"), Some("viridis")]);
    assert_eq!([terrain["sunAzimuthDegrees"].as_u64(), terrain["sunAltitudeDegrees"].as_u64()], [Some(135), Some(30)]);
    assert_eq!(without_fit(&fitted.camera_json), without_fit(&framed.camera_json));
    dispatch(&mut running, Gis3dCommand::SetCamera(set_camera::SetCamera { camera_json: r#"{"position":[4.0,5.0,6.0]}"#.into() })).await;
    dispatch(&mut running, Gis3dCommand::FitTerrainView(crate::artifact::editor::gis3d::commands::view::fit_terrain_view::FitTerrainView {})).await;
    let refitted = decode(&render(&mut running, GIS3D_PLAY_BODY_COMPOSITE).await);
    assert_eq!(without_fit(&refitted.camera_json), without_fit(&framed.camera_json));
    assert_ne!(refitted.camera_json, fitted.camera_json);
    assert_eq!(running.snapshot().expect("document after"), document);
    close(&mut running);
}

#[semio_framework_async_macros::async_test]
async fn gis3d_config_operation_backwards_restores_the_pre_operation_snapshot() {
    let base = GisTerrainWindowConfig::default();
    let operation = GisTerrainWindowConfigMutation::SetCamera(SetCamera { camera_json: r#"{"position":[1.0,2.0,3.0]}"#.into() });
    let next = semio_os_kernel::apply_diff_cold(operation.diff(&base).diff(), &base).expect("apply");
    assert_eq!(next.camera_json, r#"{"position":[1.0,2.0,3.0]}"#);
    let backwards = operation.inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(backwards, vec![GisTerrainWindowConfigMutation::SetCamera(SetCamera { camera_json: base.camera_json.clone() })]);
    assert_eq!(semio_os_kernel::apply_diff_cold(backwards[0].diff(&next).diff(), &next).expect("restore"), base);
}

#[semio_framework_async_macros::async_test]
async fn terrain_display_mutation_applies_reverses_and_refuses_the_shared_fixture_settings() {
    use semio_os_kernel::{OpBinary, OpText};

    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🗺️surface/🏔️terrain/🎨️display/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let base = GisTerrainWindowConfig { camera_json: "{}".into(), ..Default::default() };
    let settings = |row: &Value| TerrainDisplaySettings {
        mode: row["mode"].as_str().unwrap().into(),
        ramp: row["ramp"].as_str().unwrap().into(),
        sun_azimuth_degrees: row["sunAzimuthDegrees"].as_u64().unwrap() as u32,
        sun_altitude_degrees: row["sunAltitudeDegrees"].as_u64().unwrap() as u32,
    };
    for row in fixture["settings"]["accepted"].as_array().unwrap() {
        let operation = GisTerrainWindowConfigMutation::SetTerrainDisplay(SetTerrainDisplay { display: Some(settings(row)) });
        let next = semio_os_kernel::apply_diff_cold(operation.diff(&base).diff(), &base).expect("apply");
        assert_eq!(next.display, Some(settings(row)));
        assert_eq!(GisTerrainWindowConfigMutation::parse_op(&operation.print_op()).unwrap(), operation);
        assert_eq!(GisTerrainWindowConfigMutation::decode_op(&operation.encode_op().unwrap()).unwrap(), operation);
        let backwards = operation.inverse(&base).expect("inverse");
        assert_eq!(semio_os_kernel::apply_diff_cold(backwards[0].diff(&next).diff(), &next).expect("restore"), base);
    }
    for row in fixture["settings"]["rejected"].as_array().unwrap() {
        let operation = GisTerrainWindowConfigMutation::SetTerrainDisplay(SetTerrainDisplay { display: Some(settings(row)) });
        assert!(semio_os_kernel::apply_diff_cold(operation.diff(&base).diff(), &base).map_or(true, |next| next == base), "{row}");
    }
}

#[semio_framework_async_macros::async_test]
async fn terrain_brush_diff_applies_reverses_and_refuses_an_invalid_change() {
    use semio_os_kernel::{ColdDiffAlgebra, ColdMutationDiff, OpBinary, OpText};

    let base = GisTerrainWindowConfig { camera_json: "{}".into(), ..Default::default() };
    let brush = TerrainBrushSettings { radius: 7, elevation_step_millimetres: 31, smooth_strength: 65 };
    let operation = GisTerrainWindowConfigMutation::SetTerrainBrush(SetTerrainBrush { brush: Some(brush) });
    let leaf = <SetTerrainBrush as semio_os_kernel::MutationLeaf>::DESCRIPTOR;
    assert_eq!(leaf.semantic_kind, "set-terrain-brush");
    let payload_documents = <SetTerrainBrush as semio_os_kernel::MutationLeaf>::PAYLOAD_SCHEMA_DOCUMENTS;
    assert!(payload_documents.iter().any(|document| document.contains("/gisterrain/window/config/brush.json")));
    let outcome = operation.diff(&base);
    let next = semio_os_kernel::apply_diff_cold(outcome.diff(), &base).expect("apply brush diff");
    assert_eq!(next.brush, Some(brush));
    assert_eq!(next.camera_json, base.camera_json);
    assert_eq!(semio_os_kernel::apply_diff_cold(&outcome.diff().inverse(&base), &next).unwrap(), base);
    let reverse = operation.inverse(&base).unwrap();
    assert_eq!(semio_os_kernel::apply_diff_cold(reverse[0].diff(&next).diff(), &next).unwrap(), base);
    for mutation in std::iter::once(&operation).chain(&reverse) {
        assert_eq!(GisTerrainWindowConfigMutation::parse_op(&mutation.print_op()).unwrap(), *mutation);
        assert_eq!(GisTerrainWindowConfigMutation::decode_op(&mutation.encode_op().unwrap()).unwrap(), *mutation);
    }

    let camera = GisTerrainWindowConfigMutation::SetCamera(SetCamera { camera_json: "next".into() });
    let mut combined = outcome.diff().clone();
    combined.absorb(camera.diff(&base).diff().clone());
    let combined = semio_os_kernel::apply_diff_cold(&combined, &base).expect("apply combined diff");
    assert_eq!(combined.brush, Some(brush));
    assert_eq!(combined.camera_json, "next");

    let invalid_brush = TerrainBrushSettings { radius: 33, ..brush };
    let invalid_operation = GisTerrainWindowConfigMutation::SetTerrainBrush(SetTerrainBrush { brush: Some(invalid_brush) });
    let refused = invalid_operation.diff(&base);
    let semio_os_kernel::MutationAdmission::Refused(refused) = refused.admit() else { panic!("invalid brush was admitted") };
    assert_eq!(refused.messages()[0].target, ["brush"]);
    assert_eq!(refused.diff(), &GisTerrainWindowConfigDiff::default());

    let invalid = GisTerrainWindowConfigDiff::from(GisTerrainWindowConfigDelta {
        brush: Some(TerrainBrushChange { brush: Some(invalid_brush) }),
        ..Default::default()
    });
    assert_eq!(semio_os_kernel::apply_diff_cold(&invalid, &base).unwrap_err().target, vec!["brush"]);
}

#[semio_framework_async_macros::async_test]
async fn gis3d_config_operation_lines_round_trip() {
    semio_os_store_test_support::assert_op_line_round_trip(&GisTerrainWindowConfigMutation::SetCamera(SetCamera { camera_json: r#"{"position":[1.0,2.0,3.0]}"#.into() }));
}

fn block_on_terrain_window_config<F: std::future::Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let waker = std::task::Waker::noop();
    let mut context = std::task::Context::from_waker(waker);
    loop {
        match future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(output) => return output,
            std::task::Poll::Pending => std::thread::yield_now(),
        }
    }
}

#[test]
fn gis_terrain_window_config_isolates_two_registered_windows_and_reloads() {
    std::thread::Builder::new()
        .name("gis-terrain-window-config-law".into())
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            block_on_terrain_window_config(async {
                use crate::artifact::editor::gis3d::commands::view::set_camera;
                use crate::context::{Gis3dApp, app, close, dispatch_at, render_at};
                use crate::artifact::editor::gis3d::{Gis3dCommand, Gis3dPlayApp};
                use semio_plugin::{ArtifactEditor, PluginApp, ViewModel, ViewWindowInstance, WindowConfigOwner};

                let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🧪️tests/🧫️fixtures/🔬️window/🔣️.json")).expect("neutral Terrain window fixture");
                let left_id = fixture["leftWindowId"].as_str().expect("left window id");
                let right_id = fixture["rightWindowId"].as_str().expect("right window id");
                let roster = ViewModel { window_instances: [left_id, right_id].into_iter().map(|id| ViewWindowInstance { id: id.into(), window_kind_id: GisTerrainWindowConfigOwner::WINDOW_KIND_ID.into() }).collect(), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
                let mut left = roster.for_window_instance(left_id).expect("left context");
                let mut right = roster.for_window_instance(right_id).expect("right context");
                let brush = &fixture["brush"];
                let active_utility = brush["activeUtility"].as_str().expect("brush utility");
                left.active_utility_id = Some(active_utility.into());
                right.active_utility_id = Some(active_utility.into());
                let mut running = app().await;
                let mut reopened = app().await;
                let document_before = running.snapshot().expect("document before");
                let app_config_before = running.config_pack().await.expect("app config before");
                async fn generations(app: &mut Gis3dApp, left: &ViewModel, right: &ViewModel) -> [Option<u64>; 2] {
                    [
                        app.window_config_generation(left).await.expect("left generation"),
                        app.window_config_generation(right).await.expect("right generation"),
                    ]
                }
                let mut before = generations(&mut running, &left, &right).await;
                let advanced = |before: [Option<u64>; 2], after: [Option<u64>; 2], window_id| {
                    let target = [left_id, right_id].iter().position(|id| *id == window_id).expect("known window");
                    assert_eq!(before[1 - target], after[1 - target], "sibling generation changed: {before:?} → {after:?}");
                    assert!(after[target].is_some_and(|generation| before[target].is_none_or(|previous| generation > previous)),
                        "{window_id} did not advance: {before:?} → {after:?}");
                };

                for row in fixture["cases"].as_array().expect("cases") {
                    let window_id = row["windowId"].as_str().expect("case window");
                    let context = roster.for_window_instance(window_id).expect("case context");
                    let receipt = dispatch_at(&mut running, Gis3dCommand::SetCamera(set_camera::SetCamera { camera_json: row["cameraJson"].as_str().expect("camera").into() }), context).await;
                    assert_eq!(receipt.lanes.iter().filter(|lane| **lane == semio_plugin::app::TypedOperationResultLane::WindowConfig).count(), 1);
                    let after = generations(&mut running, &left, &right).await;
                    advanced(before, after, window_id);
                    before = after;
                }

                let settings = semio_framework_pack_json::parse(&brush["settings"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("brush settings");
                let mut args = Some(semio_framework_pack_json::to_dsl_value(&settings));
                let command = Gis3dPlayApp::command_from_action("configureTerrainBrush", &mut args, &mut None).expect("configure action");
                let brush_window = brush["windowId"].as_str().expect("brush window");
                let target = roster.for_window_instance(brush_window).expect("brush context");
                let receipt = dispatch_at(&mut running, command, target).await;
                assert_eq!(receipt.lanes.iter().filter(|lane| **lane == semio_plugin::app::TypedOperationResultLane::WindowConfig).count(), 1);
                advanced(before, generations(&mut running, &left, &right).await, brush_window);

                assert_eq!(running.snapshot().expect("document after"), document_before);
                let app_config_after = running.config_pack().await.expect("app config after");
                assert_eq!(app_config_after.pack, app_config_before.pack);
                assert_eq!(app_config_after.spr, app_config_before.spr);
                assert_eq!(running.window_transient_generation(&left).expect("left transient inventory"), None);
                assert_eq!(running.window_transient_generation(&right).expect("right transient inventory"), None);

                let left_json = render_at(&mut running, crate::artifact::editor::gis3d::modes::view::windows::terrain::GIS3D_PLAY_BODY_COMPOSITE, &left).await;
                let right_json = render_at(&mut running, crate::artifact::editor::gis3d::modes::view::windows::terrain::GIS3D_PLAY_BODY_COMPOSITE, &right).await;
                let decode_scene = |json: &str| semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<semio_plugin::World3dScene>(json).expect("terrain scene");
                let brush_action = |scene: &semio_plugin::World3dScene| {
                    serde_json::from_str::<serde_json::Value>(scene.interaction_json.as_deref().expect("brush interaction")).expect("brush action")["terrainBrush"].clone()
                };
                let left_scene = decode_scene(&left_json);
                let right_scene = decode_scene(&right_json);
                assert_eq!(left_scene.camera_json, fixture["cases"][0]["cameraJson"].as_str().expect("left expected"));
                assert_eq!(right_scene.camera_json, fixture["cases"][1]["cameraJson"].as_str().expect("right expected"));
                assert_eq!(numbers(&brush_action(&left_scene)), numbers(&brush["expectedTarget"]));
                assert_eq!(numbers(&brush_action(&right_scene)), numbers(&brush["expectedOther"]));

                let packs = running.window_config_packs().await.expect("window packs");
                assert_eq!(packs.len(), 2);
                for pack in packs {
                    semio_plugin::restore_fixture_window_config(&mut *reopened.0, pack, reopened.1.cx()).await.expect("reload window pack");
                }
                let reopened_left = decode_scene(&render_at(&mut reopened, crate::artifact::editor::gis3d::modes::view::windows::terrain::GIS3D_PLAY_BODY_COMPOSITE, &left).await);
                let reopened_right = decode_scene(&render_at(&mut reopened, crate::artifact::editor::gis3d::modes::view::windows::terrain::GIS3D_PLAY_BODY_COMPOSITE, &right).await);
                assert_eq!(reopened_left.camera_json, left_scene.camera_json);
                assert_eq!(reopened_right.camera_json, right_scene.camera_json);
                assert_eq!(numbers(&brush_action(&reopened_left)), numbers(&brush["expectedTarget"]));
                assert_eq!(numbers(&brush_action(&reopened_right)), numbers(&brush["expectedOther"]));

                close(&mut reopened);
                close(&mut running);
            })
        })
        .expect("spawn Terrain window config law")
        .join()
        .expect("Terrain window config law thread");
}
}
