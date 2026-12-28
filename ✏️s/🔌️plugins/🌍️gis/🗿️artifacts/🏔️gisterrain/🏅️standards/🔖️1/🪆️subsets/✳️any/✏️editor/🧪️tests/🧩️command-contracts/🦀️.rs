//! 🧪️ Exercises terrain commands through their public editor interfaces.

use semio_s_artifact_gis_gisterrain_editor as artifact;
#[path = "../🧰️context/🦀️.rs"]
mod context;

mod overlays {
use crate::artifact::editor::gis3d::commands::overlays::*;
use crate::artifact::schema::imported_map::ImportedMap;
use crate::artifact::GisTerrainSnapshot;
use semio_framework_value::DslValue;
use semio_plugin::NoConfig;
use crate::artifact::editor::gis3d::Gis3dPlayApp;
use crate::context;
use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, HistoryView, Media, MediaClass, MediaForm, MediaPayload, MediaType, MountedOwnerPolicyV1, artifact_app_laws};
use serde_json::Value;

const ROLES: [&str; 3] = ["positions", "routes", "regions"];
static HISTORY: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🗺️overlay-history/🔣️.json"));

fn intrinsic(json: &Value) -> DslValue {
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(
        &json.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject,
    ).unwrap())
}

fn map_json(document: &GisTerrainSnapshot) -> Value {
    serde_json::from_str(&document.imported_map.as_ref().unwrap().to_json().unwrap()).unwrap()
}

fn feature_ids(map: &Value) -> Value {
    Value::Array(ROLES.iter().map(|role| {
        Value::Array(map[*role].as_array().unwrap().iter().map(|item| item["id"].clone()).collect())
    }).collect())
}

#[semio_framework_async_macros::async_test]
async fn registered_overlay_edits_preserve_grid_and_replay_history() {
    let law: Value = serde_json::from_str(&HISTORY).unwrap();
    let app_manifest = context::gis3d_app_manifest_for_tests();
    for id in ["addOverlayPosition", "moveOverlayPosition"] {
        let action = app_manifest.definition.commands.iter().find(|command| command.id == id).unwrap();
        let latitude = action.args.iter().find(|arg| arg.id == "latitude").unwrap();
        assert_eq!(latitude.schema, semio_framework::ArgSchema::number(Some(-90.0), Some(90.0), None, false));
    }
    let mut app = context::app().await;
    let actor = artifact_app_laws::meta("local");
    let policy = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let medium = Media {
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector },
        payload: MediaPayload::Intrinsic { schema: "2d.map".into(), value: intrinsic(&law["map"]) },
    };
    context::import_media(&mut app, "map:in", medium, &actor).await;
    let initial = app.snapshot().unwrap();
    assert!(initial.elevation_source.is_some());
    assert_eq!(map_json(&initial), law["map"]);
    let mut revisions = vec![map_json(&initial)];
    for row in law["edits"].as_array().unwrap() {
        let mut meta = artifact_app_laws::meta("local");
        meta.view_state = Some(artifact_app_laws::receive_view_fixture(context::main_window_view(), artifact_app_laws::OriginalWorkFixture::stock()));
        context::invoke(&mut app, row["action"].as_str().unwrap(), Some(intrinsic(&row["args"])), &meta).await.unwrap();
        let receipt = artifact_app_laws::settle_registered_typed_operation(
            &mut *app.0, meta.instance_id, policy, &mut artifact_app_laws::fixture_identity(), app.1.cx(),
        ).await.unwrap();
        assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
        let snapshot = app.snapshot().unwrap();
        let map = map_json(&snapshot);
        assert_eq!(feature_ids(&map), row["ids"]);
        assert_eq!(map["source"], law["map"]["source"]);
        assert_eq!(snapshot.elevation_source, initial.elevation_source);
        assert_eq!(snapshot.mesh, initial.mesh);
        if row["action"] == "addOverlayPosition" { assert_eq!(map["positions"][1], law["marker"]); }
        if let Some(check) = row.get("check") {
            assert_eq!(map[check["role"].as_str().unwrap()][check["index"].as_u64().unwrap() as usize], check["record"]);
        }
        revisions.push(map);
    }
    for (verb, expected) in [
        ("undo", revisions.iter().rev().skip(1).collect::<Vec<_>>()),
        ("redo", revisions.iter().skip(1).collect::<Vec<_>>()),
    ] {
        for map in expected {
            context::history_verb(&mut app, verb).await;
            let snapshot = app.snapshot().unwrap();
            assert_eq!(&map_json(&snapshot), map);
            assert_eq!(snapshot.elevation_source, initial.elevation_source);
        }
    }
    context::close(&mut app);
}

#[test]
fn overlay_edit_refuses_invalid_geometry_and_duplicate_ids() {
    let law: Value = serde_json::from_str(&HISTORY).unwrap();
    let snapshot = GisTerrainSnapshot {
        imported_map: Some(ImportedMap::from_media_value(&intrinsic(&law["map"])).unwrap()),
        ..Default::default()
    };
    let history = HistoryView::empty();
    let view = ArtifactView::new(&snapshot, &history);
    let authored = GisTerrainSnapshot {
        elevation_source: crate::artifact::standards::v1::subsets::any::io::text::snapshot::default_terrain_document().elevation_source,
        ..snapshot.clone()
    };
    let authored_view = ArtifactView::new(&authored, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    for (action, cases, scenario) in [("addOverlayPosition", "invalid", &view), ("editOverlayShape", "invalidShapes", &view), ("addOverlayPosition", "invalidAuthored", &authored_view)] {
        for args in law[cases].as_array().unwrap() {
            let command = Gis3dPlayApp::command_from_action(action, &mut Some(intrinsic(args)), &mut None).unwrap();
            assert!(command.dispatch(scenario, &cfg).is_err(), "{args}");
        }
    }
}

}

mod exaggeration {
// 🧪️ Checks the exaggeration command against the language-agnostic fixture that the Ajv and mathjs cross-check also reads.

use crate::artifact::editor::gis3d::commands::exaggeration::*;
use crate::artifact::GisTerrainSnapshot;
use semio_plugin::{ArtifactView, ConfigView, NoConfig};
use semio_os_kernel as protocol;
use crate::context;
use crate::artifact::editor::gis3d::{ Gis3dCommand, Gis3dPlayApp, GIS3D_EXAGGERATION_MAXIMUM, GIS3D_EXAGGERATION_MINIMUM, GIS3D_EXAGGERATION_STAGED_DEFAULT};
use crate::artifact::mutations::GisTerrainMutation;
use semio_framework::ArgSchema;
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactEditor, HistoryView};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎮️commands/🏔️exaggeration/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()
}

fn action(json: &Value) -> Option<DslValue> {
    Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&json.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()))
}

#[test]
fn every_fixture_case_becomes_one_invertible_exaggeration_edit() {
    use protocol::ColdMutation;
    let fixture = fixture();
    let before = GisTerrainSnapshot::default();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&before, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    for case in fixture["cases"].as_array().unwrap() {
        let expected = case["exaggeration"].as_f64().unwrap();
        let command = Gis3dPlayApp::command_from_action("setExaggeration", &mut action(&case["action"]), &mut None).unwrap();
        assert!(matches!(&command, Gis3dCommand::SetExaggeration(payload) if payload.exaggeration == expected), "{case}");
        let emit = command.dispatch(&doc, &cfg).unwrap();
        let [mutation] = emit.artifact_mutations.as_slice() else { panic!("expected one artifact mutation: {case}") };
        assert!(matches!(mutation, GisTerrainMutation::ChangeExaggeration(change) if change.new_exaggeration == expected), "{case}");
        let next = protocol::apply_diff_cold(&mutation.diff(&before).into_parts().0, &before).unwrap();
        assert_eq!(next.exaggeration, expected, "{case}");
        let heights = fixture["heightsMillimetres"].as_array().unwrap().iter().map(|height| (height.as_f64().unwrap() * next.exaggeration).round());
        assert_eq!(heights.collect::<Vec<_>>(), case["scaledMillimetres"].as_array().unwrap().iter().map(|scaled| scaled.as_f64().unwrap()).collect::<Vec<_>>(), "{case}");
    }
}

#[test]
fn every_out_of_range_factor_is_refused_with_a_localized_notice_and_no_edit() {
    use protocol::ColdMutation;
    let fixture = fixture();
    let before = GisTerrainSnapshot::default();
    assert_eq!(before.exaggeration, fixture["bounds"]["absent"].as_f64().unwrap());
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&before, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    for case in fixture["outOfRange"].as_array().unwrap() {
        let command = Gis3dPlayApp::command_from_action("setExaggeration", &mut action(case), &mut None).unwrap();
        let Err(fault) = command.dispatch(&doc, &cfg) else { panic!("out of range: {case}") };
        assert!(Gis3dPlayApp::fault_notices().iter().any(|(code, _)| *code == fault.code.0), "{case}");
        let mutation = GisTerrainMutation::ChangeExaggeration(crate::artifact::mutations::change_exaggeration::ChangeExaggeration { new_exaggeration: case["value"].as_f64().unwrap() });
        assert_eq!(mutation.diff(&before).messages().len(), 1, "{case}");
        assert!(mutation.diff(&before).diff().exaggeration.is_none(), "{case}");
    }
}

#[test]
fn the_slider_range_and_the_absent_default_are_the_fixture_bounds() {
    let bounds = &fixture()["bounds"];
    assert_eq!(GIS3D_EXAGGERATION_MINIMUM, bounds["minimum"].as_f64().unwrap());
    assert_eq!(GIS3D_EXAGGERATION_MAXIMUM, bounds["maximum"].as_f64().unwrap());
    assert_eq!(GIS3D_EXAGGERATION_STAGED_DEFAULT, bounds["staged"].as_f64().unwrap());
    let manifest = context::gis3d_app_manifest_for_tests();
    let slider = manifest.definition.commands.iter().find(|command| command.id == "setExaggeration").unwrap().args.iter().find(|arg| arg.id == "value").unwrap();
    assert_eq!(slider.schema, ArgSchema::number(Some(GIS3D_EXAGGERATION_MINIMUM), Some(GIS3D_EXAGGERATION_MAXIMUM), None, false));
    let absent = Gis3dPlayApp::command_from_action("setExaggeration", &mut action(&serde_json::json!({})), &mut None).unwrap();
    assert!(matches!(absent, Gis3dCommand::SetExaggeration(payload) if payload.exaggeration == bounds["absent"].as_f64().unwrap()));
}

}

mod create_grid {
    use crate::artifact::editor::gis3d::commands::elevation_source::create_elevation_grid::*;
    use semio_framework_value::DslValue;
    use crate::artifact::editor::gis3d::Gis3dPlayApp;
    use crate::context;
    use semio_framework_pack_json::{JsonMemberPolicy, from_json_str};
    use semio_plugin::ArtifactEditor as _;
    use serde_json::Value;

    #[semio_framework_async_macros::async_test]
    async fn creating_a_flat_grid_publishes_and_replays_only_the_elevation_source() {
        let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎮️commands/🏔️elevation-source/➕️create-grid/🧪️tests/🔣️.json")).unwrap();
        let args = |key: &str| from_json_str::<DslValue>(&fixture[key].to_string(), JsonMemberPolicy::Reject).unwrap();
        assert!(CreateElevationGrid::from_action(&args("invalidOrder")).is_err());
        assert!(CreateElevationGrid::from_action(&args("invalidHeight")).is_err());
        let command = Gis3dPlayApp::command_from_action("createElevationGrid", &mut Some(args("command")), &mut None).unwrap();
        let mut app = context::app().await;
        let before = app.snapshot().unwrap();
        let receipt = context::dispatch(&mut app, command).await;
        assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
        let after = app.snapshot().unwrap();
        let grid = after.elevation_source.as_ref().unwrap();
        let expected = &fixture["expected"];
        assert_eq!(grid.bounds, serde_json::from_value::<[f64; 4]>(expected["bounds"].clone()).unwrap());
        assert_eq!(grid.rows_millimetres.len(), expected["rows"].as_u64().unwrap() as usize);
        assert!(grid.rows_millimetres.iter().all(|row| row.len() == expected["columns"].as_u64().unwrap() as usize
            && row.iter().all(|height| i64::from(*height) == expected["heightMillimetres"].as_i64().unwrap())));
        assert_eq!(after.imported_map, before.imported_map);
        context::history_verb(&mut app, "undo").await;
        assert_eq!(app.snapshot().unwrap(), before);
        context::history_verb(&mut app, "redo").await;
        assert_eq!(app.snapshot().unwrap(), after);
        context::close(&mut app);
    }
}

mod contours {
    use crate::artifact::editor::gis3d::{Gis3dCommand, commands::contours::GenerateTerrainContours, modes::view::windows::terrain::GIS3D_PLAY_BODY_COMPOSITE};
    use crate::context;
    use semio_framework_value::DslValue;
    fn generated_route(route: &DslValue) -> bool {
        matches!(route.get("semioTerrainContour"), Some(DslValue::Bool(true))) && route.get("id").and_then(DslValue::as_str).is_some_and(|id| id.starts_with("terrain-contour-"))
    }
    #[semio_framework_async_macros::async_test]
    async fn mounted_terrain_contours_regenerate_and_undo_as_one_overlay_mutation() {
        let mut app = context::app().await;
        let before = app.snapshot().unwrap();
        let command = |interval_metres| Gis3dCommand::GenerateTerrainContours(GenerateTerrainContours { interval_metres });
        let receipt = context::dispatch(&mut app, command(50.0)).await;
        assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
        let after = app.snapshot().unwrap();
        let prior_map = before.imported_map.as_ref().unwrap();
        let map = after.imported_map.as_ref().unwrap();
        assert_eq!(map.positions, prior_map.positions);
        assert_eq!(map.regions, prior_map.regions);
        assert_eq!(map.properties, prior_map.properties);
        assert_eq!(map.routes.iter().filter(|route| !generated_route(route)).cloned().collect::<Vec<_>>(), prior_map.routes);
        assert!(map.routes.iter().any(generated_route));
        assert_eq!(after.elevation_source, before.elevation_source);
        let body = context::render(&mut app, GIS3D_PLAY_BODY_COMPOSITE).await;
        let scene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<semio_plugin::World3dScene>(&body).unwrap();
        let world: serde_json::Value = serde_json::from_str(scene.terrain_json.as_deref().unwrap()).unwrap();
        for route in map.routes.iter().filter(|route| generated_route(route)) {
            let id = route.get("id").and_then(DslValue::as_str).unwrap();
            assert!(world["overlays"]["routes"].as_array().unwrap().iter().any(|route| route["id"] == id));
        }
        let receipt = context::dispatch(&mut app, command(50.0)).await;
        assert!(!receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
        assert_eq!(app.snapshot().unwrap(), after);
        context::dispatch(&mut app, command(100.0)).await;
        let regenerated = app.snapshot().unwrap();
        assert_ne!(regenerated, after);
        context::history_verb(&mut app, "undo").await;
        assert_eq!(app.snapshot().unwrap(), after);
        context::history_verb(&mut app, "undo").await;
        assert_eq!(app.snapshot().unwrap(), before);
        context::history_verb(&mut app, "redo").await;
        assert_eq!(app.snapshot().unwrap(), after);
        context::close(&mut app);
    }
}

mod declarations {
#[test]
fn the_editor_declares_every_listed_shortcut_once() {
    let listed: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/⌨️shortcuts/🔣️.json")).unwrap();
    let definition = crate::artifact::editor::gis3d::create_gis3d_app();
    for case in listed.as_array().unwrap() {
        let keys = case["keys"].as_str().unwrap();
        let bound: Vec<_> = definition.keybindings.iter().filter(|binding| binding.keys == keys).collect();
        assert_eq!(bound.len(), 1, "{keys}");
        assert_eq!(bound[0].action.action, case["action"].as_str().unwrap(), "{keys}");
        let args = bound[0].action.args.as_ref().map(|args| serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(args)).unwrap());
        assert_eq!(args.unwrap_or(serde_json::Value::Null), case["args"], "{keys}");
    }
}

/// 🎨️ Everything the command panel offers can be run from there: an input that no form asks for is never a required one.
#[test]
fn the_palette_offers_only_what_a_person_can_fill_in() {
    let definition = crate::artifact::editor::gis3d::create_gis3d_app();
    let actions = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window).into_iter().map(|action| (action.id.clone(), action.in_palette, action.args.clone())).collect::<Vec<_>>());
    let commands = definition.commands.iter().map(|command| (command.id.clone(), command.in_palette, command.args.clone()));
    for (id, _, args) in actions.chain(commands).filter(|(_, in_palette, _)| *in_palette) {
        for arg in args.iter().filter(|arg| arg.required && arg.default.is_none()) {
            assert!(!matches!(arg.presentation, Some(semio_plugin::ArgPresentation::Hidden)), "{id} needs {} and no form asks for it", arg.id);
        }
    }
}

}

mod grading {
    use crate::artifact::editor::gis3d::commands::grade_region::GradeTerrainRegion;
    #[semio_framework_async_macros::async_test]
    async fn grading_the_demo_region_keeps_the_map_and_is_undoable() {
        use crate::artifact::editor::gis3d::Gis3dCommand;
        use crate::context;

        let mut app = context::app().await;
        let before = app.snapshot().unwrap();
        let command = Gis3dCommand::GradeTerrainRegion(GradeTerrainRegion { id: "g_sart_tilman".into(), height_millimetres: 300_000, column: None, row: None, stroke: None });
        let receipt = context::dispatch(&mut app, command).await;
        assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
        let after = app.snapshot().unwrap();
        assert_ne!(after.elevation_source, before.elevation_source);
        assert_eq!(after.imported_map, before.imported_map);
        context::history_verb(&mut app, "undo").await;
        assert_eq!(app.snapshot().unwrap(), before);
        context::close(&mut app);
    }
}
