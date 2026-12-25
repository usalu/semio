//! ⏱️ Laws of opening a saved document from the head its history carries: the same document as a full replay, undone edits
//! included, for less work. See [`super`].

use super::*;
use super::context::*;
use semio_plugin::artifact_app_laws::{admit_document_archive_load, fixture_identity, settle_document_archive_load_measured, DocumentLoadMeasure};
use semio_plugin::PluginApp;
use store::os_store::serialization::{decode_document_pack_bytes, encode_document_pack_bytes};

const POLICY: semio_plugin::MountedOwnerPolicyV1 = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;

async fn history(app: &mut CadFixtureApp, verb: &str) {
    settle_history_verb(&mut app.0, verb, TEST_INSTANCE, POLICY, &mut fixture_identity(), app.1.cx()).await;
}

/// 📦️ The archive of a document of `boxes` boxes, the last of which is undone, and the Shape objects it shows.
async fn saved(boxes: usize) -> (semio_os_kernel::DocumentArchivePack, Vec<CadObject>) {
    let mut app = new_app().await;
    for _ in 0..boxes {
        let command = command_from_action("addObject", None);
        dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), POLICY, &mut fixture_identity(), app.1.cx()).await.expect("add a box");
        settle(&mut app).await;
    }
    history(&mut app, "undo").await;
    let objects = pane_objects(&app.0, CadPaneId::Shape).await;
    let archive = app.0.document_archive().await.expect("archive");
    close(&mut app);
    (archive, objects)
}

/// ✂️ `archive` with the head of every member history left out, so that each member opens by replaying its events.
async fn without_member_heads(mut archive: semio_os_kernel::DocumentArchivePack) -> semio_os_kernel::DocumentArchivePack {
    for member in &mut archive.members {
        let (pack, spr) = decode_document_pack_bytes(&member.envelope_pack).await.expect("member pair");
        let log = store::os_spr::decode_history(&spr, &store::os_spr::DecodeOptions::default()).await.expect("member history");
        let unsealed = store::os_spr::encode_history(&log, &store::os_spr::EncodeOptions { write_backwards_section: true, ..Default::default() }).await.expect("unsealed history");
        member.envelope_pack = encode_document_pack_bytes(&pack, &unsealed).await;
    }
    archive
}

/// 📥️ Loads `archive` into a fresh app; answers its Shape objects, what the load cost and how long it took.
async fn opened(archive: semio_os_kernel::DocumentArchivePack) -> (CadFixtureApp, Vec<CadObject>, DocumentLoadMeasure, std::time::Duration) {
    let mut app = new_app().await;
    let started = std::time::Instant::now();
    admit_document_archive_load(&mut app.0, 7, archive, app.1.cx()).expect("admit the archive");
    let measure = settle_document_archive_load_measured(&mut app.0, 7, &mut fixture_identity(), app.1.cx()).await.expect("load the archive");
    let elapsed = started.elapsed();
    let objects = pane_objects(&app.0, CadPaneId::Shape).await;
    (app, objects, measure, elapsed)
}

/// ⚖️ LAW: opening from the members' heads shows the objects a full replay shows, keeps the undone edit redoable and costs
/// less work. Prints the times of both for the report.
#[semio_framework_async_macros::async_test]
async fn a_document_opened_from_its_heads_equals_its_full_replay() {
    for boxes in [10, 50] {
        let (archive, saved_objects) = saved(boxes).await;
        let (mut headed, from_head, head_measure, head_time) = opened(archive.clone()).await;
        let (mut replayed, from_replay, replay_measure, replay_time) = opened(without_member_heads(archive).await).await;
        eprintln!("open-speed boxes={boxes} head: {head_time:?} polls={} units={} | replay: {replay_time:?} polls={} units={}", head_measure.polls, head_measure.completed, replay_measure.polls, replay_measure.completed);
        assert_eq!(from_head, saved_objects);
        assert_eq!(from_replay, saved_objects);
        assert!(head_measure.completed < replay_measure.completed, "opening from the heads costs less work");
        history(&mut headed, "redo").await;
        history(&mut replayed, "redo").await;
        let redone = pane_objects(&headed.0, CadPaneId::Shape).await;
        assert_eq!(redone.len(), saved_objects.len() + 1, "the undone box comes back");
        assert_eq!(redone, pane_objects(&replayed.0, CadPaneId::Shape).await);
        close(&mut headed);
        close(&mut replayed);
    }
}
