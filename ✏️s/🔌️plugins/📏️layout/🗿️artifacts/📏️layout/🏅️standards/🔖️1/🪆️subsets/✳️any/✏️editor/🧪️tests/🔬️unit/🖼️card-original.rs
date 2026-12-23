//! 🖼️ The retained export driver reads a card's stored original through the actor's document-original requests, and draws the
//! preview with a warning when the host has none.

use super::*;
use semio_os_kernel::os_pack::snapshot::ArtifactPack;
use semio_framework::kernel::{document_original::DocumentOriginalReceipt, Effect, RequestId};
use semio_plugin::reactor::REGISTRY;
use semio_plugin::{ActionMeta, ViewModel, ViewWindowInstance, WindowConfigOwner};
use semio_s_artifact_layout_layout_editor_commands::{export_svg::ExportSvg, modes::edit::windows::blueprint::config::LayoutBlueprintWindowConfigOwner};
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
        assert!(REGISTRY.with(|registry| registry.resolve_document_original(request, &mut reply)), "the request is pending");
        REGISTRY.with(|registry| registry.release_document_original(request));
    }
}

/// 📤️ Exports the first page, holding one image card with `preview`, as SVG; returns the file, the opened reads and the job stages.
async fn exported(preview: &str, original: Option<&[u8]>) -> (String, usize, std::collections::BTreeSet<String>) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("card-original.json")).unwrap();
    let mut document = default_document();
    document.links.push(ImageLink { id: "stored".into(), path: "stored.png".into(), hash: fixture["hash"].as_str().unwrap().into(), width: 2, height: 2, dpi: 72, color_profile: None, state: Some("ready".into()), proxy_data_url: Some(preview.into()), artifact_kind: String::new(), artifact_ref: String::new() });
    let page = &mut document.pages[0];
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

    const INSTANCE: u32 = 1;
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
    let command = LayoutCommand::ExportSvg(ExportSvg { page_id: Some(page_id) });
    let mut identity = artifact_app_laws::fixture_identity();
    artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, policy, &mut identity, app.1.cx()).await.expect("export admitted");
    let hash = [0xaa; 32];
    let (mut opened, mut stages, mut files) = (0, std::collections::BTreeSet::new(), Vec::new());
    for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        let (receipt, _, complete) = artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, INSTANCE, policy, &mut identity, app.1.cx(), 1).await.expect("export advances");
        stages.insert(app.1.cx().stage().to_string());
        files.extend(receipt.downloads);
        serve(original, hash, &mut opened);
        if complete {
            break;
        }
    }
    let [file] = <[_; 1]>::try_from(files).unwrap_or_else(|files| panic!("one download, got {}", files.len()));
    app.close_fixture();
    (String::from_utf8(file.data).expect("SVG text"), opened, stages)
}

#[semio_framework_async_macros::async_test]
async fn a_card_export_draws_the_stored_original_and_else_the_preview_with_a_warning() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("card-original.json")).unwrap();
    let original: Vec<u8> = fixture["original"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
    let (same, other) = (fixture["sameAsOriginal"].as_str().unwrap(), fixture["otherPreview"].as_str().unwrap());
    let warning = fixture["warningStage"].as_str().unwrap();

    let (exact, opened, stages) = exported(other, Some(&original)).await;
    assert_eq!(opened, 1, "the stored asset is asked for once");
    assert!(!stages.contains(warning), "{stages:?}");
    let (from_red_preview, _, stages) = exported(same, None).await;
    assert!(stages.contains(warning), "{stages:?}");
    let (from_blue_preview, opened, stages) = exported(other, None).await;
    assert_eq!(opened, 1);
    assert!(stages.contains(warning), "{stages:?}");
    assert_eq!(exact, from_red_preview, "the original is what the card draws");
    assert_ne!(exact, from_blue_preview, "the preview is only the fallback");
}
