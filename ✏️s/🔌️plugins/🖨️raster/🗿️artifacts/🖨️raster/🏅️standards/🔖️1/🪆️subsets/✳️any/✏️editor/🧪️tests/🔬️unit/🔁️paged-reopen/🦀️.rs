//! 🔁️ Paint, save, close, reopen: a document above the paged threshold comes back through the browser's command door with
//! the same picture. Prints the turns and the wall time of every open (a native test build with a standing clock: a turn
//! here ends only when its loan is spent).

use crate::context;
use semio_os_kernel::os_spr::channel::{encode_app_command, AppCommand, DocumentArchiveLoadState, DocumentArchivePack, PagedAppCommandDecodeCursor};
use semio_os_kernel::os_store::serialization::ArtifactPackFiles;
use semio_plugin::artifact_app_laws::{self, fixture_next_host_turn, LAW_DOCUMENT_LOAD_OPERATION};
use semio_plugin::PluginApp;
use semio_s_artifact_raster_raster_editor::{raster_mounted_owner_policy, RasterCommand};

const TURN_LIMIT: usize = 1_000_000;

#[derive(Debug, PartialEq, Eq)]
struct Observation {
    phase: String,
    hydration: Option<String>,
    owners: u8,
}

fn observation_bucket(before: &Observation, after: &Observation) -> String {
    if before != after { return "boundary".into(); }
    format!("{}|{}|{}", before.phase, before.hydration.as_deref().unwrap_or("-"), before.owners)
}

fn observe(app: &context::RasterApp) -> Observation {
    let Some(load) = app.ingest.document_archive_loads.get(LAW_DOCUMENT_LOAD_OPERATION) else {
        return Observation { phase: "absent".into(), hydration: None, owners: 0 };
    };
    let owners = u8::from(load.archive.is_some())
        | (u8::from(load.paged_parent.is_some()) << 1)
        | (u8::from(load.history.is_some()) << 2)
        | (u8::from(load.decoded_history.is_some()) << 3)
        | (u8::from(load.head.is_some()) << 4)
        | (u8::from(load.hydration.is_some()) << 5)
        | (u8::from(load.replacement.is_some()) << 6);
    Observation { phase: format!("{:?}", load.phase), hydration: load.hydration.as_ref().map(|hydration| format!("{:?}", hydration.phase)), owners }
}

#[test]
fn reopen_observation_keeps_transition_time_unattributed() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let mut totals = std::collections::BTreeMap::new();
    for row in fixture["observationCases"].as_array().unwrap() {
        let parse = |value: &serde_json::Value| Observation {
            phase: value["phase"].as_str().unwrap().into(),
            hydration: value["hydration"].as_str().map(str::to_owned),
            owners: value["owners"].as_u64().unwrap() as u8,
        };
        let bucket = observation_bucket(&parse(&row["before"]), &parse(&row["after"]));
        assert_eq!(bucket, row["bucket"].as_str().unwrap());
        *totals.entry(bucket).or_insert(0u64) += row["nanos"].as_u64().unwrap();
    }
    assert_eq!(totals.values().sum::<u64>(), 139);
    assert_eq!(totals.get("boundary"), Some(&89));
}

#[semio_framework_async_macros::async_test]
async fn a_painted_document_above_the_paged_threshold_reopens_with_the_same_picture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["images"].as_array().unwrap() {
        let size = |name: &str| row[name].as_u64().unwrap() as u32;
        let mebibytes = size("mebibytes");
        let files = demo_with_image(size("width"), size("height"));
        assert!(files.pack.len() > 1 << 20, "{mebibytes} MiB: the archive takes the paged door");

        let mut first = context::app().await;
        open(&mut first, &files, usize::MAX, &format!("{mebibytes} MiB, open")).await;
        if fixture["paintedMebibytes"] == mebibytes {
            let untouched = picture(&mut first).await;
            let stroke = semio_s_artifact_raster_raster_editor::commands::paint_stroke::PaintStroke { ps: None, layer_id: "backdrop".into(), tool: "brush".into(), xs: vec![8.5, 116.5, 224.5], ys: vec![8.5, 116.5, 8.5], phase: None, reason: None, press: None };
            context::dispatch(&mut first, RasterCommand::PaintStroke(stroke)).await;
            assert_ne!(picture(&mut first).await, untouched, "the stroke is visible");
        }
        let painted = picture(&mut first).await;
        let archive = PluginApp::document_archive(&first.0).await.expect("the archive the host stores");
        drop(first);

        let saved = ArtifactPackFiles { pack: archive.parent_pack, spr: archive.parent_spr, ops: String::new() };
        let mut second = context::app().await;
        open(&mut second, &saved, usize::MAX, &format!("{mebibytes} MiB, reopen of {} + {} bytes", saved.pack.len(), saved.spr.len())).await;
        assert_eq!(picture(&mut second).await, painted, "{mebibytes} MiB: the same picture after reopening");
    }
}

/// 📥️ An imported photo lives in the history, not in the first snapshot: import, save, reopen under the browser's release stock.
#[semio_framework_async_macros::async_test]
async fn a_document_with_an_imported_image_reopens_under_browser_grants() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let release = fixture["turnReleaseBytes"].as_u64().unwrap() as usize;
    for row in fixture["imports"].as_array().unwrap() {
        let size = |name: &str| row[name].as_u64().unwrap() as u32;
        let (width, height) = (size("width"), size("height"));
        let mut first = context::app().await;
        import(&mut first, width, height).await;
        let imported = picture(&mut first).await;
        let archive = PluginApp::document_archive(&first.0).await.expect("the archive the host stores");
        drop(first);

        let saved = ArtifactPackFiles { pack: archive.parent_pack, spr: archive.parent_spr, ops: String::new() };
        let mut second = context::app().await;
        open(&mut second, &saved, release, &format!("{width}x{height} import, reopen of {} + {} bytes", saved.pack.len(), saved.spr.len())).await;
        assert_eq!(picture(&mut second).await, imported, "{width}x{height}: the same picture after reopening");
    }
}

/// 📥️ Imports a generated PNG through the file picker's command, as the browser sends it.
async fn import(fixture: &mut context::RasterAppFixture, width: u32, height: u32) {
    let pixels: Vec<u8> = (0..height).flat_map(|y| (0..width).flat_map(move |x| [(7 * x + 3 * y) as u8, (x ^ y) as u8, ((x * y) >> 4) as u8, 255])).collect();
    let png = semio_framework_pixels::encode_png_rgba8(width, height, &pixels).expect("the generated PNG");
    let payload = format!("data:image/png;base64,{}", semio_framework_io_base64::base64_standard_encode(png));
    let meta = artifact_app_laws::meta("local");
    let policy = raster_mounted_owner_policy();
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: semio_s_artifact_raster_raster_editor::create_raster_app().id }, command_id: "importPngFile".into() };
    let context::RasterAppFixture(app, scope) = fixture;
    for chunk in semio_framework::kernel::import_payload_chunks(&payload) {
        let args = semio_framework::kernel::import_chunk_arguments("photo.png", &chunk, None);
        artifact_app_laws::dispatch_fixture_command(app, &address, Some(args), None, &meta, &mut artifact_app_laws::fixture_identity(), scope.cx(), policy.close).await.expect("staged PNG command");
    }
    artifact_app_laws::settle_registered_typed_operation(app, meta.instance_id, policy, &mut artifact_app_laws::fixture_identity(), scope.cx()).await.expect("the import publishes");
}

/// 🖼️ The Demo's document with its emblem replaced by a generated image of the given size, as the files a host stores.
fn demo_with_image(width: u32, height: u32) -> ArtifactPackFiles {
    use pack::snapshot::ArtifactPack;
    use semio_s_artifact_raster_raster_editor::commands::set_active_example::{example_document, example_media};

    let id = semio_s_artifact_raster_raster_examples::art_raster_demo::ID;
    let mut document = example_document(id).expect("the Demo document");
    let (asset, mut image) = example_media(id).remove(0);
    (image.width, image.height) = (width, height);
    image.frames.truncate(1);
    image.frames[0].rgba8 = (0..width as usize * height as usize * 4).map(|index| if index % 4 == 3 { 255 } else { (index % 251) as u8 }).collect();
    let child = semio_s_artifact_raster_raster_model::image_content_child_handle(&asset, &image).with_local_owner(std::sync::Arc::new(image));
    *document.assets.get_mut(&asset).expect("the Demo names its emblem") = child;
    let pack = ArtifactPack::encode_pack(&document);
    let spr = semio_framework_async::poll::resolve_ready(semio_os_kernel::os_store::text_format::empty_document_spr(&document.id.to_string(), semio_s_artifact_raster_raster_model::RASTER_DOCUMENT_SCHEMA));
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    ArtifactPackFiles { pack, spr, ops: String::new() }
}

async fn picture(fixture: &mut context::RasterAppFixture) -> String {
    let context::RasterAppFixture(app, scope) = fixture;
    let body = semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_BODY_COMPOSITE;
    artifact_app_laws::render_registered_fixture_app(app, body, &context::raster_view_state(), scope.cx()).await.expect("render the composite")
}

/// 📮️ Opens `files` as the browser does: the load command in wire pages, decoded one step a turn, then one maintenance turn
/// on the mounted loan and one status poll until the load is ready.
async fn open(fixture: &mut context::RasterAppFixture, files: &ArtifactPackFiles, turn_release: usize, label: &str) {
    let started = std::time::Instant::now();
    let context::RasterAppFixture(app, scope) = fixture;
    let cx = scope.cx();
    let policy = raster_mounted_owner_policy().maintenance;
    artifact_app_laws::ensure_fixture_cancellation_issuer(app, cx).expect("the cancellation issuer");

    let command = AppCommand::LoadDocumentArchive { seq: 1, archive: DocumentArchivePack { parent_pack: files.pack.clone(), parent_spr: files.spr.clone(), members: Vec::new() } };
    let mut cursor = PagedAppCommandDecodeCursor::new(encode_app_command(&command).await.expect("the load command's wire pages"));
    let mut decoded = None;
    let mut decoding = 0;
    while decoded.is_none() {
        decoding += 1;
        assert!(decoding < TURN_LIMIT, "{label}: never decoded");
        fixture_next_host_turn(cx).expect("a decode turn");
        let grant = cx.retained_grant();
        cx.with_retained_loan(grant, |cx| {
            cursor.step_original(&mut decoded, cx)?;
            Ok(())
        })
        .unwrap_or_else(|failure| panic!("{label}: decode failed: {failure:?}"));
    }
    let decode_elapsed = started.elapsed();
    let admission_started = std::time::Instant::now();
    let owner = decoded.as_mut().expect("the decoded command");
    let Some(AppCommand::LoadDocumentArchive { archive, .. }) = owner.original_command_mut() else { panic!("{label}: another command was decoded") };
    let mut archive = std::mem::take(archive);
    let mut admission = semio_plugin::plugin_app_close_prelude::semio_plugin_document_media::OriginalDocumentArchiveAdmission::empty();
    let mut admitted = false;
    for turn in 0.. {
        if admitted {
            break;
        }
        assert!(turn < TURN_LIMIT, "{label}: never admitted");
        fixture_next_host_turn(cx).expect("an admission turn");
        let grant = cx.retained_grant();
        cx.with_retained_loan(grant, |cx| {
            admitted = match owner.archive_parent_pages_mut() {
                Some(pages) => PluginApp::begin_command_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, &mut archive, pages, &mut admission, cx)?,
                None => PluginApp::begin_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, &mut archive, &mut admission, cx)?,
            };
            Ok(())
        })
        .unwrap_or_else(|failure| panic!("{label}: admission failed: {failure:?}"));
    }
    let admission_elapsed = admission_started.elapsed();
    let close_started = std::time::Instant::now();
    for turn in 0.. {
        assert!(turn < TURN_LIMIT, "{label}: never closed");
        fixture_next_host_turn(cx).expect("a command close turn");
        let grant = cx.retained_grant();
        let mut closed = false;
        cx.with_retained_loan(grant, |cx| {
            closed = owner.close_original_step(cx)? && cursor.close_original_step(cx)?;
            Ok(())
        })
        .unwrap_or_else(|failure| panic!("{label}: command close failed: {failure:?}"));
        if closed {
            break;
        }
    }

    let close_elapsed = close_started.elapsed();
    let mut phases = std::collections::BTreeMap::<String, (usize, u128)>::new();
    let mut boundaries = std::collections::BTreeMap::<(String, String), (usize, u128)>::new();
    let mut poll_elapsed = std::time::Duration::ZERO;
    let mut turns = 0;
    loop {
        turns += 1;
        assert!(turns < TURN_LIMIT, "{label}: never ready");
        fixture_next_host_turn(cx).expect("a maintenance turn");
        let held = cx.retained_grant();
        let loan = semio_framework_value::RetainedCloneGrant {
            maximum_items: policy.maximum_items.min(held.maximum_items),
            maximum_copy_bytes: policy.maximum_copy_bytes.min(held.maximum_copy_bytes),
            maximum_capacity_bytes: policy.maximum_capacity_bytes.min(held.maximum_capacity_bytes),
            maximum_release_bytes: policy.maximum_release_bytes.min(held.maximum_release_bytes).min(turn_release),
            maximum_depth: policy.maximum_depth.min(held.maximum_depth),
        };
        let before = observe(app);
        let step_started = std::time::Instant::now();
        cx.with_retained_loan(loan, |cx| {
            PluginApp::maintenance_step(app, cx, loan)?;
            Ok(())
        })
        .unwrap_or_else(|failure| panic!("{label}, turn {turns}: maintenance failed: {failure:?}"));
        let elapsed = step_started.elapsed();
        let after = observe(app);
        if before != after {
            let row = boundaries.entry((format!("{before:?}"), format!("{after:?}"))).or_default();
            row.0 += 1;
            row.1 += elapsed.as_nanos();
        }
        let row = phases.entry(observation_bucket(&before, &after)).or_default();
        row.0 += 1;
        row.1 += elapsed.as_nanos();
        let poll_started = std::time::Instant::now();
        fixture_next_host_turn(cx).expect("a poll turn");
        cx.consume_fuel(1);
        let status = PluginApp::poll_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, &mut artifact_app_laws::bare_identity(), cx).await.unwrap_or_else(|failure| panic!("{label}, turn {turns}: poll failed: {failure:?}"));
        poll_elapsed += poll_started.elapsed();
        match status.state {
            DocumentArchiveLoadState::Ready => break,
            DocumentArchiveLoadState::Running | DocumentArchiveLoadState::Pending => {
                if turns % 64 == 0 {
                    println!("{label}: turn {turns}, progress {}/{}", status.completed, status.total);
                }
            }
            state => panic!("{label}, turn {turns}: the load ended {state:?} at {}/{}: {}", status.completed, status.total, String::from_utf8_lossy(&status.fault)),
        }
    }
    PluginApp::acknowledge_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION).expect("acknowledge the load");
    assert_eq!(phases.values().map(|(count, _)| count).sum::<usize>(), turns);
    assert_eq!(boundaries.values().map(|(count, _)| count).sum::<usize>(), phases.get("boundary").map_or(0, |row| row.0));
    println!("{label}: ready after {turns} maintenance turns ({decoding} decode turns) in {:?}; command decode={decode_elapsed:?} admission={admission_elapsed:?} command close={close_elapsed:?} poll={poll_elapsed:?}; pack={} spr={} turn_release={turn_release}; phase endpoints and ownership mask (archive=1 paged=2 history=4 decoded=8 head=16 hydration=32 replacement=64): {phases:?}; boundaries={boundaries:?}", started.elapsed(), files.pack.len(), files.spr.len());
}
