//! 🔭️ PDF page view: ephemeral local zoom and page navigation, text search and the page thumbnail strip, as pure logic over a snapshot.
//! Nothing here touches the document and nothing here knows page painting. [Canvas camera](https://www.w3.org/TR/css-transforms-1/)

use semio_plugin::Canvas2dScene;
use semio_s_artifact_stdio_pdf_page_coordinates::PageViewport;
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
use serde_json::{json, Value};

#[path = "🎬️actions/🦀️.rs"]
mod actions;
pub use self::actions::*;

#[path = "🪟️page-window/🦀️.rs"]
mod page_window;
pub use self::page_window::*;

#[path = "🔢️page-number/🦀️.rs"]
mod page_numbers;
pub use self::page_numbers::*;

#[path = "🔍️search/🦀️.rs"]
mod search;
pub use self::search::*;

#[path = "🖼️thumbnails/🦀️.rs"]
mod thumbnails;
pub use self::thumbnails::*;

#[path = "🧰️tools/🦀️.rs"]
mod tools;
pub use self::tools::*;

#[path = "🆚️compare/🦀️.rs"]
mod compare;
pub use self::compare::*;

#[path = "♿️accessibility/🦀️.rs"]
mod accessibility;
pub use self::accessibility::*;

#[path = "📖️spread/🦀️.rs"]
mod spread;
pub use self::spread::*;

//#region 🔭️View
pub const ZOOM_MIN: f64 = 0.1;
pub const ZOOM_MAX: f64 = 8.0;
pub const ZOOM_STEPS: [f64; 11] = [0.1, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0, 8.0];
/// 🔤️ The armed tool that drags out character selections instead of picking objects.
pub const TEXT_TOOL: &str = "select-text";
/// 📍️ The object kinds the next click on a page places.
pub const ARMED_PLACEMENTS: [&str; 17] = [TEXT_TOOL, "ink", "signature", "crop", "text", "rectangle", "ellipse", "line", "image", "note", "freeText", "stamp", "text-field", "checkbox-field", "radio-field", "list-field", "button-field"];
const FIT_MARGIN: f64 = 16.0;
const PAGE_GAP: f64 = 16.0;

/// 🖍️ One scene layer drawn above the page (search highlights).
pub type OverlayLayer = Value;

/// 🔍️ How the zoom factor is chosen: explicitly, or derived from the viewport and the current page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ZoomMode {
    Factor(f64),
    Automatic(f64),
    FitPage,
    FitWidth,
    ActualSize,
}

/// 🔭️ Ephemeral local view state: zoom mode, current page, the page window the host last reported (first, end), camera revision, the search cursor, the armed placement, the open pointer gesture, the text run being edited and whether the shown objects cannot be arranged.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewState {
    pub mode: ZoomMode,
    pub page: usize,
    pub shown: Option<(usize, usize)>,
    pub revision: u32,
    pub query: String,
    pub match_case: bool,
    pub replacement: String,
    pub active: Option<usize>,
    pub placement: String,
    pub gesture: String,
    pub editing: String,
    pub fixed: bool,
    /// 🧅️ Newline separated ids of the layer groups this view flips from their default visibility.
    pub layers: String,
    /// 🧰️ The encoded [`ToolSettings`] of the pen, crop, stamp and shortcut tools.
    pub tools: String,
    /// 🆚️ The encoded [`CompareReport`] of the last comparison; empty when there is none.
    pub comparison: String,
    pub comment_offset: Option<u32>,
    /// 📍️ Where a followed destination frames the current page, until the next navigation or zoom step.
    pub anchor: Option<PageAnchor>,
}

/// 🔎️ How a page anchor applies zoom when the host frames it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum PageAnchorZoom {
    KeepZoom = 0,
    FitRegion = 1,
    PreserveViewFit = 2,
}

/// 📍️ A destination's region in canvas units below the page's top left, with its pin and zoom behavior.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageAnchor {
    pub bounds: [f64; 4],
    pub pin: [bool; 2],
    pub zoom: PageAnchorZoom,
}

impl PageAnchor {
    pub fn encode(self) -> String {
        let [left, top, right, bottom] = self.bounds;
        format!("{left} {top} {right} {bottom} {} {} {}", u8::from(self.pin[0]), u8::from(self.pin[1]), self.zoom as u8)
    }

    pub fn decode(text: &str) -> Option<Self> {
        let numbers: Vec<f64> = text.split(' ').map(str::parse).collect::<Result<_, _>>().ok()?;
        let [left, top, right, bottom, across, down, zoom] = numbers[..] else { return None };
        let zoom = match zoom {
            0.0 => PageAnchorZoom::KeepZoom,
            1.0 => PageAnchorZoom::FitRegion,
            2.0 => PageAnchorZoom::PreserveViewFit,
            _ => return None,
        };
        Some(Self { bounds: [left, top, right, bottom], pin: [across != 0.0, down != 0.0], zoom })
    }

    /// 🖼️ The framing that shows the region of the page whose top edge is at `page_top`; `zoom` is the view's own.
    pub fn framing(self, page_top: f64, revision: u32, zoom: f64) -> semio_plugin::Canvas2dFraming {
        let [left, top, right, bottom] = self.bounds;
        let pin = semio_plugin::Canvas2dFramePin { x: self.pin[0], y: self.pin[1], zoom: if self.zoom == PageAnchorZoom::FitRegion { 0.0 } else { zoom } };
        semio_plugin::Canvas2dFraming { revision, bounds: [left, page_top + top, right, page_top + bottom], padding: 0.0, pin: Some(pin) }
    }
}

impl Default for ViewState {
    fn default() -> Self {
        Self { mode: ZoomMode::ActualSize, page: 0, shown: None, revision: 0, query: String::new(), match_case: false, replacement: String::new(), active: None, placement: String::new(), gesture: String::new(), editing: String::new(), fixed: false, layers: String::new(), tools: String::new(), comparison: String::new(), comment_offset: None, anchor: None }
    }
}

/// 🎬️ Every user intent over the view; each is a pure reducer step, none touches the document.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewIntent {
    ZoomIn,
    ZoomOut,
    FitPage,
    FitWidth,
    ActualSize,
    GoToPage(usize),
    ShowPageRange { y: f64, height: f64, zoom: Option<ZoomMode>, revision: u32 },
    PreviousPage,
    NextPage,
    SetQuery(String),
    ToggleMatchCase,
    NextHit,
    PreviousHit,
    SetPlacement(String),
    CancelPlacement,
    CheckSignatures,
    DeleteSelection,
    Arrange(String),
    SetReplacement(String),
    EditText,
    CloseTextEdit,
    Find,
    Print,
    Nudge(i8, i8),
    ToggleLayer(String),
    TextSelection(String),
    Follow(String),
    ShowDestination { page: usize, anchor: Option<PageAnchor>, zoom: Option<f64> },
    SetToolOption(String, String),
    ArmTool(&'static str),
    ToggleShortcuts,
    ApplyCrop,
    ResetCrop,
    ApplyStamp(String),
    RemoveStamps,
    ToggleSpread,
    ToggleCover,
    TogglePresentation,
    ShowComparison(String),
    SetCommentOffset(u32),
    GoToChange(usize),
}

/// 🎬️ The next view state; `hits` are the hits of the state's own query, so stepping lands the camera on the hit's page.
pub fn reduce_view(snapshot: &PdfSnapshot, view: &ViewState, intent: &ViewIntent, viewport: (f64, f64), hits: &[SearchHit]) -> ViewState {
    let layout = PageLayout::of(view);
    let presenting = ToolSettings::decode(&view.tools).presenting;
    if presenting && matches!(intent, ViewIntent::ShowPageRange { .. }) {
        return view.clone();
    }
    if matches!(intent, ViewIntent::ShowPageRange { revision, .. } if *revision != view.revision) {
        return view.clone();
    }
    let mut next = view.clone();
    let last = snapshot.pages.len().saturating_sub(1);
    let refit = view.revision.wrapping_add(1);
    match intent {
        ViewIntent::SetPlacement(kind) => {
            next.placement = if ARMED_PLACEMENTS.contains(&kind.as_str()) { kind.clone() } else { String::new() };
            next.tools = without_pending_crop(&view.tools);
        }
        ViewIntent::ArmTool(kind) => {
            next.placement = if view.placement == *kind { String::new() } else { (*kind).to_string() };
            next.gesture = String::new();
            next.tools = without_pending_crop(&view.tools);
        }
        ViewIntent::CancelPlacement => {
            next.placement = String::new();
            next.gesture = String::new();
            let mut settings = ToolSettings::decode(&view.tools);
            (settings.crop, settings.presenting) = (None, false);
            next.tools = settings.encode();
            if presenting { next.revision = refit; }
        }
        ViewIntent::ToggleSpread | ViewIntent::ToggleCover | ViewIntent::TogglePresentation => {
            let mut settings = ToolSettings::decode(&view.tools);
            match intent {
                ViewIntent::ToggleSpread => settings.spread = !settings.spread,
                ViewIntent::ToggleCover => settings.cover = !settings.cover,
                _ => {
                    settings.presenting = !settings.presenting;
                    (next.placement, next.editing) = (String::new(), String::new());
                }
            }
            (next.gesture, settings.crop) = (undragged(&view.gesture), None);
            next.tools = settings.encode();
            next.anchor = None;
            next.revision = refit;
        }
        ViewIntent::SetToolOption(key, value) => {
            let mut settings = ToolSettings::decode(&view.tools);
            settings.set(key, value);
            next.tools = settings.encode();
        }
        ViewIntent::ToggleShortcuts => {
            let mut settings = ToolSettings::decode(&view.tools);
            settings.help = !settings.help;
            next.tools = settings.encode();
        }
        ViewIntent::ApplyCrop | ViewIntent::ResetCrop | ViewIntent::ApplyStamp(_) | ViewIntent::RemoveStamps => {}
        ViewIntent::CloseTextEdit => next.editing = String::new(),
        ViewIntent::SetReplacement(replacement) => next.replacement.clone_from(replacement),
        ViewIntent::TextSelection(_) | ViewIntent::Follow(_) | ViewIntent::DeleteSelection | ViewIntent::Arrange(_) | ViewIntent::EditText | ViewIntent::Find | ViewIntent::Print | ViewIntent::Nudge(..) | ViewIntent::CheckSignatures => {}
        ViewIntent::ToggleLayer(group) if snapshot.optional_content.as_ref().is_some_and(|content| content.groups.iter().any(|layer| layer.id == *group)) => {
            let mut toggled: Vec<&str> = view.layers.lines().filter(|held| held != group).collect();
            if toggled.len() == view.layers.lines().count() { toggled.push(group); }
            next.layers = toggled.join("\n");
            next.active = None;
        }
        ViewIntent::ToggleLayer(_) => {}
        ViewIntent::ShowDestination { page, anchor, zoom } => {
            next.page = (*page).min(last);
            next.anchor = *anchor;
            next.revision = refit;
            if let Some(zoom) = zoom { next.mode = ZoomMode::Factor(clamp_zoom(*zoom)); }
        }
        ViewIntent::ZoomIn => { next.mode = ZoomMode::Factor(zoom_in(resolve_zoom(snapshot, view, viewport))); next.anchor = None; }
        ViewIntent::ZoomOut => { next.mode = ZoomMode::Factor(zoom_out(resolve_zoom(snapshot, view, viewport))); next.anchor = None; }
        ViewIntent::FitPage => { next.mode = ZoomMode::FitPage; next.anchor = None; next.revision = refit; }
        ViewIntent::FitWidth => { next.mode = ZoomMode::FitWidth; next.anchor = None; next.revision = refit; }
        ViewIntent::ActualSize => { next.mode = ZoomMode::ActualSize; next.anchor = None; }
        ViewIntent::ShowPageRange { y, height, zoom, .. } => {
            let (page, shown) = page_window_at(&PageSheet::of(snapshot, view), *y, height.max(0.0));
            if !row_of(view.page, snapshot.pages.len(), layout).contains(&page) { next.page = page; }
            next.shown = Some((shown.start, shown.end));
            next.mode = match zoom {
                Some(ZoomMode::Factor(zoom)) => ZoomMode::Factor(clamp_zoom(*zoom)),
                Some(ZoomMode::Automatic(zoom)) if matches!(view.mode, ZoomMode::ActualSize | ZoomMode::Automatic(_)) => ZoomMode::Automatic(clamp_zoom(*zoom)),
                _ => view.mode,
            };
        }
        ViewIntent::GoToPage(page) => { next.page = (*page).min(last); next.anchor = None; next.revision = refit; }
        ViewIntent::SetCommentOffset(offset) => next.comment_offset = Some(*offset),
        ViewIntent::ShowComparison(text) => next.comparison = CompareReport::decode(text).map(|report| report.encode()).unwrap_or_default(),
        ViewIntent::GoToChange(index) => {
            if let Some(mut report) = CompareReport::decode(&view.comparison) {
                if *index < report.changes.len() {
                    let page = report.shown_page(*index);
                    report.active = Some(*index);
                    next.comparison = report.encode();
                    if let Some(page) = page.filter(|_| !snapshot.pages.is_empty()) {
                        next.page = page.min(last);
                        next.anchor = None;
                        next.revision = refit;
                    }
                }
            }
        }
        ViewIntent::PreviousPage => {
            let row = row_of(view.page, snapshot.pages.len(), layout);
            next.page = row.start.checked_sub(1).map_or(0, |before| row_of(before, snapshot.pages.len(), layout).start);
            next.anchor = None;
            next.revision = refit;
        }
        ViewIntent::NextPage => {
            let row = row_of(view.page, snapshot.pages.len(), layout);
            next.page = if row.end <= last { row.end } else { view.page.min(last) };
            next.anchor = None;
            next.revision = refit;
        }
        ViewIntent::SetQuery(query) if *query == view.query => {}
        ViewIntent::SetQuery(query) => { next.query = query.clone(); next.active = None; }
        ViewIntent::ToggleMatchCase => { next.match_case = !view.match_case; next.active = None; }
        ViewIntent::NextHit | ViewIntent::PreviousHit => {
            next.active = step_hit(hits.len(), view.active.filter(|at| *at < hits.len()), *intent == ViewIntent::NextHit);
            if let Some(hit) = next.active.and_then(|at| hits.get(at)) {
                next.page = hit.page.min(last);
                next.anchor = None;
                next.revision = refit;
            }
        }
    }
    if next.page != view.page { next.comment_offset = None; }
    if next.revision != view.revision { next.shown = None; }
    if (view.placement == TEXT_TOOL) != (next.placement == TEXT_TOOL) { next.gesture = String::new(); }
    next
}

/// 🧭️ Whether the step from `current` to `next` moves along the document only (page, zoom, painted window, destination): the bodies that list the whole document then paint the same picture.
pub fn only_navigates(current: &ViewState, next: &ViewState) -> bool {
    ViewState { mode: current.mode, page: current.page, shown: current.shown, revision: current.revision, anchor: current.anchor, comment_offset: current.comment_offset, ..next.clone() } == *current
}

/// ✋️ What a change of the page layout leaves of the open gesture: a character selection is a range of the text and stays, without
/// its drag; every other gesture is cancelled.
fn undragged(gesture: &str) -> String {
    let Some(mut held) = serde_json::from_str::<Value>(gesture).ok().filter(|held| held.get("selection").is_some()) else { return String::new() };
    held["dragging"] = json!(false);
    held.to_string()
}

/// ✂️ The tool settings without a crop rectangle that waits to be applied.
pub fn without_pending_crop(tools: &str) -> String {
    let mut settings = ToolSettings::decode(tools);
    settings.crop = None;
    settings.encode()
}

pub fn clamp_zoom(zoom: f64) -> f64 {
    if zoom.is_finite() { zoom.clamp(ZOOM_MIN, ZOOM_MAX) } else { 1.0 }
}

pub fn zoom_in(zoom: f64) -> f64 {
    ZOOM_STEPS.iter().copied().find(|step| *step > zoom + 1e-9).unwrap_or(ZOOM_MAX)
}

pub fn zoom_out(zoom: f64) -> f64 {
    ZOOM_STEPS.iter().rev().copied().find(|step| *step < zoom - 1e-9).unwrap_or(ZOOM_MIN)
}

/// 📐 The page's displayed size in canvas units, rotation and crop included; no arrangement changes it.
pub fn page_size(snapshot: &PdfSnapshot, page: usize) -> Option<(f64, f64)> {
    snapshot.pages.get(page).map(|page| { let [_, _, width, height] = unplaced_viewport(page).clip_rect(); (width, height) })
}

/// 📜 Canvas ordinate of the page's top edge on `sheet`.
pub fn page_top(sheet: &PageSheet, page: usize) -> f64 {
    sheet.viewport(page).map_or(0.0, |viewport| viewport.clip_rect()[1])
}

/// 🔭️ The zoom factor the state resolves to inside `viewport` (width, height).
pub fn resolve_zoom(snapshot: &PdfSnapshot, view: &ViewState, viewport: (f64, f64)) -> f64 {
    let [_, _, width, height] = PageSheet::of(snapshot, view).row_bounds(view.page).unwrap_or([0.0, 0.0, 1.0, 1.0]);
    let mode = if ToolSettings::decode(&view.tools).presenting { ZoomMode::FitPage } else { view.mode };
    let fit = |available: f64, extent: f64| clamp_zoom((available - 2.0 * FIT_MARGIN).max(1.0) / extent.max(1.0));
    match mode {
        ZoomMode::Factor(zoom) | ZoomMode::Automatic(zoom) => clamp_zoom(zoom),
        ZoomMode::ActualSize => 1.0,
        ZoomMode::FitWidth => fit(viewport.0, width),
        ZoomMode::FitPage => fit(viewport.0, width).min(fit(viewport.1, height)),
    }
}

/// 🖼️ A rectangle as a closed path in scene segments.
pub fn rect_segments(x: f64, y: f64, width: f64, height: f64) -> Value {
    json!([{ "kind": "move", "to": [x, y] }, { "kind": "line", "to": [x + width, y] }, { "kind": "line", "to": [x + width, y + height] }, { "kind": "line", "to": [x, y + height] }, { "kind": "close" }])
}

/// 🖼️ The page scene with the page window layer first, the view's camera, host framing for the fit modes, and `overlay` layers on top.
/// The camera is the view's centre; fit modes hand the host the page bounds so it fits its own measured viewport.
pub fn scene_for_view(snapshot: &PdfSnapshot, mut layers: Vec<Value>, view: &ViewState, viewport: (f64, f64), overlay: Vec<OverlayLayer>) -> Canvas2dScene {
    let sheet = PageSheet::of(snapshot, view);
    let presenting = ToolSettings::decode(&view.tools).presenting;
    let mut pages = page_window_layer(snapshot, view);
    if view.placement == TEXT_TOOL {
        pages["touchDragPans"] = json!(true);
    }
    layers.insert(0, pages);
    layers.extend(overlay);
    let [left, top, width, height] = sheet.row_bounds(view.page).unwrap_or([0.0; 4]);
    let zoom = resolve_zoom(snapshot, view, viewport);
    let page_left = sheet.viewport(view.page).map_or(0.0, |viewport| viewport.left);
    let page_top = page_top(&sheet, view.page);
    let anchored = view.anchor
        .filter(|anchor| !presenting && (anchor.zoom != PageAnchorZoom::PreserveViewFit || view.mode != ZoomMode::FitPage))
        .map(|anchor| {
            let [from, above, to, below] = anchor.bounds;
            if anchor.zoom == PageAnchorZoom::PreserveViewFit && view.mode == ZoomMode::FitWidth {
                let center = page_top + (above + below) / 2.0;
                return semio_plugin::Canvas2dFraming { revision: view.revision, bounds: [left, center, left + width, center], padding: FIT_MARGIN, pin: None };
            }
            PageAnchor { bounds: [page_left + from, above, page_left + to, below], ..anchor }.framing(page_top, view.revision, zoom)
        });
    let camera = anchored.as_ref().and_then(|framing| framing.fit(viewport.0, viewport.1)).map_or((left + width / 2.0, top + height / 2.0, zoom), |camera| (camera.x, camera.y, camera.zoom));
    let mut scene = Canvas2dScene::base(camera.0, camera.1, camera.2, serde_json::to_string(&layers).unwrap_or_else(|_| "[]".into()));
    let framed = |height: f64, padding: f64| Some(semio_plugin::Canvas2dFraming { revision: view.revision, bounds: [left, top, left + width, top + height], padding, pin: None });
    scene.framing = anchored.or_else(|| match view.mode {
        _ if presenting => framed(height, 0.0),
        ZoomMode::FitPage => framed(height, FIT_MARGIN),
        ZoomMode::FitWidth => framed(0.0, FIT_MARGIN),
        _ => None,
    });
    scene
}
#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::PdfPage;

    #[test]
    fn comment_offset_follows_the_local_panel_until_the_page_changes() {
        let snapshot = PdfSnapshot { pages: vec![PdfPage::new(240.0, 240.0), PdfPage::new(240.0, 240.0)], ..Default::default() };
        let intent = view_intent("set-comment-offset", 0, &json!({ "text": "40" })).unwrap();
        let start = ViewState::default();
        let comments = reduce_view(&snapshot, &start, &intent, (800.0, 600.0), &[]);
        assert_eq!(comments.comment_offset, Some(40));
        assert_eq!((comments.page, comments.revision), (start.page, start.revision));
        let next = reduce_view(&snapshot, &comments, &ViewIntent::GoToPage(1), (800.0, 600.0), &[]);
        assert_eq!(next.comment_offset, None);
        assert!(only_navigates(&comments, &next));
        assert!(view_intent("set-comment-offset", 0, &json!({ "text": "4294967296" })).is_none());
    }
}
//#endregion 🔭️View
