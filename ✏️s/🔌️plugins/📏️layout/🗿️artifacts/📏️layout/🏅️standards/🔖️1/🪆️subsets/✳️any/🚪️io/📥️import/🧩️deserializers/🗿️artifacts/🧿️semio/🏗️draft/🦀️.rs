//! 🏗️ The smallest valid layout that hub content needs: one spread, one content layer per page.
use semio_s_artifact_layout_layout_model::snapshot::{empty_layout_snapshot, LayoutSnapshot};
use semio_s_artifact_layout_layout_model::{Frame, ImageLink, Layer, LayoutBounds, LayoutRect, Page, PageColumns, PageMargins, Spread, TextStory, TextStyleRun, LAYOUT_DOCUMENT_SCHEMA};

use crate::interchange::{MAX_INTERCHANGE_ITEMS, MAX_INTERCHANGE_PAGES};

pub(crate) fn document() -> LayoutSnapshot {
    let mut doc = empty_layout_snapshot();
    doc.schema = LAYOUT_DOCUMENT_SCHEMA.into();
    doc.name = "Layout".into();
    doc.grid.baseline_grid = 12.0;
    doc
}

pub(crate) fn layer(page: &mut Page, id: String, name: String, visible: bool) {
    page.layer_ids.push(id.clone());
    page.layers.push(Layer { id, name, visible, locked: false, object_ids: Vec::new() });
}

pub(crate) fn page(doc: &LayoutSnapshot, width: f64, height: f64) -> Result<Page, String> {
    if doc.pages.len() >= MAX_INTERCHANGE_PAGES {
        return Err("layout.interchange.page-limit".into());
    }
    if !(width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 && width <= 1e7 && height <= 1e7) {
        return Err("layout.interchange.page-dimensions".into());
    }
    let number = doc.pages.len() + 1;
    Ok(Page { id: format!("page-{number}"), name: format!("Page {number}"), spread_id: "spread-1".into(), parent_page_id: None, width, height, margins: PageMargins { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 }, columns: PageColumns { count: 1, gutter: 0.0 }, guides: Vec::new(), layer_ids: Vec::new(), layers: Vec::new(), frames: Vec::new(), overrides: Vec::new(), groups: Vec::new(), background_drawing: None })
}

fn place(page: &mut Page, frame: Frame) -> Result<(), String> {
    if page.frames.len() >= MAX_INTERCHANGE_ITEMS {
        return Err("layout.interchange.item-limit".into());
    }
    if let Some(layer) = page.layers.iter_mut().find(|layer| layer.id == frame.layer_id()) {
        layer.object_ids.push(frame.id().to_string());
    }
    page.frames.push(frame);
    Ok(())
}

pub(crate) fn rect(page: &mut Page, layer_id: &str, bounds: LayoutBounds, fill: Option<[f32; 4]>, stroke: Option<[f32; 4]>) -> Result<(), String> {
    let id = format!("{}-rect-{}", page.id, page.frames.len() + 1);
    place(page, Frame::Rect { id, layer_id: layer_id.into(), bounds, locked: None, visible: None, fill, stroke })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn text(doc: &mut LayoutSnapshot, page: &mut Page, layer_id: &str, bounds: LayoutBounds, inset: LayoutRect, content: String, runs: Vec<TextStyleRun>) -> Result<(), String> {
    let id = format!("{}-text-{}", page.id, page.frames.len() + 1);
    let story_id = format!("story-{id}");
    doc.stories.push(TextStory { id: story_id.clone(), content, style_runs: runs });
    place(page, Frame::Text { id, layer_id: layer_id.into(), bounds, locked: None, visible: None, story_id, thread_next: None, columns: 1, inset, wrap_mode: "none".into(), vertical_align: None })
}

/// 🖼️ An image frame whose link keeps the picture itself.
pub(crate) fn image(doc: &mut LayoutSnapshot, page: &mut Page, layer_id: &str, bounds: LayoutBounds, mime: &str, bytes: &[u8]) -> Result<(), String> {
    let (extension, kind) = match mime {
        "image/png" => ("png", "s.stdio.png"),
        "image/jpeg" => ("jpg", "s.stdio.jpeg"),
        "image/gif" => ("gif", "s.stdio.gif"),
        "image/svg+xml" => ("svg", "s.stdio.svg"),
        _ => return Err("layout.import.image-codec".into()),
    };
    let id = format!("{}-image-{}", page.id, page.frames.len() + 1);
    let link_id = format!("link-{id}");
    let size = |offset: usize| bytes.get(offset..offset + 4).and_then(|value| value.try_into().ok()).map(u32::from_be_bytes);
    let (width, height) = match (mime == "image/png", size(16), size(20)) {
        (true, Some(width), Some(height)) => (width, height),
        _ => (bounds.width.round().max(1.0) as u32, bounds.height.round().max(1.0) as u32),
    };
    doc.links.push(ImageLink { id: link_id.clone(), path: format!("{id}.{extension}"), hash: String::new(), width, height, dpi: 72, color_profile: None, state: Some("ok".into()), proxy_data_url: Some(format!("data:{mime};base64,{}", semio_framework_io_base64::base64_standard_encode(bytes))), artifact_kind: kind.into(), artifact_ref: String::new() });
    place(page, Frame::Image { id, layer_id: layer_id.into(), bounds, locked: None, visible: None, link_id })
}

pub(crate) fn finish(mut doc: LayoutSnapshot) -> Result<LayoutSnapshot, String> {
    if doc.pages.is_empty() {
        return Err("layout.import.empty".into());
    }
    doc.spreads = vec![Spread { id: "spread-1".into(), name: "Spread 1".into(), page_ids: doc.pages.iter().map(|page| page.id.clone()).collect() }];
    semio_s_artifact_layout_layout_model::validation::validate_document(&doc).map_err(|error| error.to_string())?;
    Ok(doc)
}
