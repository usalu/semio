//! 🖼️ DWG editor — the CAD canvas window: the cached picture of the shared [canvas](crate::viewer::dwg_ac1024::canvas)
//! and the overlay lane (selection, hover, grips, rubber band, snap marker, readouts) a gesture republishes on its own.

use crate::editor::dwg_ac1024::commands::{self, DOMAIN, GRANULARITY, WINDOW_KIND_ID as KIND};
use crate::editor::dwg_ac1024::interaction::{self, format_number};
use crate::editor::dwg_ac1024::labels::{self, label, pick};
use crate::editor::dwg_ac1024::{panels, preview};
use crate::editor::dwg_ac1024::session::DwgSession;
use semio_plugin::plugin_app_close_prelude as ui;
use crate::viewer::dwg_ac1024::canvas::picture::{self, DwgPicture};
use crate::viewer::dwg_ac1024::canvas::{self, to_canvas, DwgCanvasStyle};
use semio_s_artifact_stdio_dwg_scene::{DwgScene, DwgSegment};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, Canvas2dFraming, Canvas2dScene, SurfaceKind, WindowKindDefinition, WindowOptions};
use semio_ui_locale::Locale;
use std::fmt::Write;

pub const WINDOW_KIND_ID: &str = KIND;
pub const BODY_KEY: &str = KIND;
const OVERLAY_ITEM_LIMIT: usize = 192;
const FIT_PADDING: f64 = 32.0;
/// 🔍️ Screen pixels a freshly framed drawing is assumed to span before the host reports its camera.
const FRAMED_PIXELS: f64 = 2048.0;

/// 🧱️ Stitched into the editor manifest by the surface root's `create_*_editor`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: Some("select".into()),
        id: WINDOW_KIND_ID.into(),
        label: label("Drawing", "Zeichnung"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "square-dashed".into(),
        options: WindowOptions::default(),
        actions: commands::canvas_actions(),
        utilities: interaction::TOOLS.iter().map(|id| (*id).into()).collect(),
        interactions: vec![semio_plugin::InteractionRef::new(DOMAIN), semio_plugin::InteractionRef::new(commands::SPACE_DOMAIN)],
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🖌️ Appends overlay records in canvas coordinates.
pub struct Overlay<'a> {
    pub out: String,
    origin: [f64; 2],
    zoom: f64,
    count: usize,
    scene: &'a DwgScene,
}

impl<'a> Overlay<'a> {
    pub fn new(scene: &'a DwgScene, zoom: f64) -> Self {
        Self { out: String::new(), origin: scene.origin(), zoom, count: 0, scene }
    }

    fn px(&self, pixels: f64) -> f64 {
        pixels / self.zoom
    }

    fn record(&mut self, body: &str) {
        let _ = write!(self.out, ",{{\"id\":\"overlay-{}\",\"overlay\":true,{body}}}", self.count);
        self.count += 1;
    }

    /// ✒️ A screen-width stroke in a theme ink over world segments.
    pub fn stroke(&mut self, segments: &[DwgSegment], ink: &str, width: f64, dashed: bool, transform: Option<[f64; 6]>) {
        let dash = if dashed { ",\"dash\":[6,4]" } else { "" };
        let transform = transform.map_or_else(String::new, |m| format!(",\"transform\":[{},{},{},{},{},{}]", m[0], m[1], m[2], m[3], m[4], m[5]));
        let body = format!("\"segments\":{},\"stroke\":{{\"ink\":{{\"role\":\"{ink}\"}},\"color\":[0.2,0.6,1,1],\"width\":{width},\"screenSpace\":true{dash}}}{transform}", canvas::path(self.origin, segments));
        self.record(&body);
    }

    pub fn line(&mut self, points: &[[f64; 2]], closed: bool, ink: &str, dashed: bool) {
        let Some((&first, rest)) = points.split_first() else { return };
        let mut segments = vec![DwgSegment::Move(first)];
        segments.extend(rest.iter().map(|&point| DwgSegment::Line(point)));
        if closed { segments.push(DwgSegment::Close); }
        self.stroke(&segments, ink, 1.0, dashed, None);
    }

    /// 🔲️ A square of `pixels` around `at`.
    pub fn marker(&mut self, at: [f64; 2], pixels: f64, ink: &str) {
        let half = self.px(pixels / 2.0);
        self.line(&[[at[0] - half, at[1] - half], [at[0] + half, at[1] - half], [at[0] + half, at[1] + half], [at[0] - half, at[1] + half]], true, ink, false);
    }

    /// ⭕️ A polygonal circle preview.
    pub fn arc(&mut self, center: [f64; 2], radius: f64, start: f64, sweep: f64) {
        let steps = 64;
        let points: Vec<[f64; 2]> = (0..=steps).map(|step| { let angle = start + sweep * f64::from(step) / f64::from(steps); [center[0] + radius * angle.cos(), center[1] + radius * angle.sin()] }).collect();
        self.line(&points, false, "accent", false);
    }

    /// 🔤️ A readout of 12 screen pixels beside `at`.
    pub fn text(&mut self, at: [f64; 2], content: &str, offset: [f64; 2]) {
        let at = to_canvas(self.origin, at);
        let size = self.px(12.0);
        let body = format!("\"x\":{},\"y\":{},\"text\":{{\"content\":{},\"fontFamily\":\"{}\",\"size\":{size}}},\"fill\":{{\"ink\":{{\"role\":\"foreground\"}}}}", at[0] + self.px(offset[0]), at[1] + self.px(offset[1]), canvas::quoted(content), canvas::FONT);
        self.record(&body);
    }

    /// 🔦️ The outlines of `handles`, mapped by `transform` in canvas coordinates.
    pub fn outline(&mut self, handles: &[u64], ink: &str, width: f64, transform: Option<[f64; 6]>) {
        let scene = self.scene;
        for item in handles.iter().flat_map(|&handle| scene.items_of(handle)).take(OVERLAY_ITEM_LIMIT) {
            if !item.segments.is_empty() { self.stroke(&item.segments, ink, width, false, transform); }
            for text in &item.texts {
                let c = text.corners;
                self.stroke(&[DwgSegment::Move(c[0]), DwgSegment::Line(c[1]), DwgSegment::Line(c[2]), DwgSegment::Line(c[3]), DwgSegment::Close], ink, 1.0, true, transform);
            }
        }
    }
}

/// 🔁️ The canvas affine matrix that shows a modify tool's pending result.
pub fn ghost_transform(origin: [f64; 2], tool: &str, points: &[[f64; 2]], cursor: [f64; 2]) -> Option<[f64; 6]> {
    let base = to_canvas(origin, *points.first()?);
    let at = to_canvas(origin, cursor);
    let about = |a: f64, b: f64, c: f64, d: f64| [a, b, c, d, base[0] - a * base[0] - c * base[1], base[1] - b * base[0] - d * base[1]];
    match (tool, points.len()) {
        ("move" | "copy", 1) => Some([1.0, 0.0, 0.0, 1.0, at[0] - base[0], at[1] - base[1]]),
        ("rotate", 1) => { let (sin, cos) = (at[1] - base[1]).atan2(at[0] - base[0]).sin_cos(); Some(about(cos, sin, -sin, cos)) }
        ("scale", 2) => {
            let reference = to_canvas(origin, points[1]);
            let factor = (at[0] - base[0]).hypot(at[1] - base[1]) / (reference[0] - base[0]).hypot(reference[1] - base[1]).max(1e-12);
            Some(about(factor, 0.0, 0.0, factor))
        }
        ("mirror", 1) => { let (sin, cos) = (2.0 * (at[1] - base[1]).atan2(at[0] - base[0])).sin_cos(); Some(about(cos, sin, sin, -cos)) }
        _ => None,
    }
}

/// 🫧️ The overlay records of one session.
pub fn overlay(scene: &DwgScene, session: &DwgSession, selection: &[u64], locale: Locale) -> String {
    let mut overlay = Overlay::new(scene, session.zoom());
    paint(&mut overlay, scene, session, selection, locale);
    overlay.out
}

fn paint(overlay: &mut Overlay<'_>, scene: &DwgScene, session: &DwgSession, selection: &[u64], locale: Locale) {
    let tool = session.tool();
    overlay.outline(selection, "accent", 2.0, None);
    if session.hover != 0 && !selection.contains(&session.hover) { overlay.outline(&[session.hover], "info", 2.0, None); }
    if tool == "select" && selection.len() <= interaction::GRIP_LIMIT {
        for &handle in selection {
            for grip in scene.grips(handle) { overlay.marker(grip.point, 7.0, "accent"); }
        }
    }
    let Some(cursor) = session.cursor else { return };
    let points = &session.points;
    if tool == "select" || interaction::selecting(session, selection) {
        if session.grip_object != 0 {
            overlay.line(&[points.first().copied().unwrap_or(cursor), cursor], false, "warning", true);
        } else if let Some(press) = session.press.filter(|press| (press[0] - cursor[0]).hypot(press[1] - cursor[1]) > interaction::tolerance(session, interaction::DRAG_PIXELS)) {
            let crossing = cursor[0] < press[0];
            overlay.line(&[press, [cursor[0], press[1]], cursor, [press[0], cursor[1]]], true, if crossing { "success" } else { "accent" }, crossing);
        }
    } else if let Some(&first) = points.first() {
        let last = points[points.len() - 1];
        match tool {
            _ if preview::tool(overlay, session, cursor) => {}
            "rectangle" | "zoom-window" | "mtext" => overlay.line(&[first, [cursor[0], first[1]], cursor, [first[0], cursor[1]]], true, "accent", false),
            "circle" => {
                overlay.arc(first, (cursor[0] - first[0]).hypot(cursor[1] - first[1]), 0.0, std::f64::consts::TAU);
                overlay.line(&[first, cursor], false, "muted", true);
            }
            "polygon" => {
                let (radius, start, sides) = ((cursor[0] - first[0]).hypot(cursor[1] - first[1]), (cursor[1] - first[1]).atan2(cursor[0] - first[0]), session.options.sides.max(3));
                let corners: Vec<[f64; 2]> = (0..sides).map(|side| { let angle = start + std::f64::consts::TAU * f64::from(side) / f64::from(sides); [first[0] + radius * angle.cos(), first[1] + radius * angle.sin()] }).collect();
                overlay.line(&corners, true, "accent", false);
            }
            "measure-area" | "hatch" => {
                let mut path = points.clone();
                path.push(cursor);
                overlay.line(&path, true, "warning", false);
            }
            "polyline" | "spline" | "leader" | "measure-distance" | "arc" | "ellipse" | "dimension-linear" | "dimension-aligned" | "dimension-angular" => {
                let mut path = points.clone();
                path.push(cursor);
                overlay.line(&path, false, "accent", false);
            }
            _ => overlay.line(&[last, cursor], false, "accent", tool != "line"),
        }
        if let Some(transform) = ghost_transform(scene.origin(), tool, points, cursor) {
            overlay.outline(selection, "warning", 1.0, Some(transform));
        }
        let (dx, dy) = (cursor[0] - last[0], cursor[1] - last[1]);
        overlay.text(cursor, &format!("{} ∠ {}°", format_number(dx.hypot(dy)), format_number(dy.atan2(dx).to_degrees().rem_euclid(360.0))), [14.0, 20.0]);
    }
    if !session.snap.is_empty() {
        overlay.marker(cursor, 11.0, "warning");
        overlay.text(cursor, labels::snap(locale, &session.snap), [14.0, -20.0]);
    }
    overlay.text(cursor, &format!("{}, {}", format_number(cursor[0]), format_number(cursor[1])), [14.0, -6.0]);
    let readout = labels::readout(locale, &session.measure, &session.measured);
    if !readout.is_empty() { overlay.text(cursor, &readout, [14.0, 34.0]); }
    let notice = labels::notice(locale, &session.notice, session.notice_count);
    if !notice.is_empty() { overlay.text(cursor, &notice, [14.0, 48.0]); }
}

/// 🪧️ The head record: armed tool, grid and the typed entry line. The selection travels in its own record.
pub fn meta(scene: &DwgScene, session: &DwgSession, locale: Locale) -> String {
    let mut out = format!("{{\"role\":\"meta\",\"utility\":\"{}\",\"gesture\":{}", session.tool(), !session.points.is_empty() || session.press.is_some() || session.input_open || session.selecting);
    out.push_str(&preview::flags(session));
    if session.grid { let _ = write!(out, ",\"grid\":{{\"spacing\":{}}}", interaction::grid_spacing(session.zoom())); }
    let _ = write!(out, ",\"pick\":{{\"domainId\":\"{DOMAIN}\",\"granularity\":\"{GRANULARITY}\"}},\"contextPick\":true");
    if session.input_open {
        let at = to_canvas(scene.origin(), session.cursor.unwrap_or_else(|| canvas::to_world(scene.origin(), [session.camera[0], session.camera[1]])));
        let name = match session.prompt.as_str() {
            "height" => pick(locale, "Text height", "Texthöhe"),
            "text" | "mtext" | "edit" => pick(locale, "Text", "Text"),
            "override" => pick(locale, "Dimension text", "Bemaßungstext"),
            _ => pick(locale, "Coordinate or value", "Koordinate oder Wert"),
        };
        let multiline = matches!(session.prompt.as_str(), "mtext" | "edit");
        let _ = write!(out, ",\"textEntry\":{{\"x\":{},\"y\":{},\"text\":{},\"multiline\":{multiline},\"name\":{}}}", at[0], at[1], canvas::quoted(&session.seed), canvas::quoted(name));
    }
    out.push('}');
    out
}

/// 🔭️ The zoom the level of detail follows: the reported one, or the framing zoom before the first report.
fn detail_zoom(scene: &std::rc::Rc<DwgScene>, session: &DwgSession) -> f64 {
    if session.camera != DwgSession::default().camera { return session.zoom(); }
    canvas::bounds(scene).map_or(1.0, |bounds| FRAMED_PIXELS / (bounds[2] - bounds[0]).max(bounds[3] - bounds[1]).max(1e-9))
}

/// 🎞️ Brings the picture of `window` up to date and hands it to `publish` with the spine: overlay, camera and framing.
pub fn present<T>(window: &str, snapshot: &DwgSnapshot, session: &DwgSession, selection: &[u64], locale: Locale, publish: impl FnOnce(&std::rc::Rc<DwgScene>, Canvas2dScene, &DwgPicture) -> T) -> semio_plugin::UiAssemblyResult<T> {
    let scene = canvas::scene(snapshot, session.space);
    let dark = match session.background.as_str() { "dark" => Some(true), "light" => Some(false), _ => None };
    let style = DwgCanvasStyle { dark, lineweights: session.lineweights, zoom: canvas::zoom_bucket(detail_zoom(&scene, session)), detail: false };
    let mut payload = Canvas2dScene::base(session.camera[0], session.camera[1], session.zoom(), String::new());
    let mut marks = Overlay::new(&scene, session.zoom());
    paint(&mut marks, &scene, session, selection, locale);
    preview::edits(&mut marks, snapshot, &scene, session, selection);
    payload.overlay_layers_json = Some(format!("[{}]", marks.out.trim_start_matches(',')));
    let bounds = if session.frame_revision == 0 { canvas::bounds(&scene).map(|bounds| canvas::canvas_bounds(scene.origin(), bounds)) } else { Some(session.frame) };
    payload.framing = bounds.map(|bounds| Canvas2dFraming { revision: canvas::framing_seed(snapshot, session.space, &scene) ^ session.frame_revision ^ session.epoch.wrapping_mul(0x9E37_79B1), bounds, padding: FIT_PADDING });
    picture::with_picture(window, session.space, |picture| {
        picture.update(&scene, style, &[], meta(&scene, session, locale), selection)?;
        Ok(publish(&scene, payload, picture))
    })
}

/// 🧾️ The whole canvas payload with its records inline.
#[cfg(test)]
pub(crate) fn scene_payload(snapshot: &DwgSnapshot, session: &DwgSession, selection: &[u64], locale: Locale) -> Canvas2dScene {
    present("", snapshot, session, selection, locale, |_, mut payload, picture| {
        payload.layers_json = picture.manifest().inline();
        payload
    })
    .expect("picture admitted")
}

/// 👥️ The outlines of what other users select, each in their colour.
pub fn peer_overlay(scene: &DwgScene, peers: &[(u8, Vec<u64>)]) -> String {
    let mut out = String::new();
    for (index, (color, handles)) in peers.iter().enumerate() {
        let color = canvas::peer_color(*color);
        for (at, item) in handles.iter().flat_map(|&handle| scene.items_of(handle)).filter(|item| !item.segments.is_empty()).take(OVERLAY_ITEM_LIMIT).enumerate() {
            let _ = write!(out, ",{{\"id\":\"peer-{index}-{at}\",\"overlay\":true,\"segments\":{},\"stroke\":{{\"color\":[{},{},{},{}],\"width\":{},\"screenSpace\":true}}}}", canvas::path(scene.origin(), &item.segments), color[0], color[1], color[2], color[3], 3);
        }
    }
    out
}

/// 🖼️ The sheet tabs above the canvas.
pub fn render(controller: &'static str, snapshot: &DwgSnapshot, session: &DwgSession, selection: &[u64], peers: &[(u8, Vec<u64>)], view: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let locale = view.locale;
    let window = view.window_id.clone().unwrap_or_default();
    let surface = present(&window, snapshot, session, selection, locale, |scene, mut payload, picture| {
        let others = peer_overlay(scene, peers);
        if !others.is_empty() {
            let own = payload.overlay_layers_json.take().unwrap_or_else(|| "[]".into());
            let joined = format!("{}{others}", own.trim_end_matches(']'));
            payload.overlay_layers_json = Some(format!("[{}]", joined.trim_start_matches('[').trim_start_matches(',')));
        }
        let description = format!("{} {}, {} {}", scene.items().len(), pick(locale, "drawn objects", "gezeichnete Objekte"), selection.len(), pick(locale, "selected", "ausgewählt"));
        picture::surface(BODY_KEY, payload, picture, view, pick(locale, "DWG drawing canvas", "DWG-Zeichenfläche"), Some(description.as_str()))
    })??;
    let failed = || semio_plugin::PluginAssemblyError::new("dwg.canvas.column", "dwg canvas admission failed");
    ui::column().try_id("dwg-canvas-column").map_err(|_| failed())?.try_child(panels::sheet_tabs(controller, snapshot, session.space, locale)?).map_err(|_| failed())?.try_child(surface).map_err(|_| failed())?.try_build().map_err(|_| failed())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
