//! 🖼️ The retained export driver reads a card's stored original through the actor's document-original requests, and draws the
//! preview with a warning when the host has none.

use super::*;
use semio_os_kernel::os_pack::snapshot::ArtifactPack;
use semio_framework::kernel::{document_original::DocumentOriginalReceipt, Effect, RequestId};
use semio_plugin::reactor::REGISTRY;
use semio_plugin::{ActionMeta, ViewModel, ViewWindowInstance, WindowConfigOwner};
use semio_s_artifact_layout_layout_editor_commands::{export_dxf::ExportDxf, export_svg::ExportSvg, modes::edit::windows::blueprint::{config::LayoutBlueprintWindowConfigOwner, transient::LayoutBlueprintWindowTransientOwner}};
use semio_s_artifact_layout_layout_model::{io::text::snapshot::snapshot_wire_codec::default_document, Frame, ImageLink, LayoutBounds};
use store::os_store::owned_schema_decode::{ArtifactEnvelopeDecodePage, ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES};

/// 📮️ Answers the queued document-original requests as the host does: from `original`, or as a missing asset.
fn serve(original: Option<&[u8]>, hash: [u8; 32], opened: &mut usize) {
    for effect in REGISTRY.with(|registry| registry.drain()) {
        let (request, receipt) = match effect {
            Effect::DocumentOriginalOpen { req, .. } => {
                *opened += 1;
                (req, original.map_or(DocumentOriginalReceipt::Missing { link_known: true }, |bytes| DocumentOriginalReceipt::Opened { owner: 7, length: bytes.len() as u64, hash }))
            }
            Effect::DocumentOriginalRead { req, owner, offset, length } => {
                let start = offset as usize;
                (req, DocumentOriginalReceipt::Page { owner, offset, bytes: original.expect("only an open asset is read")[start..start + length as usize].to_vec() })
            }
            Effect::DocumentOriginalClose { req, owner } => (req, DocumentOriginalReceipt::Closed { owner }),
            Effect::DocumentOriginalAbandon { req, open_req } => (RequestId(req.0), DocumentOriginalReceipt::Reconciled { open_req: open_req.0 }),
            _ => continue,
        };
        let mut reply = Some(Ok(receipt.encode().expect("bounded receipt")));
        assert!(REGISTRY.with(|registry| registry.resolve_document_original(request, &mut reply).is_ok()), "the request is pending");
        REGISTRY.with(|registry| registry.release_document_original(request));
    }
}

/// 🪪️ The fixture app instance.
const INSTANCE: u32 = 1;

/// ⏳️ The turns a close may take before the rung that does not end fails the law.
const CLOSE_TURNS: usize = 20_000;

/// 🧹️ Closes the app within [`CLOSE_TURNS`].
fn close(app: &mut context::LayoutApp) {
    artifact_app_laws::close_registered_fixture_app_within(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx(), CLOSE_TURNS).expect("the app closes");
    assert!(app.0.close_terminal_is_empty());
}

/// 🚪️ An app holding one image card with `preview` on its first page, the SVG export admitted from its Blueprint window.
async fn exporting(preview: &str) -> (context::LayoutApp, ViewModel, String) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("card-original.json")).unwrap();
    let mut document = default_document();
    document.links.push(ImageLink { id: "stored".into(), path: "stored.png".into(), hash: fixture["hash"].as_str().unwrap().into(), width: 2, height: 2, dpi: 72, color_profile: None, state: Some("ready".into()), proxy_data_url: Some(preview.into()), artifact_kind: String::new(), artifact_ref: String::new() });
    document.pages.truncate(1);
    let kept = document.pages[0].id.clone();
    for spread in &mut document.spreads {
        spread.page_ids.retain(|id| *id == kept);
    }
    document.spreads.retain(|spread| !spread.page_ids.is_empty());
    document.parent_pages.clear();
    document.links.retain(|link| link.id == "stored");
    let page = &mut document.pages[0];
    page.parent_page_id = None;
    page.frames.clear();
    page.layers[0].object_ids.clear();
    let layer_id = page.layers[0].id.clone();
    page.layers[0].object_ids.push("stored-card".into());
    page.frames.push(Frame::Card { id: "stored-card".into(), layer_id, bounds: LayoutBounds { x: 10.0, y: 10.0, width: 80.0, height: 60.0, rotation: 0.0 }, locked: None, visible: None, card_kind: "image".into(), content: "{}".into(), link_id: Some("stored".into()) });
    let page_id = page.id.clone();
    let hex = |bytes: &[u8]| bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let wire = serde_json::to_vec(&serde_json::json!({
        "schema": <semio_plugin::EditorApp<LayoutPlayApp> as semio_plugin::ArtifactApp>::DOCUMENT_SCHEMA,
        "id": "layout-card-original",
        "vcs": { "initialPack": hex(&document.encode_pack()), "edits": [], "changes": [], "checkpoints": [], "alternatives": [] },
        "editMessages": [],
        "conflicts": []
    }))
    .unwrap();

    const PAGE_BYTES: usize = ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES;
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut app = layout_app_with_registry().await;
    app.bind_instance_id(INSTANCE).await;
    let handle = app.begin_artifact_envelope_ingress(wire.len().div_ceil(PAGE_BYTES), wire.len()).unwrap();
    for chunk in wire.chunks(PAGE_BYTES) {
        let mut bytes = [0; PAGE_BYTES];
        bytes[..chunk.len()].copy_from_slice(chunk);
        app.admit_artifact_envelope_ingress_page(handle, ArtifactEnvelopeDecodePage::try_from_array(bytes, chunk.len()).unwrap()).unwrap_or_else(|(fault, _)| panic!("{fault:?}"));
    }
    assert!(app.0.seal_artifact_envelope_ingress(handle, app.1.cx()).unwrap());
    let mut loaded = false;
    for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        let fuel = artifact_app_laws::OriginalFixtureCaller::turn_fuel();
        let grant = app.1.cx().retained_grant();
        artifact_app_laws::fixture_renew_turn(app.1.cx(), fuel, grant).unwrap();
        app.0.maintenance_step(app.1.cx(), policy.maintenance).unwrap();
        if matches!(app.0.advance_artifact_envelope_load(handle, app.1.cx()).unwrap(), semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Ready) {
            assert!(app.acknowledge_artifact_store_replacement(handle).unwrap());
            loaded = true;
            break;
        }
        std::thread::yield_now();
    }
    assert!(loaded, "the document with the stored asset is published");

    let view = ViewModel { window_instances: vec![ViewWindowInstance { id: "layout-blueprint".into(), window_kind_id: LayoutBlueprintWindowConfigOwner::WINDOW_KIND_ID.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let meta = ActionMeta { instance_id: INSTANCE, view_state: view.for_window_instance("layout-blueprint").map(std::sync::Arc::new), ..artifact_app_laws::meta("local") };
    (app, view, page_id)
}

/// 📤️ Exports the first page, holding one image card with `preview`, as SVG; returns the file, the opened reads and the
/// `(code, subject)` losses the Blueprint window reports.
async fn exported(preview: &str, original: Option<&[u8]>) -> (String, usize, Vec<(String, String)>) {
    let (mut app, view, page_id) = exporting(preview).await;
    let result = export(&mut app, &view, &LayoutCommand::ExportSvg(ExportSvg { page_id: Some(page_id), pages: None }), original).await;
    close(&mut app);
    result
}

/// 🔁️ Runs one export from the Blueprint window to its download, answering the stored original.
async fn export(app: &mut context::LayoutApp, view: &ViewModel, command: &LayoutCommand, original: Option<&[u8]>) -> (String, usize, Vec<(String, String)>) {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut identity = artifact_app_laws::fixture_identity();
    let meta = ActionMeta { instance_id: INSTANCE, view_state: view.for_window_instance("layout-blueprint").map(std::sync::Arc::new), ..artifact_app_laws::meta("local") };
    artifact_app_laws::dispatch_original_fixture_command(&mut app.0, command, &meta, policy, &mut identity, app.1.cx()).await.expect("export admitted");
    let hash = [0xaa; 32];
    let (mut opened, mut files) = (0, Vec::new());
    let mut settled = false;
    for _ in 0..CLOSE_TURNS {
        let (receipt, _, complete) = artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, INSTANCE, policy, &mut identity, app.1.cx(), 1).await.expect("export advances");
        files.extend(receipt.downloads);
        serve(original, hash, &mut opened);
        if complete {
            settled = true;
            break;
        }
    }
    assert!(settled, "the export settles: {}", app.0.typed_operation_diagnostic());
    let [file] = <[_; 1]>::try_from(files).unwrap_or_else(|files| panic!("one download, got {}", files.len()));
    let window = view.for_window_instance("layout-blueprint").expect("the Blueprint window");
    let losses = {
        let state = app.window_transient_snapshot(&window).expect("window transient").expect("the export publishes its report");
        state.get::<LayoutBlueprintWindowTransientOwner>().expect("Blueprint transient").export_report.iter().flat_map(|report| report.losses.iter().map(|loss| (loss.code.clone(), loss.subject.clone()))).collect()
    };
    (String::from_utf8_lossy(&file.data).into_owned(), opened, losses)
}

#[semio_framework_async_macros::async_test]
async fn a_card_export_draws_the_stored_original_and_else_the_preview_with_a_warning() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("card-original.json")).unwrap();
    let original: Vec<u8> = fixture["original"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
    let (same, other) = (fixture["sameAsOriginal"].as_str().unwrap(), fixture["otherPreview"].as_str().unwrap());
    let warning = (fixture["warningCode"].as_str().unwrap().to_owned(), "stored.png".to_owned());

    let (exact, opened, losses) = exported(other, Some(&original)).await;
    assert_eq!(opened, 1, "the stored asset is asked for once");
    assert!(!losses.contains(&warning), "{losses:?}");
    let (from_red_preview, _, losses) = exported(same, None).await;
    assert!(losses.contains(&warning), "{losses:?}");
    let (from_blue_preview, opened, losses) = exported(other, None).await;
    assert_eq!(opened, 1);
    assert!(losses.contains(&warning), "{losses:?}");
    assert_eq!(exact, from_red_preview, "the original is what the card draws");
    assert_ne!(exact, from_blue_preview, "the preview is only the fallback");
}

#[semio_framework_async_macros::async_test]
async fn an_app_closes_while_its_export_is_still_running() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("card-original.json")).unwrap();
    let (mut app, view, page_id) = exporting(fixture["otherPreview"].as_str().unwrap()).await;
    let meta = ActionMeta { instance_id: INSTANCE, view_state: view.for_window_instance("layout-blueprint").map(std::sync::Arc::new), ..artifact_app_laws::meta("local") };
    let mut identity = artifact_app_laws::fixture_identity();
    artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &LayoutCommand::ExportSvg(ExportSvg { page_id: Some(page_id), pages: None }), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, app.1.cx()).await.expect("export admitted");
    let (_, _, complete) = artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, app.1.cx(), 16).await.expect("export advances");
    assert!(!complete, "the export is still running");
    close(&mut app);
    REGISTRY.with(|registry| registry.drain());
}

#[semio_framework_async_macros::async_test]
async fn the_next_export_replaces_the_report_and_a_clean_one_clears_it() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("card-original.json")).unwrap();
    let original: Vec<u8> = fixture["original"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
    let (mut app, view, page_id) = exporting(fixture["otherPreview"].as_str().unwrap()).await;
    let dxf = LayoutCommand::ExportDxf(ExportDxf {});
    let (_, _, losses) = export(&mut app, &view, &dxf, Some(&original)).await;
    assert_eq!(losses, [(fixture["dxfCode"].as_str().unwrap().to_owned(), "stored-card".to_owned())]);
    let (_, _, losses) = export(&mut app, &view, &LayoutCommand::ExportSvg(ExportSvg { page_id: Some(page_id), pages: None }), Some(&original)).await;
    assert_eq!(losses, [], "a clean export clears the report");
    close(&mut app);
}
