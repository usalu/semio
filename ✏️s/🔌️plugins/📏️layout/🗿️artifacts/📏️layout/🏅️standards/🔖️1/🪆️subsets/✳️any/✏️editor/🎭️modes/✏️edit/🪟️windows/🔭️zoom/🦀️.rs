//! 🔭️ Layout window actions `zoomToPage` and `zoomToSelection`: the framing request that the host resolves against the window's measured viewport, declared once for Blueprint and Preview.

use semio_framework_canvas::camera::CONTENT_FIT_PADDING_PX;
use crate::canvas::page_or_first;
use crate::modes::edit::windows::blueprint::config::LayoutWindowSet;
use crate::modes::edit::windows::config_record::LayoutFraming;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{LayoutBounds, LayoutCamera, Page};
use crate::set_window_option::{SHOW_GUIDES, SHOW_INHERITED_FRAMES, SHOW_MARGINS, SHOW_RULERS, SNAPPING};
use semio_plugin::Fault;
use semio_plugin::{ActionDefinition, ActionKind};
use semio_ui_locale::LocalizedLabel;

pub const ZOOM_TO_PAGE: &str = "zoomToPage";
pub const ZOOM_TO_SELECTION: &str = "zoomToSelection";
pub const ZOOM_TO_PAGE_KEYS: &str = "shift+1";
pub const ZOOM_TO_SELECTION_KEYS: &str = "shift+2";
pub const PADDING: f64 = CONTENT_FIT_PADDING_PX as f64;

/// 🪪️ The framing revision of one dispatch: a fold of the admitted operation's identity (seed and id), unique per dispatch and identical on replay; without an operation it folds the window's previous revision and `discriminator`. Never 0 (absent) and never `previous`.
pub fn framing_revision(previous: u32, operation: Option<&semio_plugin::AppOperationContext>, discriminator: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    let mut fold = |bytes: &[u8]| bytes.iter().for_each(|byte| hash = (hash ^ u32::from(*byte)).wrapping_mul(0x0100_0193));
    match operation {
        Some(operation) => {
            fold(operation.authoring_seed.as_bytes());
            fold(&operation.operation_id.to_le_bytes());
        }
        None => fold(&previous.to_le_bytes()),
    }
    fold(discriminator.as_bytes());
    match hash {
        0 => 1,
        hash if hash == previous => hash.wrapping_add(1).max(1),
        hash => hash,
    }
}

/// 📄️ The extent `[x, y, w, h]` of `page` in its own coordinates.
pub fn page_bounds(page: &Page) -> [f64; 4] {
    [0.0, 0.0, page.width, page.height]
}

/// 🧭️ The axis-aligned extent `[x, y, w, h]` of `bounds` turned by its rotation about its centre, as the canvas draws it.
pub fn frame_extent(bounds: &LayoutBounds) -> [f64; 4] {
    let (sin, cos) = bounds.rotation.sin_cos();
    let (width, height) = (cos.abs() * bounds.width + sin.abs() * bounds.height, sin.abs() * bounds.width + cos.abs() * bounds.height);
    [bounds.x + (bounds.width - width) * 0.5, bounds.y + (bounds.height - height) * 0.5, width, height]
}

/// 🎯️ The union of the rotated extents of the selected frames of `page`, or `None` when none of them lies on it.
pub fn selection_bounds(page: &Page, selected: &[String]) -> Option<[f64; 4]> {
    page.frames.iter().filter(|frame| selected.iter().any(|id| id == frame.id())).map(|frame| frame_extent(frame.bounds())).fold(None, |union: Option<[f64; 4]>, [x0, y0, width0, height0]| {
        let (x1, y1) = (x0 + width0, y0 + height0);
        Some(match union {
            None => [x0, y0, x1 - x0, y1 - y0],
            Some([x, y, width, height]) => [x.min(x0), y.min(y0), (x + width).max(x1) - x.min(x0), (y + height).max(y1) - y.min(y0)],
        })
    })
}

/// 🛡️ A page id the document does not hold is refused.
pub fn validate_page(doc: &LayoutSnapshot, page_id: &str) -> Result<(), Fault> {
    doc.pages.iter().any(|page| page.id == page_id).then_some(()).ok_or_else(|| crate::faults::PAGE_UNKNOWN.fault())
}

/// 🛡️ A camera with a non-finite coordinate or a non-positive zoom is refused.
pub fn validate_camera(camera: &LayoutCamera) -> Result<(), Fault> {
    (camera.x.is_finite() && camera.y.is_finite() && camera.zoom.is_finite() && camera.zoom > 0.0).then_some(()).ok_or_else(|| crate::faults::CAMERA_INVALID.fault())
}

/// ☑️ The config set a chrome option switch writes; an unknown option is refused.
pub fn window_option_set(option: &str, enabled: bool) -> Result<LayoutWindowSet, Fault> {
    let mut set = LayoutWindowSet::default();
    match option {
        SHOW_GUIDES => set.show_guides = Some(enabled),
        SHOW_MARGINS => set.show_margins = Some(enabled),
        SHOW_INHERITED_FRAMES => set.show_inherited_frames = Some(enabled),
        SHOW_RULERS => set.show_rulers = Some(enabled),
        SNAPPING => set.snapping = Some(enabled),
        _ => return Err(crate::faults::WINDOW_OPTION_UNKNOWN.fault()),
    }
    Ok(set)
}

/// 🪟️ The framing the window publishes: its explicit request, else the default request that fits the active page, whose revision is the page's identity so the host refits whenever the page changes.
pub fn window_framing(doc: &LayoutSnapshot, page_id: &str, framing: &LayoutFraming) -> Option<semio_plugin::Canvas2dFraming> {
    framing.scene().or_else(|| {
        let page = page_or_first(doc, page_id)?;
        LayoutFraming::request(page_bounds(page), PADDING, framing_revision(0, None, &page.id)).scene()
    })
}

/// 🔭️ The framing request that fits the window's active page: the host measures the viewport and fits the camera once per revision.
pub fn zoom_to_page(doc: &LayoutSnapshot, page_id: &str, revision: u32) -> Result<LayoutFraming, Fault> {
    let page = page_or_first(doc, page_id).ok_or_else(|| crate::faults::PAGE_UNKNOWN.fault())?;
    Ok(LayoutFraming::request(page_bounds(page), PADDING, revision))
}

/// 🎯️ The framing request that fits the selected frames of the window's active page.
pub fn zoom_to_selection(doc: &LayoutSnapshot, page_id: &str, selected: &[String], revision: u32) -> Result<LayoutFraming, Fault> {
    let page = page_or_first(doc, page_id).ok_or_else(|| crate::faults::PAGE_UNKNOWN.fault())?;
    let bounds = selection_bounds(page, selected).ok_or_else(|| crate::faults::SELECTION_REQUIRED.fault())?;
    Ok(LayoutFraming::request(bounds, PADDING, revision))
}

/// 🧱️ Stitched into the layout app manifest: the page fit with its labels and shortcut.
pub fn page_definition() -> ActionDefinition {
    ActionDefinition { keys: Some(ZOOM_TO_PAGE_KEYS.into()), ..ActionDefinition::new(ZOOM_TO_PAGE, LocalizedLabel::native("Zoom to Page", "Auf Seite zoomen"), ActionKind::View, "scan") }
}

/// 🧱️ Stitched into the layout app manifest: the selection fit with its labels and shortcut.
pub fn selection_definition() -> ActionDefinition {
    ActionDefinition { keys: Some(ZOOM_TO_SELECTION_KEYS.into()), ..ActionDefinition::new(ZOOM_TO_SELECTION, LocalizedLabel::native("Zoom to Selection", "Auf Auswahl zoomen"), ActionKind::View, "zoom-in") }
}
