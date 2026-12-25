//! 🖱️ 🖱️ Layout play app commands command — `canvas-drop`.

use crate::{add_frame, add_page, cards};
use crate::config::LayoutConfig;
use crate::config::LayoutConfigMutation;
use crate::modes::edit::windows::blueprint::config::{current, LayoutWindowConfig};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Shared
/// 🖱️ A surface id names its blueprint/preview surface directly (`"layout.play.blueprint"` /
/// `"layout.play.preview"`); an absent id defaults to blueprint (the interactive authoring surface).
fn surface_is_blueprint(surface_id: Option<&str>) -> bool {
    surface_id.is_none_or(|surface| surface.contains("blueprint"))
}

fn screen_to_world_for_surface(config: &LayoutWindowConfig, sx: f64, sy: f64, width: f64, height: f64) -> (f64, f64) {
    let camera_runtime = &config.camera;
    let camera = semio_framework_canvas::camera::Camera { x: camera_runtime.x, y: camera_runtime.y, zoom: camera_runtime.zoom.max(0.0001) };
    let viewport = semio_framework_canvas::camera::Viewport { width: width.max(1.0) as u32, height: height.max(1.0) as u32, dpr: 1.0 };
    let world = semio_framework_canvas::camera::screen_to_world(&camera, &viewport, semio_framework_canvas::Point::new(sx, sy));
    (world.x, world.y)
}

//#endregion 🔖️Shared








#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "canvas-drop")]
pub struct CanvasDrop {
    pub surface_id: Option<String>,
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[value(default)]
    pub artifact_ref: String,
    #[value(default)]
    pub proxy_data_url: String,
    #[value(skip_serializing_if = "Option::is_none")]
    pub source_document_id: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub source_link_id: Option<String>,
}

/// 📷️ The stored original a picture's preview stands for: its BLAKE3 address as 64 hex digits and its turned pixel size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PictureOriginal<'a> {
    pub hash: &'a str,
    pub width: u32,
    pub height: u32,
}

fn native_artifact_kind(kind: &str) -> Option<&'static str> {
    crate::native_artifact_kind(kind)
}

/// 📎️ The drop kind of a plain file: its `artifact_ref` is the file name and its `proxy_data_url` the content.
pub const FILE_DROP_KIND: &str = "file";

const IMAGE_SIZE: [f64; 2] = [200.0, 120.0];

/// 📏️ The gap between files that arrive together.
const DROP_GAP: f64 = 16.0;

/// 🧮️ The first spot at or after `(x, y)`, in reading order, where a `width` by `height` frame covers no linked frame of `page`.
fn free_spot(page: &semio_s_artifact_layout_layout_model::Page, mut x: f64, mut y: f64, [width, height]: [f64; 2]) -> (f64, f64) {
    let linked = || page.frames.iter().filter(|frame| frame.link_id().is_some()).map(semio_s_artifact_layout_layout_model::Frame::bounds);
    while let Some(taken) = linked().find(|taken| x < taken.x + taken.width && taken.x < x + width && y < taken.y + taken.height && taken.y < y + height) {
        x = taken.x + taken.width + DROP_GAP;
        if x + width > page.width {
            x = DROP_GAP;
            y = taken.y + taken.height + DROP_GAP;
        }
    }
    (x, y)
}

fn source_missing() -> Fault {
    crate::faults::SOURCE_MISSING.fault()
}

/// 🃏️ The card that reads the file a drop carries.
fn dropped_card(payload: &CanvasDrop) -> Option<&'static cards::CardEntry> {
    let name = if payload.kind == FILE_DROP_KIND { payload.artifact_ref.as_str() } else { "" };
    if payload.source_link_id.is_some() {
        return None;
    }
    cards::for_media(cards::data_url_mime(&payload.proxy_data_url), name)
}

fn place_linked(payload: &CanvasDrop, original: Option<PictureOriginal<'_>>, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>, x: f64, y: f64) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    use semio_s_artifact_layout_layout_mutations_frames::create_frame::CreateFrame;
    use semio_s_artifact_layout_layout_mutations_content::create_link::CreateLink;
    use semio_s_artifact_layout_layout_model::{Frame, ImageLink, LayoutBounds};

    let config = current(cfg);
    let Some(page) = crate::canvas::page_or_first(doc.snapshot, &config.active_page_id) else { return Ok(Emit::default()) };
    let operation = doc.operation()?;
    let document_id = operation.parent_document_id.as_str();
    let mut artifact_mutations = Vec::new();
    let link_id = match (&payload.source_document_id, &payload.source_link_id) {
        (None, None) => {
            let file = payload.kind == FILE_DROP_KIND;
            let artifact_kind = native_artifact_kind(&payload.kind).unwrap_or_default();
            if payload.artifact_ref.is_empty() && payload.proxy_data_url.is_empty() {
                return Err(source_missing());
            }
            if file && dropped_card(payload).is_none() && !cards::data_url_mime(&payload.proxy_data_url).starts_with("image/") {
                return Err(crate::faults::MEDIA_UNSUPPORTED.fault());
            }
            let link_id = operation.entity_id("link", "canvas-drop-link")?;
            artifact_mutations.push(LayoutMutation::CreateLink(CreateLink {
                index: None,
                link: ImageLink {
                    id: link_id.clone(),
                    path: if file { payload.artifact_ref.clone() } else { String::new() },
                    hash: original.map_or_else(String::new, |original| format!("blake3:{}", original.hash)),
                    width: original.map_or(0, |original| original.width),
                    height: original.map_or(0, |original| original.height),
                    dpi: 72,
                    color_profile: None,
                    state: Some("ready".into()),
                    proxy_data_url: (!payload.proxy_data_url.is_empty()).then(|| payload.proxy_data_url.clone()),
                    artifact_kind: artifact_kind.into(),
                    artifact_ref: if file { String::new() } else { payload.artifact_ref.clone() },
                },
            }));
            link_id
        }
        (Some(source_document_id), Some(link_id))
            if payload.kind == "image" && document_id == source_document_id.as_str()
                && payload.artifact_ref.is_empty() && payload.proxy_data_url.is_empty()
                && doc.snapshot.links.iter().any(|link| &link.id == link_id) => link_id.clone(),
        _ => return Err(source_missing()),
    };
    let frame_id = operation.entity_id("frame", "canvas-drop-frame")?;
    let layer_id = crate::canvas::owning_layer(page, &mut artifact_mutations).ok_or_else(|| crate::faults::LAYER_LOCKED.fault())?;
    let frame = match dropped_card(payload) {
        Some(card) => cards::frame(card, frame_id.clone(), layer_id.clone(), x, y, Some(link_id)),
        None => Frame::Image { id: frame_id.clone(), layer_id: layer_id.clone(), bounds: LayoutBounds { x, y, width: IMAGE_SIZE[0], height: IMAGE_SIZE[1], rotation: 0.0 }, locked: None, visible: None, link_id },
    };
    artifact_mutations.push(LayoutMutation::CreateFrame(CreateFrame {
        page_id: page.id.clone(), frame, index: Some(page.frames.len()), layer_id: Some(layer_id),
    }));
    Ok(Emit {
        artifact_mutations,
        effects: vec![crate::layout_select_effect(std::slice::from_ref(&frame_id), "replace")],
        ..Default::default()
    })
}

/// 📂️ Places the card that reads a dropped file, centred on `at` in page coordinates, else on the page, beside the files it would cover.
pub fn place_file(name: &str, data_url: &str, original: Option<PictureOriginal<'_>>, at: Option<(f64, f64)>, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let Some(page) = crate::canvas::page_or_first(doc.snapshot, &current(cfg).active_page_id) else { return Ok(Emit::default()) };
    let payload = CanvasDrop { surface_id: None, kind: FILE_DROP_KIND.into(), x: 0.0, y: 0.0, width: 1.0, height: 1.0, artifact_ref: name.into(), proxy_data_url: data_url.into(), source_document_id: None, source_link_id: None };
    let [width, height] = dropped_card(&payload).map_or(IMAGE_SIZE, |card| card.descriptor.default_size);
    let (x, y) = at.unwrap_or((page.width / 2.0, page.height / 2.0));
    let (x, y) = free_spot(page, x - width / 2.0, y - height / 2.0, [width, height]);
    place_linked(&payload, original, doc, cfg, x, y)
}

/// 📄️ The page the dropping window shows, which the delegated add commands are addressed to.
fn window_page_id(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Option<String> {
    crate::canvas::page_or_first(doc.snapshot, &current(cfg).active_page_id).map(|page| page.id.clone())
}

/// 🐛️ Delegates document creation to `add_page`/`add_frame`'s own handlers so "drop adds content"
/// has one implementation, then always clears the drag-ghost regardless of surface/outcome.
pub fn handle(payload: &CanvasDrop, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let blueprint = surface_is_blueprint(payload.surface_id.as_deref());
    if !blueprint {
        return Ok(Emit::default());
    }
    let (wx, wy) = screen_to_world_for_surface(&current(cfg), payload.x, payload.y, payload.width, payload.height);
    if payload.source_link_id.is_some() || payload.source_document_id.is_some() || payload.kind == FILE_DROP_KIND || native_artifact_kind(&payload.kind).is_some() {
        place_linked(payload, None, doc, cfg, wx, wy)
    } else if payload.kind == "page" {
        add_page::handle(&add_page::AddPage { after_page_id: window_page_id(doc, cfg) }, doc, cfg)
    } else {
        add_frame::handle(&add_frame::AddFrame { kind: payload.kind.clone(), x: Some(wx), y: Some(wy), page_id: window_page_id(doc, cfg) }, doc, cfg)
    }
}

