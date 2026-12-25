//! 🧪️ Page choice, multi-page archives, raster scale and picture reduction of the neutral page fixture.
//! `SEMIO_EXPORT_PAGES` keeps the files for the third-party reader oracle in the ticket folder.

use semio_framework_job::{Generation, InteractiveJob, Operation, RevisionId};
use semio_plugin::app::ArtifactOutputChunks;
use semio_s_artifact_layout_layout_engine_export::{drive_job_batch, headless_page_export, layout_export_fixture_caller, LayoutExportObserved, page_selection, LayoutExportCommit, LayoutExportJob, LayoutExportKind, LayoutExportRequest, LayoutExportWorkTurn, PageSet, LAYOUT_EXPORT_FIXTURE_STOCK, LAYOUT_EXPORT_FIXTURE_TURN, LAYOUT_EXPORT_FIXTURE_TURN_BUDGET, MAX_LAYOUT_EXPORT_OUTPUT_BYTES};
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds};
use std::sync::Arc;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn document() -> LayoutSnapshot {
    let law = law();
    let mut doc = default_document();
    doc.name = law["document"].as_str().unwrap().into();
    doc.background_drawing = None;
    let template = doc.pages[0].clone();
    doc.pages = law["pages"].as_array().unwrap().iter().enumerate().map(|(index, row)| {
        let mut page = template.clone();
        (page.id, page.width, page.height) = (format!("page-{}", index + 1), row["width"].as_f64().unwrap(), row["height"].as_f64().unwrap());
        (page.background_drawing, page.parent_page_id) = (None, None);
        page.overrides.clear();
        let fill: [f32; 4] = std::array::from_fn(|channel| row["fill"][channel].as_f64().unwrap() as f32);
        page.frames = vec![Frame::Rect { id: format!("rect-{}", index + 1), layer_id: page.layers[0].id.clone(), bounds: LayoutBounds { x: 0.0, y: 0.0, width: page.width / 2.0, height: page.height / 2.0, rotation: 0.0 }, locked: None, visible: None, fill: Some(fill), stroke: None }];
        page.layers[0].object_ids = vec![format!("rect-{}", index + 1)];
        page
    }).collect();
    doc
}

fn bytes(commit: &LayoutExportCommit) -> Vec<u8> {
    match commit.encoding.as_deref() {
        Some(_) => semio_s_artifact_layout_layout_engine_export_primitives::decode_base64(&commit.data).expect("base64"),
        None => commit.data.clone().into_bytes(),
    }
}

/// 🗂️ The stored files of an archive, read from its central directory.
fn stored(archive: &[u8]) -> Vec<(String, Vec<u8>)> {
    let word = |at: usize| u32::from_le_bytes(archive[at..at + 4].try_into().unwrap()) as usize;
    let short = |at: usize| u16::from_le_bytes(archive[at..at + 2].try_into().unwrap()) as usize;
    let end = archive.len() - 22;
    assert_eq!(word(end), 0x0605_4b50, "end of central directory");
    let mut at = word(end + 16);
    (0..short(end + 10)).map(|_| {
        assert_eq!(word(at), 0x0201_4b50, "central record");
        let (size, length, local) = (word(at + 24), short(at + 28), word(at + 42));
        let name = String::from_utf8(archive[at + 46..at + 46 + length].to_vec()).unwrap();
        let data = local + 30 + short(local + 26);
        let body = archive[data..data + size].to_vec();
        assert_eq!(word(at + 16) as u32, semio_s_artifact_layout_layout_engine_export_primitives::crc32_update(0, &body), "{name} checksum");
        at += 46 + length;
        (name, body)
    }).collect()
}

fn keep(name: &str, bytes: &[u8]) {
    if let Ok(folder) = std::env::var("SEMIO_EXPORT_PAGES") {
        std::fs::write(format!("{folder}/{name}"), bytes).expect("write oracle input");
    }
}

#[test]
fn chosen_pages_download_as_one_archive_with_readable_names() {
    let doc = document();
    keep("law.json", include_bytes!("🔣️.json"));
    for (row, case) in law()["cases"].as_array().unwrap().iter().enumerate() {
        let pages = page_selection(case["choice"].as_str().unwrap(), 0, doc.pages.len()).expect("choice");
        let scale = case["scale"].as_f64().unwrap();
        for kind in [LayoutExportKind::Png, LayoutExportKind::Svg] {
            let extension = kind.extension();
            let commit = headless_page_export(kind, &doc, pages, if kind == LayoutExportKind::Png { scale } else { 1.0 }).expect("export");
            assert_eq!((commit.mime_type.as_str(), commit.filename.as_str()), ("application/zip", format!("Demo.{extension}.zip").as_str()));
            let archive = bytes(&commit);
            keep(&format!("case-{row}-{extension}.zip"), &archive);
            let files = stored(&archive);
            let names: Vec<String> = case["names"].as_array().unwrap().iter().map(|name| format!("{}.{extension}", name.as_str().unwrap())).collect();
            assert_eq!(files.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>(), names);
            for (index, (name, body)) in files.iter().enumerate() {
                if kind == LayoutExportKind::Png {
                    let image = semio_framework_pixels::decode_png(body).expect("png");
                    assert_eq!(serde_json::json!([image.width, image.height]), case["sizes"][index], "{name}");
                } else {
                    let svg = std::str::from_utf8(body).expect("svg");
                    assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>") && svg.matches("<svg ").count() == 1, "{name}: {svg}");
                    assert_eq!(svg.matches("<path ").count(), 1, "{name} holds its own page only");
                }
            }
        }
        let pdf = bytes(&headless_page_export(LayoutExportKind::Pdf, &doc, pages, 1.0).expect("pdf"));
        keep(&format!("case-{row}.pdf"), &pdf);
        let parsed = lopdf::Document::load_mem(&pdf).expect("a third-party reader opens the pdf");
        assert_eq!(parsed.get_pages().len(), pages.count());
    }
}

#[test]
fn one_chosen_page_is_a_plain_file() {
    let doc = document();
    let commit = headless_page_export(LayoutExportKind::Png, &doc, PageSet::single(2), 1.0).expect("png");
    assert_eq!(commit.mime_type, "image/png");
    let image = semio_framework_pixels::decode_png(&bytes(&commit)).expect("png");
    assert_eq!((image.width, image.height), (60, 90));
    assert_eq!(image.pixels[..4], [0, 0, 255, 255]);
}

fn job(kind: LayoutExportKind, doc: LayoutSnapshot, pages: PageSet) -> (LayoutExportJob, Operation) {
    let operation = Operation::new(semio_framework_job::allocate_operation_id(), RevisionId(0), Generation(0), 0);
    let request = LayoutExportRequest { kind, page_id: None, snapshot: Arc::new(doc), preflight_json: None, parent_document_id: "layout.pages".into(), canonical_base_revision_hex: "0".repeat(64) };
    (LayoutExportJob::from_admitted(operation, (operation.operation, operation.generation), request, ArtifactOutputChunks::new(MAX_LAYOUT_EXPORT_OUTPUT_BYTES)).with_pages(pages), operation)
}

/// 🚶️ Runs `turns` job turns at most, cancels if the export is still running, and closes it; returns the turns that ran and the losses.
fn run(kind: LayoutExportKind, doc: LayoutSnapshot, pages: PageSet, turns: usize) -> (usize, bool, Vec<(String, String)>) {
    let (mut job, operation) = job(kind, doc, pages);
    let mut caller = layout_export_fixture_caller(operation, operation.generation);
    let (mut spent, mut ready) = (0, false);
    while spent < turns && !ready {
        assert!(spent < LAYOUT_EXPORT_FIXTURE_TURN_BUDGET, "the export never finished");
        ready = caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.advance_original_work(cx, None)).expect("turn") == LayoutExportWorkTurn::Ready;
        spent += 1;
    }
    let losses = job.losses();
    if !ready {
        caller.cancel().cancel_now();
        assert_eq!(caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.advance_original_work(cx, None)).expect("cancelled turn"), LayoutExportWorkTurn::Pending);
    }
    job.begin_close();
    for _ in 0..LAYOUT_EXPORT_FIXTURE_TURN_BUDGET {
        if job.terminal_is_empty() {
            break;
        }
        caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.close_step(cx)).expect("close turn");
    }
    assert!(job.terminal_is_empty());
    caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);
    (spent, ready, losses)
}

#[test]
fn a_multi_page_export_runs_in_turns_and_stops_between_pages() {
    for kind in [LayoutExportKind::Png, LayoutExportKind::Svg, LayoutExportKind::Pdf] {
        let (turns, ready, _) = run(kind, document(), PageSet::first(3), usize::MAX);
        assert!(ready && turns > 30, "{turns}");
        let (spent, ready, _) = run(kind, document(), PageSet::first(3), turns / 2);
        assert!(!ready && spent == turns / 2);
    }
}

#[test]
fn a_picture_beyond_the_output_resolution_is_reduced_and_reported() {
    let law = law();
    let (side, shown) = (law["picture"]["pixels"].as_u64().unwrap() as u32, law["picture"]["shown"].as_f64().unwrap());
    let mut doc = document();
    let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: side, height: side, pixels: [200, 40, 40, 255].repeat((side * side) as usize) }).expect("png");
    let mut link = default_document().links[0].clone();
    (link.id, link.path, link.proxy_data_url) = ("large".into(), "large.png".into(), Some(format!("data:image/png;base64,{}", semio_s_artifact_layout_card_host::encode::base64(&png))));
    doc.links = vec![link];
    let page = &mut doc.pages[0];
    page.frames = vec![Frame::Image { id: "picture".into(), layer_id: page.layers[0].id.clone(), bounds: LayoutBounds { x: 1.0, y: 1.0, width: shown, height: shown, rotation: 0.0 }, locked: None, visible: None, link_id: "large".into() }];
    page.layers[0].object_ids = vec!["picture".into()];
    let pdf = bytes(&headless_page_export(LayoutExportKind::Pdf, &doc, PageSet::single(0), 1.0).expect("pdf"));
    keep("picture.pdf", &pdf);
    let parsed = lopdf::Document::load_mem(&pdf).expect("pdf");
    let widths: Vec<i64> = parsed.objects.values().filter_map(|object| object.as_stream().ok()).filter(|stream| stream.dict.get(b"Subtype").and_then(lopdf::Object::as_name).is_ok_and(|name| name == b"Image")).map(|stream| stream.dict.get(b"Width").and_then(lopdf::Object::as_i64).expect("width")).collect();
    assert_eq!(widths, vec![law["picture"]["pdfPixels"].as_i64().unwrap(); 2], "the picture and its alpha mask");
    let (_, ready, losses) = run(LayoutExportKind::Pdf, doc.clone(), PageSet::single(0), usize::MAX);
    assert!(ready && losses.contains(&("layout.export.image-downscaled".to_owned(), "large.png".to_owned())), "{losses:?}");
    let (_, ready, losses) = run(LayoutExportKind::Png, doc, PageSet::single(0), usize::MAX);
    assert!(ready && !losses.iter().any(|(code, _)| code == "layout.export.image-downscaled"), "a PNG at its own resolution loses nothing it could show: {losses:?}");
}

#[test]
fn print_resolutions_download_as_compressed_png() {
    for row in law()["print"].as_array().unwrap() {
        let mut doc = document();
        (doc.pages[0].width, doc.pages[0].height) = (row["width"].as_f64().unwrap(), row["height"].as_f64().unwrap());
        if let Frame::Rect { bounds, .. } = &mut doc.pages[0].frames[0] {
            (bounds.width, bounds.height) = (40.0, 30.0);
        }
        let commit = headless_page_export(LayoutExportKind::Png, &doc, PageSet::single(0), row["dpi"].as_f64().unwrap() / 72.0).expect("png");
        let png = bytes(&commit);
        let name = row["name"].as_str().unwrap();
        keep(&format!("{name}.png"), &png);
        let size = [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()));
        assert_eq!(serde_json::json!(size), row["pixels"], "{name}");
        let raw = u64::from(size[1]) * (u64::from(size[0]) * 4 + 1);
        assert!((png.len() as u64) < raw / 20, "{name}: {} of {raw}", png.len());
    }
}

#[test]
fn a_png_past_the_download_cap_stops_with_the_same_refusal() {
    let law = law();
    let (job, operation) = job(LayoutExportKind::Png, document(), PageSet::single(0));
    let job = job.with_raster_scale(law["beyond"]["scale"].as_f64().unwrap()).with_png_cap(law["beyond"]["cap"].as_u64().unwrap() as usize);
    let (observed, ()) = drive_job_batch(job, operation, operation.generation, false, "layout.export.cap", || ());
    let LayoutExportObserved::Fault(refusal) = observed else { panic!("beyond the cap: {observed:?}") };
    assert!(refusal.contains("raster-dimension-limit"), "{refusal}");
}

#[test]
fn a_multi_page_export_names_the_page_it_is_on() {
    for kind in [LayoutExportKind::Png, LayoutExportKind::Svg, LayoutExportKind::Pdf] {
        let (mut job, operation) = job(kind, document(), PageSet::first(3));
        let mut caller = layout_export_fixture_caller(operation, operation.generation);
        let mut seen = Vec::new();
        for _ in 0..LAYOUT_EXPORT_FIXTURE_TURN_BUDGET {
            let turn = caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.advance_original_work(cx, None)).expect("turn");
            if let Some((page, total)) = job.page_progress() {
                assert_eq!(total, 3);
                if seen.last() != Some(&page) {
                    seen.push(page);
                }
            }
            if turn == LayoutExportWorkTurn::Ready {
                break;
            }
        }
        assert!(seen.windows(2).filter(|pair| pair[1] < pair[0]).count() <= 1 && [1, 2, 3].iter().all(|page| seen.contains(page)), "{} {seen:?}", kind.extension());
        job.begin_close();
        while !job.terminal_is_empty() {
            caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.close_step(cx)).expect("close turn");
        }
        caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);
    }
}
