//! 🧪️ Exercises the original SVG paint with a valid cross-page GIF.
use super::*;
use semio_framework_job::{Generation, OperationId, RevisionId};

fn gif_fixture() -> (serde_json::Value, Vec<u8>) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🖼️original-svg/🔣️.json")).unwrap();
    let mut gif: Vec<u8> = fixture["original"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let comment = &fixture["comment"];
    let length = comment["blockLength"].as_u64().unwrap() as u8;
    let count = comment["blocks"].as_u64().unwrap();
    let offset = comment["offset"].as_u64().unwrap() as usize;
    let mut extension = vec![0x21, 0xfe];
    for _ in 0..count {
        extension.push(length);
        extension.extend(0..length);
    }
    extension.push(0);
    gif.splice(offset..offset, extension);
    (fixture, gif)
}

#[test]
fn original_svg_embeds_exact_paged_gif_under_retained_grants() {
    let (fixture, gif) = gif_fixture();
    assert_eq!(gif.len() as u64, fixture["byteLength"].as_u64().unwrap());
    let pages = OriginalPages::try_from_slice(&gif).unwrap();
    let original_page = pages.contiguous_at(4096).unwrap().as_ptr();
    let mut donor = OriginalDonor::new(pages).unwrap_or_else(|_| panic!("fixture pages admit"));
    let operation = Operation::new(OperationId(731), RevisionId(3), Generation(1), 0);
    let mut caller = layout_export_fixture_caller(operation, operation.generation);
    let mut snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    snapshot.links.push(ImageLink {
        id: "original-gif".into(), path: "original.gif".into(), hash: format!("blake3:{}", "a".repeat(64)),
        width: 1, height: 1, dpi: 72, color_profile: None, state: Some("ready".into()),
        proxy_data_url: None, artifact_kind: String::new(), artifact_ref: String::new(),
    });
    let link = snapshot.links.len() - 1;
    let request = LayoutExportRequest {
        kind: LayoutExportKind::Svg, page_id: None, snapshot: Arc::new(snapshot), preflight_json: None,
        parent_document_id: "original-fidelity".into(), canonical_base_revision_hex: "21".repeat(32),
    };
    let mut job = LayoutExportJob::from_admitted(operation, (operation.operation, operation.generation), request,
        ArtifactOutputChunks::new(MAX_LAYOUT_EXPORT_OUTPUT_BYTES)).with_original_images();
    job.target_page = Some(0);
    job.stage = ExportStage::BeginEncode;
    job.fidelity = Some(FidelityState::new());
    append_plan_fixture(&mut job.pdf_items, PdfItem::Image {
        x: 0.0, y: 0.0, width: 8.0, height: 8.0, rotation: 0.0, affine: None,
        card: None, link: Some(link), placeholder: false, mark: String::new(), proxy: None, raster: None,
    });
    for _ in 0..50 {
        if job.required_original_image() == Some(link) { break; }
        caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.advance_original_work(cx, None).map(|_| ())).unwrap();
    }
    assert_eq!(job.required_original_image(), Some(link));
    assert!(caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.admit_original_paged_svg(link + 1, &mut donor, cx)).is_err());
    assert_eq!(donor.original().unwrap().contiguous_at(4096).unwrap().as_ptr(), original_page);
    let refused = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: 0, ..LAYOUT_EXPORT_FIXTURE_TURN };
    assert!(!caller.turn(refused, |cx| job.admit_original_paged_svg(link, &mut donor, cx)).unwrap());
    assert_eq!(donor.original().unwrap().contiguous_at(4096).unwrap().as_ptr(), original_page);
    assert!(caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.admit_original_paged_svg(link, &mut donor, cx)).unwrap());
    assert!(donor.terminal_is_empty());
    assert_eq!(job.fidelity.as_ref().unwrap().owners.pending_svg.as_ref().unwrap().bytes.contiguous_at(4096).unwrap().as_ptr(), original_page);
    for _ in 0..10_000 {
        if job.stage == ExportStage::PackageCommit { break; }
        caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.advance_original_work(cx, None).map(|_| ())).unwrap();
    }
    assert!(job.stage == ExportStage::PackageCommit);
    let mut svg = vec![0; job.output.len];
    for (index, chunk) in svg.chunks_mut(512).enumerate() {
        let mut work = OutputWork::new(LAYOUT_EXPORT_FIXTURE_TURN);
        job.output.copy_range(index * 512, chunk, &mut work).unwrap();
    }
    let svg = std::str::from_utf8(&svg).unwrap();
    let mime = fixture["mime"].as_str().unwrap();
    let marker = format!("href=\"data:{mime};base64,");
    let base64 = svg.split_once(&marker).unwrap().1.split_once('"').unwrap().0;
    assert_eq!(base64.len() as u64, fixture["base64Length"].as_u64().unwrap());
    assert_eq!(decode_base64(base64).unwrap(), gif);
    let digest = base64.bytes().fold(0xcbf29ce484222325u64, |digest, byte| (digest ^ u64::from(byte)).wrapping_mul(0x100000001b3));
    assert_eq!(format!("{digest:016x}"), fixture["base64Fnv64"].as_str().unwrap());
    let witness = Arc::clone(&job.request.as_ref().expect("an unclosed job owns its request").snapshot);
    job.begin_close();
    for _ in 0..100_000 {
        if job.terminal_is_empty() { break; }
        caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.close_step(cx)).unwrap();
    }
    assert!(job.terminal_is_empty());
    drop(witness);
    caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);
}

/// 🃏️ Exports one card to SVG; `original` is handed over when the job asks for it, `None` refuses it.
fn card_export(kind: &str, content: &str, path: &str, proxy: Option<String>, original: Option<&[u8]>) -> (String, Vec<String>) {
    let operation = Operation::new(OperationId(732), RevisionId(3), Generation(1), 0);
    let mut caller = layout_export_fixture_caller(operation, operation.generation);
    let mut snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    snapshot.links.push(ImageLink {
        id: "asset".into(), path: path.into(), hash: format!("blake3:{}", "a".repeat(64)),
        width: 1, height: 1, dpi: 72, color_profile: None, state: Some("ready".into()),
        proxy_data_url: proxy, artifact_kind: String::new(), artifact_ref: String::new(),
    });
    let link = snapshot.links.len() - 1;
    let page = &mut snapshot.pages[0];
    (page.background_drawing, page.parent_page_id) = (None, None);
    let layer_id = page.layers[0].id.clone();
    page.frames = vec![semio_s_artifact_layout_layout_model::Frame::Card { id: "card".into(), layer_id, bounds: semio_s_artifact_layout_layout_model::LayoutBounds { x: 10.0, y: 10.0, width: 80.0, height: 60.0, rotation: 0.0 }, locked: None, visible: None, card_kind: kind.into(), content: content.into(), link_id: Some("asset".into()) }];
    page.layers[0].object_ids = vec!["card".into()];
    let request = LayoutExportRequest {
        kind: LayoutExportKind::Svg, page_id: Some(page.id.clone()), snapshot: Arc::new(snapshot), preflight_json: None,
        parent_document_id: "original-card".into(), canonical_base_revision_hex: "21".repeat(32),
    };
    let mut job = LayoutExportJob::from_admitted(operation, (operation.operation, operation.generation), request,
        ArtifactOutputChunks::new(MAX_LAYOUT_EXPORT_OUTPUT_BYTES)).with_original_images();
    for _ in 0..200_000 {
        if job.stage == ExportStage::PackageCommit { break; }
        if job.required_original_image() == Some(link) && job.wants_card_original(link) {
            let Some(original) = original else { job.reject_original_card_asset(link); continue };
            let mut donor = OriginalDonor::new(OriginalPages::try_from_slice(original).unwrap()).unwrap_or_else(|_| panic!("original pages admit"));
            while !caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.admit_original_card_asset(link, &donor, cx)).unwrap() {}
            while !donor.terminal_is_empty() {
                caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| -> Result<(), OriginalTurnFailure> {
                    let body = cx.retained_grant().maximum_copy_bytes;
                    let demand = donor.next_demand(body)?;
                    semio_framework_job::close_original_effect_step(cx, demand, |effect| donor.step(body, effect))?;
                    Ok(())
                }).unwrap();
            }
            continue;
        }
        caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.advance_original_work(cx, None).map(|_| ())).unwrap();
    }
    assert!(job.stage == ExportStage::PackageCommit, "{kind} export finishes");
    let mut svg = vec![0; job.output.len];
    for (index, chunk) in svg.chunks_mut(512).enumerate() {
        let mut work = OutputWork::new(LAYOUT_EXPORT_FIXTURE_TURN);
        job.output.copy_range(index * 512, chunk, &mut work).unwrap();
    }
    let fallbacks = job.original_fallbacks().to_vec();
    let witness = Arc::clone(&job.request.as_ref().expect("an unclosed job owns its request").snapshot);
    job.begin_close();
    for _ in 0..200_000 {
        if job.terminal_is_empty() { break; }
        caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.close_step(cx)).unwrap();
    }
    assert!(job.terminal_is_empty());
    drop(witness);
    caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);
    (String::from_utf8(svg).unwrap(), fallbacks)
}

#[test]
fn card_exports_read_the_original_asset_of_every_kind_and_report_a_fallback() {
    let png = |color: [u8; 4]| semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: 2, height: 2, pixels: color.repeat(4) }).unwrap();
    let red = png([255, 0, 0, 255]);
    let proxy = format!("data:image/png;base64,{}", semio_s_artifact_layout_card_host::encode::base64(&png([0, 0, 255, 255])));
    let (exact, fallbacks) = card_export("image", "{}", "a.png", Some(proxy.clone()), Some(&red));
    assert!(fallbacks.is_empty() && exact.contains("<image "), "{exact}");
    let (preview, fallbacks) = card_export("image", "{}", "a.png", Some(proxy), None);
    assert_eq!(fallbacks, ["asset"]);
    assert_ne!(exact, preview);
    let svg: &[u8] = b"<svg xmlns='http://www.w3.org/2000/svg' width='8' height='8'><rect width='8' height='8' fill='#008000'/></svg>";
    let models: [(&str, &str, &[u8]); 5] = [
        ("vector", "a.svg", svg),
        ("model", "a.obj", include_bytes!("../../../../../../../../🔨️modules/🃏️card/🧩️extensions/🧊️model/🧫️fixtures/bracket.obj")),
        ("model", "a.stl", include_bytes!("../../../../../../../../🔨️modules/🃏️card/🧩️extensions/🧊️model/🧫️fixtures/portal.stl")),
        ("model", "a.ply", include_bytes!("../../../../../../../../🔨️modules/🃏️card/🧩️extensions/🧊️model/🧫️fixtures/sphere.ply")),
        ("model", "a.glb", include_bytes!("../../../../../../../../🔨️modules/🃏️card/🧩️extensions/🧊️model/🧫️fixtures/blocks.glb")),
    ];
    for (kind, path, bytes) in models {
        let (exact, fallbacks) = card_export(kind, "{}", path, None, Some(bytes));
        assert!(fallbacks.is_empty(), "{path}");
        let (missing, fallbacks) = card_export(kind, "{}", path, None, None);
        assert_eq!(fallbacks, ["asset"], "{path}");
        assert_ne!(exact, missing, "{path} is drawn from its original");
    }
}
