use crate::editor::shooting::config::ShootingConfig;
use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
use crate::ShootingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Effect};
#[allow(unused_imports)]
use crate::editor::shooting::config::ShootingConfigMutation;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
#[allow(unused_imports)]
use semio_plugin::{Emit, Fault};
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::shooting::commands::document::*;
use crate::editor::shooting::unit_tests::context::{dispatch, shooting_app};
use crate::editor::shooting::ShootingCommand;

#[test]
fn snapshot_json_export_round_trips_the_edited_document() {
    let expected: serde_json::Value = serde_json::from_str(include_str!("snapshot-json.json")).unwrap();
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let shot = &mut snapshot.shots[0];
    shot.shape = expected["shape"].as_str().unwrap().into();
    shot.width = expected["width"].as_u64().unwrap() as u32;
    shot.height = expected["height"].as_u64().unwrap() as u32;
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let config = ShootingConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let mut ctx = ShootingDispatchCtx::default();
    let emit = save_download::handle(&save_download::SaveDownload {}, &doc, &cfg, &mut ctx).unwrap();
    let Effect::DownloadMediaExport { filename, mime_type, data, .. } = &emit.effects[0] else { panic!("expected JSON download") };
    assert_eq!(Some(filename.as_str()), expected["filename"].as_str());
    assert_eq!(Some(mime_type.as_str()), expected["mediaType"].as_str());
    let independent: serde_json::Value = serde_json::from_str(data).unwrap();
    assert!(independent.is_object());
    let imported = import_snapshot_json::handle(&import_snapshot_json::ImportSnapshotJson { json: data.clone() }, &doc, &cfg, &mut ctx).unwrap();
    let Effect::LoadDocument { pack, .. } = &imported.effects[0] else { panic!("expected loaded snapshot") };
    let restored = <ShootingSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).unwrap();
    assert_eq!(restored, snapshot);
}

/// 🧬️ `reset_snapshot::handle` emits a `Effect::LoadDocument` (outside undo history), not an
/// `artifact_mutations` entry — driven directly through `handle` (not `dispatch`, which routes
/// through `VcsArtifactApp` and never applies `effects` to its own store, that's the real host's
/// job), same as the already-migrated `fem2d` sibling's `commands::example` tests.
#[semio_framework_async_macros::async_test]
async fn reset_snapshot_restores_default_snapshot() {
    use semio_plugin::Effect;
    let mut app = shooting_app().await;
    dispatch(&mut app, ShootingCommand::AddShot(crate::editor::shooting::commands::shot::add_shot::AddShot { format: "svg".into(), shape: "ellipse".into(), sheet: None })).await;
    assert_eq!(app.snapshot().expect("snapshot").shots.len(), 3);
    let snapshot = app.snapshot().expect("snapshot");
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let cfg_snapshot = ShootingConfig::default();
    let cfg = ConfigView { snapshot: &cfg_snapshot, window: None };
    let mut ctx = ShootingDispatchCtx::default();
    let emit = reset_snapshot::handle(&reset_snapshot::ResetSnapshot {}, &doc, &cfg, &mut ctx).expect("handle");
    let Effect::LoadDocument { pack, .. } = emit.effects.first().expect("resetSnapshot must emit a LoadDocument effect") else {
        panic!("expected a LoadDocument effect");
    };
    let restored = <ShootingSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).expect("decode loaded document pack");
    assert_eq!(restored.shots.len(), 2);
}

#[semio_framework_async_macros::async_test]
async fn set_active_example_loads_hexagonal_cut_concrete_forest_left() {
    use semio_plugin::Effect;
    let snapshot = crate::empty_shooting_snapshot();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let cfg_snapshot = ShootingConfig::default();
    let cfg = ConfigView { snapshot: &cfg_snapshot, window: None };
    let mut ctx = ShootingDispatchCtx::default();
    let emit = set_active_example::handle(
        &set_active_example::SetActiveExample {
            example_id: set_active_example::SHOOTING_EXAMPLE_HEXAGONAL_CUT_CONCRETE_FOREST_LEFT.into(),
        },
        &doc,
        &cfg,
        &mut ctx,
    )
    .expect("handle");
    let Effect::LoadDocument { pack, .. } = emit.effects.first().expect("setActiveExample must emit LoadDocument") else {
        panic!("expected LoadDocument");
    };
    let loaded = <ShootingSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).expect("decode");
    let asset = loaded.assets.first().expect("forest asset");
    assert_eq!(asset.url, "/mesh/🧊️hexagonal-cut-concrete-forest-left.glb");
}

#[semio_framework_async_macros::async_test]
async fn abandoned_terminal_archive_retires_only_its_original_slot_under_a_funded_turn() {
    use semio_plugin::{artifact_app_laws, PluginApp};
    let law: serde_json::Value = serde_json::from_str(include_str!("archive-abandon.json")).unwrap();
    let operation = law["operation"].as_u64().unwrap();
    let other = law["other"].as_u64().unwrap();
    let mut app = shooting_app().await;
    let previous = app.snapshot().expect("original snapshot");
    let archive = PluginApp::document_archive(&*app.0).await.expect("original archive");
    artifact_app_laws::admit_document_archive_load(&mut *app.0, operation, archive.clone(), app.1.cx()).expect("archive admission");
    PluginApp::cancel_document_archive_load(&mut *app.0, operation).expect("cancel exact archive");
    let mut terminal = false;
    for _ in 0..1_000_000 {
        let status = PluginApp::poll_document_archive_load(&mut *app.0, operation, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("archive status");
        if status.state == protocol::DocumentArchiveLoadState::Cancelled { terminal = true; break; }
        crate::editor::shooting::unit_tests::context::maintain(&mut app, 4_096);
        std::thread::yield_now();
    }
    assert!(terminal);
    artifact_app_laws::admit_document_archive_load(&mut *app.0, other, archive, app.1.cx()).expect("other archive admission");
    let progress = app.1.cx().retained_progress();
    assert_eq!(app.0.ladder_ctx().retire_terminal_document_archive_load(other, app.1.cx()).expect("pending archive"), law["pendingRetired"].as_bool().unwrap());
    assert_eq!(app.0.ladder_ctx().retire_terminal_document_archive_load(other + 1, app.1.cx()).expect("absent archive"), law["absentRetired"].as_bool().unwrap());
    assert_eq!(app.1.cx().retained_progress(), progress);
    assert!(app.0.ingest.document_archive_loads.get(other).is_some());
    let denied = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, ..app.1.cx().retained_grant() };
    assert!(!app.1.cx().with_retained_loan(denied, |same| PluginApp::retire_abandoned_document_archive_load(&mut *app.0, operation, same)).expect("unfunded turn"));
    assert!(app.0.ingest.document_archive_loads.get(operation).is_some());
    let mut done = false;
    for _ in 0..128 {
        if PluginApp::retire_abandoned_document_archive_load(&mut *app.0, operation, app.1.cx()).expect("bounded terminal retirement") { done = true; break; }
    }
    assert!(done);
    assert!(app.0.ingest.document_archive_loads.get(operation).is_none());
    assert!(app.0.ingest.document_archive_loads.get(other).is_some());
    assert_eq!(app.snapshot().expect("live snapshot"), previous);
    PluginApp::cancel_document_archive_load(&mut *app.0, other).expect("cancel other archive");
    for _ in 0..1_000_000 {
        let status = PluginApp::poll_document_archive_load(&mut *app.0, other, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("other archive status");
        if status.state == protocol::DocumentArchiveLoadState::Cancelled { terminal = true; break; }
        terminal = false;
        crate::editor::shooting::unit_tests::context::maintain(&mut app, 4_096);
        std::thread::yield_now();
    }
    assert!(terminal);
    PluginApp::acknowledge_document_archive_load(&mut *app.0, other).expect("other archive acknowledgement");
}
