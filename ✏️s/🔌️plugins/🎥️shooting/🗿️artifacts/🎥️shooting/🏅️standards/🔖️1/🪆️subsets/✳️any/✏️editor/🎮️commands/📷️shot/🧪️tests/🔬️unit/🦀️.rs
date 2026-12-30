#[allow(unused_imports)]
use crate::{editor::shooting::config::ShootingConfig, editor::shooting::config::ShootingConfigMutation};
#[allow(unused_imports)]
use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
#[allow(unused_imports)]
use crate::mutations::change_shot_format::ChangeShotFormat;
#[allow(unused_imports)]
use crate::mutations::change_shot_height::ChangeShotHeight;
#[allow(unused_imports)]
use crate::mutations::change_shot_shape::ChangeShotShape;
#[allow(unused_imports)]
use crate::mutations::change_shot_width::ChangeShotWidth;
#[allow(unused_imports)]
use crate::mutations::create_shot::CreateShot;
#[allow(unused_imports)]
use crate::mutations::rename_shot::RenameShot;
#[allow(unused_imports)]
use crate::mutations::set_active_shot::SetActiveShot as SetActiveShotMutation;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
#[allow(unused_imports)]
use crate::ShootingShot;
#[allow(unused_imports)]
use semio_framework_pack_json::json;
#[allow(unused_imports)]
use semio_framework_pack_json::Value;
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::shooting::commands::shot::*;
use crate::editor::shooting::unit_tests::context::{dispatch, shooting_app};
use crate::editor::shooting::ShootingCommand;

#[test]
fn restored_identity_uses_the_admitted_command_across_worker_restarts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🔣️recovered-identities.json")).unwrap();
    let admissions = &fixture["shotAdmissions"];
    let snapshot = crate::empty_shooting_snapshot();
    let history = semio_plugin::HistoryView::empty();
    let config = ShootingConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let payload = add_shot::AddShot { format: "svg".into(), shape: "rectangle".into(), sheet: None };
    for row in admissions["rows"].as_array().unwrap() {
        for generation in [1, 2] {
            let operation = semio_plugin::AppOperationContext {
                app_instance_id: generation,
                parent_document_id: admissions["document"].as_str().unwrap().into(),
                operation_id: 1,
                generation: u64::from(generation),
                canonical_base_revision: [0; 32],
                retained: Default::default(),
                authoring_seed: row["seed"].as_str().unwrap().into(),
            };
            let doc = ArtifactView::with_operation(&snapshot, &history, operation);
            let emit = add_shot::handle(&payload, &doc, &cfg, &mut ShootingDispatchCtx::default()).unwrap();
            let [ShootingMutation::CreateSavedCamera(camera), ShootingMutation::CreateShot(shot), ..] = emit.artifact_mutations.as_slice() else {
                panic!("expected an authored camera and shot");
            };
            assert_eq!(camera.saved_camera.id, row["camera"].as_str().unwrap());
            assert_eq!(shot.shot.id, row["shot"].as_str().unwrap());
            assert_eq!(shot.shot.camera_id.as_deref(), Some(camera.saved_camera.id.as_str()));
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn set_active_shot_label_patches_active_shot() {
    let mut app = shooting_app().await;
    dispatch(&mut app, ShootingCommand::SetActiveShotLabel(set_active_shot_label::SetActiveShotLabel { value: "Hero Shot".into() })).await;
    assert_eq!(crate::active_shot(&app.snapshot().expect("snapshot")).unwrap().label, "Hero Shot");
}

#[semio_framework_async_macros::async_test]
async fn add_shot_action_appends_shot() {
    let mut app = shooting_app().await;
    dispatch(&mut app, ShootingCommand::AddShot(add_shot::AddShot { format: "svg".into(), shape: "ellipse".into(), sheet: None })).await;
    assert!(app.snapshot().expect("snapshot").shots.iter().any(|shot| shot.format == "svg" && shot.shape == "ellipse"));
}

#[semio_framework_async_macros::async_test]
async fn set_active_shot_updates_fixture() {
    let mut app = shooting_app().await;
    let second_id = app.snapshot().expect("snapshot").shots.get(1).map(|shot| shot.id.clone()).expect("second shot");
    dispatch(&mut app, ShootingCommand::SetActiveShot(set_active_shot::SetActiveShot { shot_id: Some(second_id.clone()) })).await;
    assert_eq!(app.snapshot().expect("snapshot").active_shot_id, second_id);
}

/// 👆️ LAW: the activation of a shot row is one edit that also ends a multi-selection; choosing the active shot records none.
#[semio_framework_async_macros::async_test]
async fn activating_a_shot_is_one_edit_and_ends_the_selection() {
    let mut app = shooting_app().await;
    let shots: Vec<String> = app.snapshot().expect("snapshot").shots.iter().map(|shot| shot.id.clone()).collect();
    dispatch(&mut app, ShootingCommand::ToggleShotSelection(toggle_shot_selection::ToggleShotSelection { shot_ids: vec![shots[1].clone()] })).await;
    let switched = dispatch(&mut app, ShootingCommand::SetActiveShot(set_active_shot::SetActiveShot { shot_id: Some(shots[1].clone()) })).await;
    assert!(switched.edited_document());
    assert_eq!(app.snapshot().expect("snapshot").active_shot_id, shots[1]);
    assert!(app.stores.presence_store.local().selected_shot_ids.is_empty());
    let again = dispatch(&mut app, ShootingCommand::SetActiveShot(set_active_shot::SetActiveShot { shot_id: Some(shots[1].clone()) })).await;
    assert!(!again.edited_document(), "choosing the active shot again records nothing");
}

#[semio_framework_async_macros::async_test]
async fn inspector_edits_reach_the_exported_drawing_and_camera() {
    use crate::editor::shooting::commands::export::export_active_shot::ExportActiveShot;
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎮️commands/📷️shot/🧪️tests/🧫️fixtures/🔢️field-values.json")).expect("drawing settings");
    let mut app = shooting_app().await;
    dispatch(&mut app, ShootingCommand::AddShot(add_shot::AddShot { format: "svg".into(), shape: "rectangle".into(), sheet: None })).await;
    let shot_id = app.snapshot().expect("snapshot").active_shot_id.clone();
    for key in ["drawing", "camera", "poseFields"] {
        for (field, v) in fixture[key].as_object().expect("field map") {
            let value = v.as_str().map_or_else(|| v.to_string(), str::to_owned);
            dispatch(&mut app, ShootingCommand::PatchShots(patch_shots::PatchShots { shot_ids: vec![shot_id.clone()], field: field.clone(), value })).await;
        }
    }
    let result = dispatch(&mut app, ShootingCommand::ExportActiveShot(ExportActiveShot {})).await;
    let semio_plugin::Effect::IconRenderExport { items } = &result.requested_effects[0] else { panic!("SVG export effect") };
    let request: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&items[0].request)).expect("independent export request oracle");
    assert_eq!(request["fit"]["enabled"], false);
    let edited = items[0].filename.clone();
    let all = dispatch(&mut app, ShootingCommand::ExportAllShots(crate::editor::shooting::commands::export::export_all_shots::ExportAllShots {})).await;
    let semio_plugin::Effect::IconRenderExport { items } = &all.requested_effects[0] else { panic!("all-shot SVG and PNG export effect") };
    assert!(items.len() > 1);
    for item in items {
        let request: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&item.request)).expect("sibling export request");
        assert_eq!(request["fit"]["enabled"], item.filename != edited, "fit for {}", item.filename);
    }
    for (field, key) in [("position", "expectedPosition"), ("target", "expectedTarget"), ("up", "expectedUp")] {
        for (actual, expected) in request["camera"][field].as_array().expect("coordinates").iter().zip(fixture[key].as_array().expect("expected coordinates")) {
            assert_eq!(actual.as_f64(), expected.as_f64());
        }
    }
    for key in ["drawing", "camera"] {
        for (field, expected) in fixture[key].as_object().expect("fields") {
            let actual = &request[key][field];
            if let Some(number) = expected.as_f64() {
                assert_eq!(actual.as_f64(), Some(number), "{field}");
            } else {
                assert_eq!(actual, expected, "{field}");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn editing_an_uncaptured_shot_keeps_the_camera_with_that_shot() {
    let mut app = shooting_app().await;
    let base = app.snapshot().expect("snapshot");
    let target_id = base.active_shot_id.clone();
    assert!(crate::active_shot(&base).unwrap().camera_id.is_none());
    dispatch(&mut app, ShootingCommand::PatchShots(patch_shots::PatchShots {
        shot_ids: vec![target_id.clone()],
        field: "projection".into(),
        value: "orthographic".into(),
    })).await;
    let edited = app.snapshot().expect("edited snapshot");
    let selected = edited.shots.iter().find(|shot| shot.id == target_id).unwrap();
    let camera = edited.saved_cameras.iter().find(|camera| Some(&camera.id) == selected.camera_id.as_ref()).unwrap();
    assert_eq!(camera.camera.projection.as_deref(), Some("orthographic"));
    assert_eq!(selected.auto_fit, None);
    dispatch(&mut app, ShootingCommand::PatchShots(patch_shots::PatchShots {
        shot_ids: vec![target_id.clone()],
        field: "fov".into(),
        value: "42".into(),
    })).await;
    let current = app.snapshot().expect("orthographic shot");
    assert_eq!(crate::active_shot(&current).unwrap().auto_fit, None);
    for (actual, original) in edited.shots.iter().zip(&base.shots) {
        if original.id != target_id {
            assert_eq!(actual, original);
        }
    }
}

/// 🎬️ The language-neutral cases of the shot list, sheet and style commands.
fn shot_cases() -> serde_json::Value {
    serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🧫️shot-commands/🔣️.json")).expect("neutral shot command cases")
}

fn texts(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("list").iter().map(|item| item.as_str().expect("text").to_owned()).collect()
}

#[semio_framework_async_macros::async_test]
async fn shot_list_commands_match_the_neutral_cases() {
    let cases = shot_cases();
    for group in ["delete", "move", "duplicate"] {
        for case in cases[group].as_array().expect("cases") {
            let mut app = shooting_app().await;
            dispatch(&mut app, ShootingCommand::AddShot(add_shot::AddShot { format: "svg".into(), shape: "rectangle".into(), sheet: None })).await;
            let ids: Vec<String> = app.snapshot().expect("snapshot").shots.iter().map(|shot| shot.id.clone()).collect();
            let names = texts(&cases["shots"]);
            assert_eq!(ids.len(), names.len());
            let id = |name: &str| ids[names.iter().position(|entry| entry == name).expect("named shot")].clone();
            let shot_ids: Vec<String> = texts(&case["shotIds"]).iter().map(|name| id(name)).collect();
            if let Some(active) = case["active"].as_str() {
                dispatch(&mut app, ShootingCommand::SetActiveShot(set_active_shot::SetActiveShot { shot_id: Some(id(active)) })).await;
            }
            let command = match group {
                "delete" => ShootingCommand::DeleteShots(delete_shots::DeleteShots { shot_ids }),
                "move" => ShootingCommand::MoveShots(move_shots::MoveShots { shot_ids, direction: case["direction"].as_str().expect("direction").to_owned() }),
                _ => ShootingCommand::DuplicateShots(duplicate_shots::DuplicateShots { shot_ids }),
            };
            dispatch(&mut app, command).await;
            let snapshot = app.snapshot().expect("snapshot");
            let labels: Vec<String> = {
                let original = shooting_app().await.snapshot().expect("snapshot").shots.iter().map(|shot| shot.label.clone()).collect::<Vec<_>>();
                original.into_iter().chain(["Shot 3".to_owned()]).collect()
            };
            let name = |shot: &ShootingShot| match ids.iter().position(|entry| entry == &shot.id) {
                Some(index) => names[index].clone(),
                None => names[labels.iter().position(|label| shot.label == format!("{label} (2)")).expect("copy of a known shot")].clone() + "2",
            };
            let order: Vec<String> = snapshot.shots.iter().map(name).collect();
            assert_eq!(order, texts(&case["order"]), "{}", case["name"]);
            if let Some(active) = case["expectActive"].as_str() {
                assert_eq!(snapshot.active_shot_id, if active.is_empty() { String::new() } else { id(active) }, "{}", case["name"]);
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn sheet_fields_and_new_shots_match_the_neutral_cases() {
    let cases = shot_cases();
    let rows = cases["sheet"]["cases"].as_array().expect("cases");
    for case in rows {
        let mut app = shooting_app().await;
        dispatch(&mut app, ShootingCommand::AddShot(add_shot::AddShot { format: "svg".into(), shape: "rectangle".into(), sheet: None })).await;
        let shot = crate::active_shot(&app.snapshot().expect("snapshot")).expect("new shot").clone();
        let expected = &cases["newShot"];
        assert_eq!((u64::from(shot.width), u64::from(shot.height)), (expected["width"].as_u64().unwrap(), expected["height"].as_u64().unwrap()));
        assert_eq!((shot.format.as_str(), shot.auto_fit), (expected["format"].as_str().unwrap(), expected["autoFit"].as_bool()));
        assert_eq!((shot.drawing.clone(), shot.resolution, shot.scale), (None, None, None));
        dispatch(&mut app, ShootingCommand::PatchShots(patch_shots::PatchShots { shot_ids: vec![shot.id.clone()], field: case["field"].as_str().unwrap().into(), value: case["value"].as_str().unwrap().into() })).await;
        let edited = app.snapshot().expect("snapshot").shots.into_iter().find(|entry| entry.id == shot.id).expect("edited shot");
        assert_eq!((u64::from(edited.width), u64::from(edited.height)), (case["width"].as_u64().unwrap(), case["height"].as_u64().unwrap()), "{}", case["name"]);
        assert_eq!((edited.resolution, edited.scale), (case["resolution"].as_f64(), case["scale"].as_f64()), "{}", case["name"]);
    }
    let shot = ShootingShot { id: "s".into(), label: "S".into(), width: 1200, height: 900, format: "svg".into(), shape: "rectangle".into(), background: None, drawing: None, camera_id: None, auto_fit: None, resolution: None, scale: None, sources: None, section: None };
    for case in cases["sheet"]["refused"].as_array().expect("refused") {
        let outcome = sheet_mutations(&shot, case["field"].as_str().unwrap(), case["value"].as_str().unwrap()).expect("sheet field");
        assert!(outcome.is_err(), "{case}");
    }
}

#[test]
fn a_new_resolution_keeps_the_exact_paper_size() {
    for case in shot_cases()["sheetSizes"]["resolutions"].as_array().expect("resolutions") {
        let size = |key: &str| u32::try_from(case[key].as_u64().unwrap()).unwrap();
        let shot = ShootingShot { id: "s".into(), label: "S".into(), width: size("width"), height: size("height"), format: "svg".into(), shape: "rectangle".into(), background: None, drawing: None, camera_id: None, auto_fit: None, resolution: case["resolution"].as_f64(), scale: None, sources: None, section: None };
        let mut measured = (shot.width, shot.height);
        for mutation in sheet_mutations(&shot, "resolution", &case["next"].to_string()).expect("sheet field").expect("valid resolution") {
            match mutation {
                ShootingMutation::ChangeShotWidth(change) => measured.0 = change.new_width,
                ShootingMutation::ChangeShotHeight(change) => measured.1 = change.new_height,
                _ => {}
            }
        }
        assert_eq!(measured, (size("nextWidth"), size("nextHeight")), "{case}");
    }
}

#[test]
fn style_presets_match_the_neutral_cases() {
    let cases = shot_cases();
    let rows = cases["styles"].as_array().expect("styles");
    assert_eq!(rows.iter().map(|row| row["preset"].as_str().unwrap()).collect::<Vec<_>>(), STYLE_PRESETS);
    for row in rows {
        let drawing = style_preset(row["preset"].as_str().unwrap()).expect("preset").apply(None).expect("drawing");
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&drawing)).expect("independent drawing oracle");
        for (key, expected) in row["sets"].as_object().expect("sets") {
            assert_eq!(actual[key].as_f64(), expected.as_f64(), "{key}");
            if expected.as_f64().is_none() {
                assert_eq!(&actual[key], expected, "{key}");
            }
        }
    }
    assert!(style_preset("custom").is_none());
}

#[test]
fn section_presets_place_the_plane_in_the_world_box_of_the_model() {
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎮️commands/📷️shot/🧪️tests/🧫️fixtures/🔪️section-presets.json")).expect("section presets");
    assert_eq!(fixture["planHeight"].as_f64(), Some(SECTION_PLAN_HEIGHT));
    let numbers = |value: &serde_json::Value| value.as_array().expect("numbers").iter().map(|number| number.as_f64().expect("number")).collect::<Vec<_>>();
    let close = |actual: &[f64], expected: &serde_json::Value, name: &str| {
        for (index, (actual, expected)) in actual.iter().zip(numbers(expected)).enumerate() {
            assert!((actual - expected).abs() < 1e-9, "{name} at {index}: {actual} != {expected}");
        }
    };
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let asset: crate::ShootingAsset = semio_framework_pack_json::from_json_str(&case["asset"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("asset");
        let world = asset_world_bounds(numbers(&case["local"]).try_into().expect("box"), &asset);
        close(&world, &case["world"], name);
        let (origin, normal) = section_preset(case["preset"].as_str().expect("preset"), world, case["height"].as_f64().unwrap_or(SECTION_PLAN_HEIGHT)).expect("known preset");
        close(&origin, &case["origin"], name);
        close(&normal, &case["normal"], name);
    }
}

#[test]
fn drop_moves_follow_the_shared_fixture() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️drop-shots/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let strings = |key: &str| case[key].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>();
        let mut order: Vec<String> = strings("order").iter().map(|id| (*id).to_owned()).collect();
        for (id, to_index) in drop_shots::drop_moves(&strings("order"), &strings("moved"), case["target"].as_str().unwrap(), case["after"].as_bool().unwrap()) {
            let from = order.iter().position(|row| *row == id).unwrap();
            let row = order.remove(from);
            order.insert(to_index, row);
        }
        assert_eq!(order, strings("expected"), "{}", case["name"]);
    }
}
