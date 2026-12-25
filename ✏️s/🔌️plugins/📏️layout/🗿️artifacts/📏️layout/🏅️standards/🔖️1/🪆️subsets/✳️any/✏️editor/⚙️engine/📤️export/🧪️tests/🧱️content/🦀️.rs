//! 🧪️ Content far beyond identifier size, and a document of many pages and pictures, export to every format.

use semio_framework_job::{Generation, Operation, OperationId, RevisionId};
use semio_plugin::app::ArtifactOutputChunks;
use semio_s_artifact_layout_layout_engine_export::{drive_job_batch, headless_batch_export, LayoutExportJob, LayoutExportKind, LayoutExportObserved, LayoutExportRequest, MAX_LAYOUT_EXPORT_OUTPUT_BYTES};
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds};

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn number(key: &str) -> usize {
    law()[key].as_u64().unwrap() as usize
}

/// 🖼️ A PNG data URL of at least `bytes` bytes of incompressible pixels.
fn preview(bytes: usize) -> String {
    let side = ((bytes as f64 / 4.0).sqrt().ceil() as u32).max(2);
    let mut state = 1_u32;
    let pixels = (0..side * side).flat_map(|_| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let [red, green, blue, _] = state.to_le_bytes();
        [red, green, blue, 255]
    }).collect();
    let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: side, height: side, pixels }).expect("png");
    format!("data:image/png;base64,{}", semio_s_artifact_layout_card_host::encode::base64(&png))
}

fn base() -> LayoutSnapshot {
    let mut doc = default_document();
    doc.background_drawing = None;
    for page in &mut doc.pages {
        (page.background_drawing, page.parent_page_id) = (None, None);
    }
    doc
}

fn picture(doc: &mut LayoutSnapshot, id: &str, proxy: String) {
    let mut link = default_document().links[0].clone();
    (link.id, link.path, link.proxy_data_url) = (id.into(), format!("{id}.png"), Some(proxy));
    doc.links.push(link);
}

fn frame(doc: &LayoutSnapshot, id: &str, link: &str) -> Frame {
    Frame::Image { id: id.into(), layer_id: doc.pages[0].layers[0].id.clone(), bounds: LayoutBounds { x: 10.0, y: 10.0, width: 40.0, height: 40.0, rotation: 0.0 }, locked: None, visible: None, link_id: link.into() }
}

fn export(doc: &LayoutSnapshot, format: &str) {
    let kind = match format {
        "png" => LayoutExportKind::Png,
        "svg" => LayoutExportKind::Svg,
        "pdf" => LayoutExportKind::Pdf,
        "step" => LayoutExportKind::Step,
        "idml" => LayoutExportKind::Idml,
        "dxf" => LayoutExportKind::Dxf,
        "dwg" => LayoutExportKind::Dwg,
        "package" => LayoutExportKind::Package,
        "json" => LayoutExportKind::Json,
        unknown => panic!("unknown format {unknown}"),
    };
    let commit = headless_batch_export(kind, doc, None, None).unwrap_or_else(|refusal| panic!("{format}: {refusal}"));
    assert!(!commit.data.is_empty(), "{format}");
}

#[test]
fn a_large_preview_and_a_long_story_export_to_every_format() {
    let mut doc = base();
    picture(&mut doc, "large", preview(number("previewBytes")));
    let large = frame(&doc, "large-frame", "large");
    doc.pages[0].layers[0].object_ids.push("large-frame".into());
    doc.pages[0].frames.push(large);
    let words = "Layout keeps every word of a long story. ";
    doc.stories[0].content = words.repeat(number("storyBytes").div_ceil(words.len()));
    doc.stories[0].style_runs.clear();
    assert!(doc.links.last().unwrap().proxy_data_url.as_ref().unwrap().len() >= number("previewBytes"));
    for format in law()["formats"].as_array().unwrap() {
        export(&doc, format.as_str().unwrap());
    }
}

#[test]
fn two_hundred_pages_with_a_hundred_pictures_pass_every_count() {
    let mut doc = base();
    let template = doc.pages[0].clone();
    let proxy = preview(16_384);
    let pictures = number("pictures");
    doc.pages = (0..number("pages")).map(|index| {
        let mut page = template.clone();
        page.id = format!("page-{}", index + 1);
        (page.frames, page.overrides) = (Vec::new(), Vec::new());
        page.layers[0].object_ids = Vec::new();
        page
    }).collect();
    doc.spreads[0].page_ids = doc.pages.iter().map(|page| page.id.clone()).collect();
    doc.spreads.truncate(1);
    for index in 0..pictures {
        let id = format!("photo-{index}");
        picture(&mut doc, &id, proxy.clone());
        let placed = frame(&doc, &format!("frame-{index}"), &id);
        doc.pages[index].layers[0].object_ids.push(format!("frame-{index}"));
        doc.pages[index].frames.push(placed);
    }
    for format in ["pdf", "idml", "dxf", "package", "json"] {
        export(&doc, format);
    }
}

#[test]
fn the_json_export_is_an_export_job_that_writes_the_whole_document_and_cancels() {
    let mut doc = base();
    doc.stories[0].content = "Grüße 🌍 \"quoted\"\n".repeat(400);
    doc.stories[0].style_runs.clear();
    let commit = headless_batch_export(LayoutExportKind::Json, &doc, None, None).expect("json");
    assert!(commit.filename.ends_with(".json"));
    assert_eq!((commit.mime_type.as_str(), commit.encoding.as_deref()), ("application/json", None));
    let read: serde_json::Value = serde_json::from_str(&commit.data).expect("serde_json reads the export");
    let native = semio_s_artifact_layout_layout_io::interchange::export_document("json", &doc, &mut |_| true).expect("native json");
    let native: serde_json::Value = serde_json::from_slice(&native.value).expect("native json");
    for key in ["pages", "stories"] {
        assert_eq!(read[key].as_array().map(Vec::len), native[key].as_array().map(Vec::len), "{key}");
    }
    assert_eq!(read["stories"][0]["content"].as_str(), Some(doc.stories[0].content.as_str()));
    let operation = Operation::new(OperationId(512), RevisionId(1), Generation(1), 1);
    let request = LayoutExportRequest { kind: LayoutExportKind::Json, page_id: None, snapshot: std::sync::Arc::new(doc), preflight_json: None, parent_document_id: "layout.json".into(), canonical_base_revision_hex: "0".repeat(64) };
    let job = LayoutExportJob::from_admitted(operation, (operation.operation, operation.generation), request, ArtifactOutputChunks::new(MAX_LAYOUT_EXPORT_OUTPUT_BYTES));
    let (observed, ()) = drive_job_batch(job, operation, operation.generation, true, "layout.export.json.cancel", || ());
    assert_eq!(observed, LayoutExportObserved::Cancelled);
}
