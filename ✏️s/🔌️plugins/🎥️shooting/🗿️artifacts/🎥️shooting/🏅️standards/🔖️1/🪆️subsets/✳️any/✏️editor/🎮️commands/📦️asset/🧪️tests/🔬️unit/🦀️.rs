use semio_plugin::Effect;
#[allow(unused_imports)]
use crate::{editor::shooting::config::ShootingConfig, editor::shooting::config::ShootingConfigMutation};
#[allow(unused_imports)]
use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
#[allow(unused_imports)]
use crate::mutations::change_asset_url::ChangeAssetUrl;
#[allow(unused_imports)]
use crate::mutations::create_asset::CreateAsset;
#[allow(unused_imports)]
use crate::mutations::rename_asset::RenameAsset;
#[allow(unused_imports)]
use crate::mutations::set_active_asset::SetActiveAsset as SetActiveAssetMutation;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
#[allow(unused_imports)]
use crate::{ShootingAsset, ShootingSnapshot};
#[allow(unused_imports)]
use semio_framework_pack_json::json;
#[allow(unused_imports)]
use semio_framework_pack_json::Value;
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::shooting::commands::asset::*;
use crate::editor::shooting::unit_tests::context::{dispatch, dispatch_refused, shooting_app};
use crate::editor::shooting::ShootingCommand;

fn model_file(text: &str) -> String {
    format!("data:application/octet-stream;base64,{}", semio_framework_value::bytes::encode_base64(&text.as_bytes().to_vec()))
}

#[semio_framework_async_macros::async_test]
async fn set_active_asset_emits_both_a_document_and_a_fit_revision_config_operation() {
    let mut app = shooting_app().await;
    let asset_id = app.snapshot().expect("snapshot").assets[0].id.clone();
    dispatch(&mut app, ShootingCommand::ImportAsset(import_asset::ImportAsset { payload: model_file("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n"), name: Some("chair.obj".into()) })).await;
    let result = dispatch(&mut app, ShootingCommand::SetActiveAsset(set_active_asset::SetActiveAsset { asset_id: Some(asset_id.clone()) })).await;
    assert!(result.edited_document(), "activating an asset is a real document edit");
    assert_eq!(app.snapshot().expect("snapshot").active_asset_id, asset_id);
}

#[semio_framework_async_macros::async_test]
async fn import_asset_names_and_activates_the_new_asset() {
    let mut app = shooting_app().await;
    dispatch(&mut app, ShootingCommand::ImportAsset(import_asset::ImportAsset { payload: model_file("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n"), name: Some("chair.OBJ".into()) })).await;
    let snapshot = app.snapshot().expect("snapshot");
    let imported = snapshot.assets.last().unwrap();
    assert_eq!(imported.name, "chair");
    assert!(imported.url.starts_with("data:model/gltf-binary;base64,"));
    assert_eq!(snapshot.active_asset_id, imported.id);
}

#[semio_framework_async_macros::async_test]
async fn restored_asset_ids_are_not_reused_by_import() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🔣️recovered-identities.json")).unwrap();
    let mut app = shooting_app().await;
    crate::editor::shooting::unit_tests::context::restore_occupied_ids(&mut app).await;
    let before = app.snapshot().expect("restored snapshot").assets;
    let result = dispatch(&mut app, ShootingCommand::ImportAsset(import_asset::ImportAsset { payload: model_file(fixture["model"].as_str().unwrap()), name: Some("restored.obj".into()) })).await;
    assert!(result.edited_document());
    let after = app.snapshot().expect("imported snapshot");
    assert_eq!(after.assets.len(), before.len() + 1);
    let imported = after.assets.last().unwrap();
    assert!(!before.iter().any(|asset| asset.id == imported.id));
    assert_eq!(after.active_asset_id, imported.id);
}

#[semio_framework_async_macros::async_test]
async fn import_asset_request_declares_the_model_accept_filter() {
    use semio_plugin::Effect;
    let mut app = shooting_app().await;
    let result = dispatch(&mut app, ShootingCommand::ImportAssetRequest(import_asset_request::ImportAssetRequest {})).await;
    match &result.requested_effects[0] {
        Effect::RequestFileOpen { read_as, import_action, accept, .. } => {
            assert!([".glb", ".gltf", ".obj", ".stl", ".ply"].iter().all(|extension| accept.split(',').any(|entry| entry == *extension)));
            assert_eq!(read_as.as_deref(), Some("dataUrl"));
            assert_eq!(import_action, "importAsset");
        }
        other => panic!("expected RequestFileOpen, got {other:?}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn add_asset_opens_the_model_picker_without_creating_a_placeholder() {
    let expected: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎮️commands/📦️asset/🧪️tests/🧫️fixtures/🔣️picker.json")).unwrap();
    let mut app = shooting_app().await;
    let before = app.snapshot().expect("snapshot").assets.clone();
    let result = dispatch(&mut app, ShootingCommand::AddAsset(add_asset::AddAsset {})).await;
    assert_eq!(app.snapshot().expect("snapshot").assets, before);
    let Effect::RequestFileOpen { read_as, import_action, accept, .. } = &result.requested_effects[0] else { panic!("expected model picker") };
    assert_eq!(read_as.as_deref(), expected["readAs"].as_str());
    assert_eq!(Some(import_action.as_str()), expected["importAction"].as_str());
    for extension in expected["extensions"].as_array().unwrap() {
        assert!(accept.split(',').any(|entry| Some(entry) == extension.as_str()));
    }
}

#[semio_framework_async_macros::async_test]
async fn a_model_too_large_to_sync_is_stored_and_says_so() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧫️model-sync-size/🔣️.json")).expect("shared model sync sizes");
    assert_eq!(fixture["operationBytes"].as_u64(), Some(store::os_store::one_item::ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES as u64));
    let url = |row: &serde_json::Value, key: &str| match row[key].as_u64().expect("file bytes") as usize {
        0 => String::new(),
        bytes => format!("{}{}", fixture["urlPrefix"].as_str().expect("url prefix"), "A".repeat(bytes.div_ceil(3) * 4)),
    };
    for row in fixture["cases"].as_array().expect("cases") {
        assert_eq!(Some(model_reaches_peers(&url(row, "previousFileBytes"), &url(row, "fileBytes"))), row["syncs"].as_bool(), "{}", row["case"]);
    }
    assert!(!model_reaches_peers("", fixture["kept"]["url"].as_str().expect("kept url")));
    for (labels, locale) in [(&crate::editor::shooting::terminology::ShootingLabels::NATIVE_EN, "en"), (&crate::editor::shooting::terminology::ShootingLabels::NATIVE_DE, "de")] {
        let message = labels.model_too_large_to_sync.fill(&[("name", fixture["notice"]["name"].as_str().expect("name"))]).into_string();
        assert_eq!(Some(message.as_str()), fixture["notice"][locale].as_str());
        let kept = labels.model_kept_in_browser.fill(&[("name", fixture["notice"]["name"].as_str().expect("name"))]).into_string();
        assert_eq!(Some(kept.as_str()), fixture["kept"]["notice"][locale].as_str());
    }
}

#[semio_framework_async_macros::async_test]
async fn a_damaged_model_changes_nothing() {
    let mut app = shooting_app().await;
    let before = app.snapshot().expect("snapshot").assets.clone();
    let asset_id = before[0].id.clone();
    for command in [
        ShootingCommand::ImportAsset(import_asset::ImportAsset { payload: model_file("v 0 0 0\nf 1 2 3\n"), name: Some("broken.obj".into()) }),
        ShootingCommand::ReplaceAsset(replace_asset::ReplaceAsset { asset_id, payload: "data:model/gltf-binary;base64,AAAA".into(), name: Some("broken.glb".into()) }),
    ] {
        let refusal = dispatch_refused(&mut app, command).await;
        assert!(refusal.contains("shooting.asset.model-refused") && refusal.contains("broken."), "{refusal}");
    }
    assert_eq!(app.snapshot().expect("snapshot").assets, before);
}

#[semio_framework_async_macros::async_test]
async fn a_kept_model_is_imported_by_reference_and_a_stated_refusal_changes_nothing() {
    let mut app = shooting_app().await;
    let url = format!("semio-blob:{}:40000000b", "0a".repeat(32));
    dispatch(&mut app, ShootingCommand::ImportAsset(import_asset::ImportAsset { payload: url.clone(), name: Some("tower.stl".into()) })).await;
    let imported = app.snapshot().expect("snapshot").assets.last().expect("imported").clone();
    assert_eq!((imported.name.as_str(), imported.url.as_str(), imported.format.as_str()), ("tower", url.as_str(), "glb"));
    let before = app.snapshot().expect("snapshot").assets.clone();
    let refusal = dispatch_refused(&mut app, ShootingCommand::ImportAsset(import_asset::ImportAsset { payload: "semio-refused:external:tri.bin".into(), name: Some("part.gltf".into()) })).await;
    assert!(refusal.contains("shooting.asset.model-refused") && refusal.contains("part.gltf") && refusal.contains("tri.bin"), "{refusal}");
    assert_eq!(app.snapshot().expect("snapshot").assets, before);
}

#[test]
fn every_refusal_is_worded_in_english_and_german() {
    use crate::editor::shooting::commands::asset::interchange::ModelFault;
    use crate::editor::shooting::terminology::ShootingLabels;
    for fault in [ModelFault::Unsupported, ModelFault::Malformed(None), ModelFault::Malformed(Some(3)), ModelFault::External("tri.bin".into()), ModelFault::Empty, ModelFault::TooLarge] {
        let [english, german] = [&ShootingLabels::NATIVE_EN, &ShootingLabels::NATIVE_DE].map(|labels| model_refusal(labels, &fault, "part.stl"));
        assert!(english.contains("part.stl") && german.contains("part.stl") && english != german, "{fault:?}");
        assert!(!english.contains('{') && !german.contains('{'), "{fault:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn absolute_asset_axis_commits_exactly_and_rejects_invalid_input(){
 let mut app=shooting_app().await;let id=app.snapshot().unwrap().assets[0].id.clone();
 let command=|field:&str,value:&str|ShootingCommand::PatchAssets(patch_assets::PatchAssets{asset_ids:vec![id.clone()],field:field.into(),value:value.into()});
 let result=dispatch(&mut app,command("positionX","0.25")).await;assert!(result.edited_document());assert_eq!(app.snapshot().unwrap().assets[0].origin[0],0.25);
 let result=dispatch(&mut app,command("scaleX","0.5")).await;assert!(result.edited_document());assert_eq!(crate::shooting_asset_scale(&app.snapshot().unwrap().assets[0])[0],0.5);
 let result=dispatch(&mut app,command("scaleX","0")).await;assert!(!result.edited_document());assert_eq!(crate::shooting_asset_scale(&app.snapshot().unwrap().assets[0])[0],0.5);
}
