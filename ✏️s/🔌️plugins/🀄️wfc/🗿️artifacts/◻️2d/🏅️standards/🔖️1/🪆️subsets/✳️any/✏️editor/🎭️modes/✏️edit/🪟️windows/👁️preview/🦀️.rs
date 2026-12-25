//! 👁️ WFC 2D `wfc-2d-preview` window — the solved board, on `SurfaceKind::Canvas2d`.
//!
//! Every slot is painted as its own rectangle at the slot's authored `x`/`y`/`width`/`height`, filled
//! with the media of whatever tile the LAST SOLVE put there. The assignment is an INFERENCE and is
//! read from the app transient, never from the document — this window can therefore never make the
//! solve look persisted, and an unsolved board still renders (every slot as an outline).
//!
//! The layer records follow `Canvas2dHost`'s own prop contract, not the mutation field names: the
//! host branches on `kind`, needs explicit `x`/`y`/`width`/`height` on any bounds layer, only draws
//! `segments` when a `transform` maps them out of tile space, and resolves a `kind: "image"` layer
//! through its own cache keyed by `dataUrl`. Getting that shape wrong renders a silent label-only
//! layer rather than an error — which is exactly what a `Bitmap` tile used to do here.

use crate::editor::wfc2d::collapse_view::{collapse_view, marks, Wfc2dCollapseView, Wfc2dSlotState};
use crate::editor::wfc2d::modes::edit::tools::fill::{self, Wfc2dFillTickPayload};
use crate::editor::wfc2d::transient::Wfc2dTransient;
use crate::schema::snapshot::{Wfc2dBitmapMedia, Wfc2dColor, Wfc2dImageMedia, Wfc2dPathSegment, Wfc2dSegmentCubic, Wfc2dSegmentQuad, Wfc2dSegmentTo, Wfc2dTile, Wfc2dTileMedia, Wfc2dVectorMedia};
use crate::Wfc2dSnapshot;
use semio_plugin::scene_surface;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const WFC_2D_PREVIEW_WINDOW: &str = "wfc-2d-preview";
pub const WFC_2D_PREVIEW_BODY: &str = "wfc.wfc2d.preview";
const WFC_2D_PREVIEW_SURFACE: &str = "wfc.wfc2d.preview";
/// 🧲️ The meta layer that asks the canvas host to draw a left drag as a rectangle itself and report it on release; panning and zooming stay the host's.
const WFC_2D_PREVIEW_MARQUEE: &str = r#"{"id":"marquee","role":"meta","utility":"select","localDrag":"rectangle"}"#;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the editor manifest by `crate::editor::wfc2d::create_wfc2d_editor`. Nothing here is authored: its gestures select, by a click or a rectangle.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WFC_2D_PREVIEW_WINDOW.into(),
        label: LocalizedLabel::native("Preview", "Vorschau"),
        body_key: WFC_2D_PREVIEW_BODY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "preview".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}
//#endregion 🔖️Definition


//#region 🔭️Fit
/// 🔭️ How wide the whole board is drawn in canvas world units. Slot coordinates are authored in
/// DOMAIN units (a corridor two units wide), which at camera zoom 1 would be two PIXELS — the board
/// rendered as an unreadable speck at the pane centre. The projection below scales the document's own
/// bounds onto this box around the world origin, so every example fills the pane at the default
/// camera whatever units it was authored in.
const WFC_2D_PREVIEW_EXTENT: f64 = 640.0;

/// 🔭️ The similarity transform `WFC_2D_PREVIEW_EXTENT` implies for one document — uniform, so tile
/// media never stretches, and centred, so the board sits under the default camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wfc2dPreviewFit {
    pub scale: f64,
    pub offset_x: f64,
    pub offset_y: f64,
}

impl Wfc2dPreviewFit {
    pub fn x(&self, value: f64) -> f64 {
        value * self.scale + self.offset_x
    }
    pub fn y(&self, value: f64) -> f64 {
        value * self.scale + self.offset_y
    }
}

/// 🔭️ The fit a document's slot rectangles imply; an empty board keeps the identity transform.
pub fn preview_fit(document: &Wfc2dSnapshot) -> Wfc2dPreviewFit {
    let identity = Wfc2dPreviewFit { scale: 1.0, offset_x: 0.0, offset_y: 0.0 };
    let Some(first) = document.slots.first() else { return identity };
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (first.x, first.y, first.x + first.width, first.y + first.height);
    for slot in &document.slots {
        min_x = min_x.min(slot.x);
        min_y = min_y.min(slot.y);
        max_x = max_x.max(slot.x + slot.width);
        max_y = max_y.max(slot.y + slot.height);
    }
    let extent = (max_x - min_x).max(max_y - min_y);
    if !extent.is_finite() || extent <= f64::EPSILON {
        return identity;
    }
    let scale = WFC_2D_PREVIEW_EXTENT / extent;
    Wfc2dPreviewFit { scale, offset_x: -(min_x + max_x) / 2.0 * scale, offset_y: -(min_y + max_y) / 2.0 * scale }
}

/// 🔭️ One slot as the canvas draws it — the same rectangle through `preview_fit`.
fn fitted_slot(slot: &crate::schema::snapshot::Wfc2dSlot, fit: Wfc2dPreviewFit) -> crate::schema::snapshot::Wfc2dSlot {
    crate::schema::snapshot::Wfc2dSlot { id: slot.id.clone(), x: fit.x(slot.x), y: fit.y(slot.y), width: slot.width * fit.scale, height: slot.height * fit.scale, pinned_tile_id: slot.pinned_tile_id.clone(), allowed_tile_ids: slot.allowed_tile_ids.clone() }
}
//#endregion 🔭️Fit

//#region 🔖️Paint
fn rgba(color: &Wfc2dColor) -> String {
    format!("[{:.4},{:.4},{:.4},{:.4}]", f64::from(color.r) / 255.0, f64::from(color.g) / 255.0, f64::from(color.b) / 255.0, f64::from(color.a) / 255.0)
}

fn point(value: [f64; 2]) -> String {
    format!("[{:.6},{:.6}]", value[0], value[1])
}

fn segment_json(segment: &Wfc2dPathSegment) -> String {
    match segment {
        Wfc2dPathSegment::Close => "{\"kind\":\"close\"}".to_string(),
        Wfc2dPathSegment::Move(Wfc2dSegmentTo { to }) => format!("{{\"kind\":\"move\",\"to\":{}}}", point(*to)),
        Wfc2dPathSegment::Line(Wfc2dSegmentTo { to }) => format!("{{\"kind\":\"line\",\"to\":{}}}", point(*to)),
        Wfc2dPathSegment::Quad(Wfc2dSegmentQuad { ctrl, to }) => format!("{{\"kind\":\"quad\",\"ctrl\":{},\"to\":{}}}", point(*ctrl), point(*to)),
        Wfc2dPathSegment::Cubic(Wfc2dSegmentCubic { ctrl1, ctrl2, to }) => format!("{{\"kind\":\"cubic\",\"ctrl1\":{},\"ctrl2\":{},\"to\":{}}}", point(*ctrl1), point(*ctrl2), point(*to)),
    }
}

/// 🎨 One bounds layer per slot plus the media of the tile it holds.
fn slot_layers(slot: &crate::schema::snapshot::Wfc2dSlot, tile: Option<&Wfc2dTile>, layers: &mut Vec<String>, bitmaps: &mut std::collections::HashMap<String, Option<String>>) {
    let name = tile.map_or_else(|| slot.id.clone(), |tile| format!("{}·{}", slot.id, tile.id));
    layers.push(format!(
        "{{\"id\":\"slot-{}\",\"kind\":\"rect\",\"name\":{},\"x\":{:.6},\"y\":{:.6},\"width\":{:.6},\"height\":{:.6}}}",
        slot.id,
        semio_framework_pack_json::to_json_string(&name),
        slot.x,
        slot.y,
        slot.width,
        slot.height
    ));
    if let Some(tile) = tile {
        media_layers(&format!("tile-{}-{}", slot.id, tile.id), slot, tile, layers, bitmaps);
    }
}

/// 🧩️ The layers of one tile's media inside `slot`'s rectangle, ids starting with `prefix`; a vector subpath's `transform` maps tile space `0..1` onto it.
fn media_layers(prefix: &str, slot: &crate::schema::snapshot::Wfc2dSlot, tile: &Wfc2dTile, layers: &mut Vec<String>, bitmaps: &mut std::collections::HashMap<String, Option<String>>) {
    match &tile.media {
        Wfc2dTileMedia::Vector(Wfc2dVectorMedia { paths }) => {
            for (index, path) in paths.iter().enumerate() {
                let segments: Vec<String> = path.segments.iter().map(segment_json).collect();
                let fill = path.fill.as_ref().map_or_else(|| "null".to_string(), |color| format!("{{\"color\":{}}}", rgba(color)));
                let stroke = path.stroke.as_ref().map_or_else(|| "null".to_string(), |color| format!("{{\"color\":{},\"width\":{:.6}}}", rgba(color), path.stroke_width));
                layers.push(format!(
                    "{{\"id\":\"{prefix}-{index}\",\"kind\":\"path\",\"transform\":[{:.6},0.0,0.0,{:.6},{:.6},{:.6}],\"segments\":[{}],\"fill\":{fill},\"stroke\":{stroke}}}",
                    slot.width,
                    slot.height,
                    slot.x,
                    slot.y,
                    segments.join(",")
                ));
            }
        }
        Wfc2dTileMedia::Bitmap(Wfc2dBitmapMedia { width, height, .. }) => match bitmaps.entry(tile.id.clone()).or_insert_with(|| crate::standards::v1::subsets::any::io::binary::snapshot::tile_media_png_data_url(&tile.media)) {
            Some(data_url) => layers.push(format!(
                "{{\"id\":\"{prefix}-bitmap\",\"kind\":\"image\",\"dataUrl\":{},\"x\":{:.6},\"y\":{:.6},\"width\":{:.6},\"height\":{:.6}}}",
                semio_framework_pack_json::to_json_string(&*data_url),
                slot.x,
                slot.y,
                slot.width,
                slot.height
            )),
            None => layers.push(format!(
                "{{\"id\":\"{prefix}-bitmap\",\"kind\":\"rect\",\"name\":{},\"x\":{:.6},\"y\":{:.6},\"width\":{:.6},\"height\":{:.6}}}",
                semio_framework_pack_json::to_json_string(&format!("{width}×{height} bitmap")),
                slot.x,
                slot.y,
                slot.width,
                slot.height
            )),
        },
        Wfc2dTileMedia::Image(Wfc2dImageMedia { child }) => layers.push(format!(
            "{{\"id\":\"{prefix}-image\",\"kind\":\"rect\",\"name\":{},\"x\":{:.6},\"y\":{:.6},\"width\":{:.6},\"height\":{:.6}}}",
            semio_framework_pack_json::to_json_string(&child.child_id),
            slot.x,
            slot.y,
            slot.width,
            slot.height
        )),
        Wfc2dTileMedia::Empty => {}
    }
}

/// 🖼️ Live fill payload while the run is non-terminal; otherwise `None`.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FillWire { source_revision: Vec<u8>, #[serde(deserialize_with = "unique_assignments")] assignments: std::collections::BTreeMap<String, Option<String>>, contradiction: bool, done: bool, #[serde(default)] trace: Vec<FillTraceWire>, #[serde(default)] delta: bool, #[serde(default)] run: u64, #[serde(default)] revision: u64, #[serde(default)] base: u64, #[serde(default)] removed: Vec<String>, #[serde(default)] decided: u32, #[serde(default)] open: std::collections::BTreeMap<String, OpenWire>, #[serde(default)] activity: ActivityWire, #[serde(default)] scope: Vec<String>, #[serde(default)] part: u32, #[serde(default)] parts: u32 }
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenWire { count: u32, tiles: Vec<String> }
#[derive(Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ActivityWire { #[serde(default)] active: Option<String>, #[serde(default)] wave: Vec<String>, #[serde(default)] conflict: Option<String>, #[serde(default)] undone: Vec<String> }
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FillTraceWire { slot_id: String, tile_id: String, discarded: bool }
fn unique_assignments<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<std::collections::BTreeMap<String, Option<String>>, D::Error> {
    struct Visitor;
    impl<'de> serde::de::Visitor<'de> for Visitor {
        type Value = std::collections::BTreeMap<String, Option<String>>;
        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str("unique slot assignments") }
        fn visit_map<M: serde::de::MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut rows = std::collections::BTreeMap::new();
            while let Some((key, value)) = map.next_entry::<String, Option<String>>()? {
                if rows.insert(key, value).is_some() { return Err(serde::de::Error::custom("duplicate slot assignment")); }
            }
            Ok(rows)
        }
    }
    deserializer.deserialize_map(Visitor)
}
pub fn decode_original_fill<R: std::io::Read>(reader: R) -> Option<Wfc2dFillTickPayload> {
    let wire: FillWire = serde_json::from_reader(reader).ok()?;
    Some(Wfc2dFillTickPayload { source_revision: wire.source_revision, assignments: wire.assignments, contradiction: wire.contradiction, done: wire.done, trace: wire.trace.into_iter().map(|event| fill::Wfc2dFillTraceEvent { slot_id: event.slot_id, tile_id: event.tile_id, discarded: event.discarded }).collect(), delta: wire.delta, run: wire.run, revision: wire.revision, base: wire.base, removed: wire.removed, decided: wire.decided, open: wire.open.into_iter().map(|(slot, open)| (slot, fill::Wfc2dOpenSlot { count: open.count, tiles: open.tiles })).collect(), activity: fill::Wfc2dFillActivity { active: wire.activity.active, wave: wire.activity.wave, conflict: wire.activity.conflict, undone: wire.activity.undone }, scope: wire.scope, part: wire.part, parts: wire.parts })
}
pub fn select_fill_payload<R:std::io::Read>(tool_id:&str,state:semio_framework_tool_run::ToolRunState,base_revision:&[u8;32],reader:R)->Option<Wfc2dFillTickPayload> {
    if tool_id!=fill::TOOL_ID || matches!(state,semio_framework_tool_run::ToolRunState::Aborting|semio_framework_tool_run::ToolRunState::Aborted|semio_framework_tool_run::ToolRunState::Faulted){return None;}
    let payload=decode_original_fill(reader)?;
    ((state!=semio_framework_tool_run::ToolRunState::Finalized||payload.done)&&crate::editor::wfc2d::transient::source_matches(&payload.source_revision,Some(base_revision))).then_some(payload)
}
pub fn live_fill_payload(tool_run: Option<semio_plugin::OriginalToolRunView<'_>>) -> Option<Wfc2dFillTickPayload> {
    let run=tool_run?;let tick=select_fill_payload(run.tool_id,run.state,&run.identity.base_revision,run.payload?.reader()?)?;fill::Wfc2dFillFolds::resolve(run.identity.id,tick)
}

//#region 🔖️Overlay
/// 🔬️ The smallest screen size, in pixels, at which a slot still shows its state marks, its count and its candidate strip.
const MARKS_FROM_PX: f64 = 16.0;
const COUNT_FROM_PX: f64 = 40.0;
const STRIP_FROM_PX: f64 = 72.0;
/// 🧺️ How many candidate thumbnails one strip shows.
const STRIP_CELLS: usize = 6;

fn corners(x: f64, y: f64, width: f64, height: f64) -> String {
    format!("{{\"kind\":\"move\",\"to\":{}}},{{\"kind\":\"line\",\"to\":{}}},{{\"kind\":\"line\",\"to\":{}}},{{\"kind\":\"line\",\"to\":{}}},{{\"kind\":\"close\"}}", point([x, y]), point([x + width, y]), point([x + width, y + height]), point([x, y + height]))
}

fn line(from: [f64; 2], to: [f64; 2]) -> String {
    format!("{{\"kind\":\"move\",\"to\":{}}},{{\"kind\":\"line\",\"to\":{}}}", point(from), point(to))
}

/// ✏️ A screen-width stroked overlay path in a theme ink; `dash` is empty for a solid line.
fn stroke_layer(id: &str, segments: &str, ink: &str, width: f64, dash: &str) -> String {
    format!("{{\"id\":{},\"role\":\"overlay\",\"kind\":\"path\",\"segments\":[{segments}],\"stroke\":{{\"ink\":{{\"role\":\"{ink}\"}},\"width\":{width:.1},\"dash\":[{dash}],\"screenSpace\":true}}}}", semio_framework_pack_json::to_json_string(&id.to_string()))
}

fn text_layer(id: &str, content: &str, x: f64, y: f64, size: f64) -> String {
    format!("{{\"id\":{},\"role\":\"overlay\",\"kind\":\"text\",\"x\":{x:.6},\"y\":{y:.6},\"fill\":{{\"ink\":{{\"role\":\"foreground\"}}}},\"text\":{{\"content\":{},\"size\":{size:.6},\"fontFamily\":\"Share Tech Mono\"}}}}", semio_framework_pack_json::to_json_string(&id.to_string()), semio_framework_pack_json::to_json_string(&content.to_string()))
}

fn centre(slot: &crate::schema::snapshot::Wfc2dSlot) -> [f64; 2] {
    [slot.x + slot.width / 2.0, slot.y + slot.height / 2.0]
}

/// 🌊️ Everything a run and the selection add over the tiles: wave edges, state marks by shape and sign, candidate strips that step down with zoom, and selection outlines.
pub fn preview_overlay_layers(document: &Wfc2dSnapshot, view: &Wfc2dCollapseView, selection: &[String], zoom: f64) -> Vec<String> {
    let fit = preview_fit(document);
    let zoom = if zoom.is_finite() && zoom > 0.0 { zoom } else { 1.0 };
    let fitted: std::collections::HashMap<&str, crate::schema::snapshot::Wfc2dSlot> = document.slots.iter().map(|slot| (slot.id.as_str(), fitted_slot(slot, fit))).collect();
    let tiles: std::collections::HashMap<&str, &Wfc2dTile> = document.tiles.iter().map(|tile| (tile.id.as_str(), tile)).collect();
    let mut bitmaps = std::collections::HashMap::new();
    let mut layers = Vec::new();
    for edge in &document.edges {
        let (Some(from), Some(to)) = (fitted.get(edge.from_slot_id.as_str()), fitted.get(edge.to_slot_id.as_str())) else { continue };
        let segments = line(centre(from), centre(to));
        if view.wave_edges.contains(&edge.id) {
            layers.push(stroke_layer(&format!("wave-{}", edge.id), &segments, "info", 3.0, "8,5"));
        }
        if selection.contains(&format!("edge:{}", edge.id)) {
            layers.push(stroke_layer(&format!("picked-edge-{}", edge.id), &segments, "accent", 5.0, ""));
        }
    }
    for state in &view.slots {
        let Some(slot) = fitted.get(state.id.as_str()) else { continue };
        let screen = slot.width.min(slot.height) * zoom;
        let pixel = 1.0 / zoom;
        let inset = |by: f64| corners(slot.x + by * pixel, slot.y + by * pixel, (slot.width - 2.0 * by * pixel).max(0.0), (slot.height - 2.0 * by * pixel).max(0.0));
        if selection.contains(&state.id) {
            layers.push(stroke_layer(&format!("picked-{}", state.id), &inset(-2.0), "accent", 3.0, ""));
            layers.push(stroke_layer(&format!("picked-inner-{}", state.id), &inset(3.0), "accent", 1.0, ""));
        }
        if state.state == Wfc2dSlotState::Contradiction {
            layers.push(stroke_layer(&format!("conflict-{}", state.id), &format!("{},{},{}", inset(1.0), line([slot.x, slot.y], [slot.x + slot.width, slot.y + slot.height]), line([slot.x + slot.width, slot.y], [slot.x, slot.y + slot.height])), "danger", 3.0, ""));
        }
        if screen < MARKS_FROM_PX {
            continue;
        }
        if state.active {
            layers.push(stroke_layer(&format!("active-{}", state.id), &inset(1.0), "accent", 4.0, ""));
        }
        if state.wave {
            layers.push(stroke_layer(&format!("reached-{}", state.id), &inset(5.0), "info", 2.0, "6,4"));
        }
        if state.undone {
            layers.push(stroke_layer(&format!("undone-{}", state.id), &inset(8.0), "warning", 2.0, "2,4"));
        }
        if state.state == Wfc2dSlotState::Pinned {
            layers.push(stroke_layer(&format!("pinned-{}", state.id), &format!("{},{}", line([slot.x + slot.width - 12.0 * pixel, slot.y], [slot.x + slot.width, slot.y + 12.0 * pixel]), line([slot.x + slot.width - 7.0 * pixel, slot.y], [slot.x + slot.width, slot.y + 7.0 * pixel])), "foreground", 2.0, ""));
        }
        if state.state == Wfc2dSlotState::Restricted {
            layers.push(stroke_layer(&format!("restricted-{}", state.id), &inset(2.0), "muted", 2.0, "1,3"));
        }
        let signs = marks(state);
        let open = state.tile.is_none() && state.state != Wfc2dSlotState::Contradiction;
        let count = if open && screen >= COUNT_FROM_PX { state.count.to_string() } else { String::new() };
        let badge = [signs, count].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
        if !badge.is_empty() {
            layers.push(text_layer(&format!("badge-{}", state.id), &badge, slot.x + 4.0 * pixel, slot.y + if screen >= COUNT_FROM_PX { 19.0 } else { 3.0 } * pixel, 13.0 * pixel));
        }
        if !open || screen < STRIP_FROM_PX {
            continue;
        }
        let shown: Vec<&Wfc2dTile> = state.candidates.iter().filter_map(|id| tiles.get(id.as_str()).copied()).take(STRIP_CELLS).collect();
        if shown.is_empty() {
            continue;
        }
        let gap = 3.0 * pixel;
        let side = ((slot.width - gap * (shown.len() as f64 + 1.0)) / shown.len() as f64).min(slot.height * 0.3).max(0.0);
        for (index, tile) in shown.iter().enumerate() {
            let cell = crate::schema::snapshot::Wfc2dSlot { id: state.id.clone(), x: slot.x + gap + index as f64 * (side + gap), y: slot.y + slot.height - side - gap, width: side, height: side, pinned_tile_id: None, allowed_tile_ids: Vec::new() };
            media_layers(&format!("candidate-{}-{}", state.id, tile.id), &cell, tile, &mut layers, &mut bitmaps);
            layers.push(stroke_layer(&format!("candidate-frame-{}-{}", state.id, tile.id), &corners(cell.x, cell.y, side, side), "muted", 1.0, ""));
        }
    }
    layers
}

/// 👆️ What a click at canvas world `(x, y)` picks: the topmost slot holding it, else the nearest adjacency within `8` screen pixels.
pub fn preview_pick(document: &Wfc2dSnapshot, x: f64, y: f64, zoom: f64) -> Option<String> {
    let fit = preview_fit(document);
    let holds = |slot: &&crate::schema::snapshot::Wfc2dSlot| x >= fit.x(slot.x) && x <= fit.x(slot.x + slot.width) && y >= fit.y(slot.y) && y <= fit.y(slot.y + slot.height);
    if let Some(slot) = document.slots.iter().rev().find(holds) {
        return Some(slot.id.clone());
    }
    let reach = 8.0 / if zoom.is_finite() && zoom > 0.0 { zoom } else { 1.0 };
    let at = |id: &str| document.slots.iter().find(|slot| slot.id == id).map(|slot| centre(&fitted_slot(slot, fit)));
    let distance = |from: [f64; 2], to: [f64; 2]| {
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length = dx * dx + dy * dy;
        let along = if length == 0.0 { 0.0 } else { (((x - from[0]) * dx + (y - from[1]) * dy) / length).clamp(0.0, 1.0) };
        (x - from[0] - along * dx).hypot(y - from[1] - along * dy)
    };
    document
        .edges
        .iter()
        .filter_map(|edge| Some((distance(at(&edge.from_slot_id)?, at(&edge.to_slot_id)?), edge)))
        .filter(|(away, _)| *away <= reach)
        .min_by(|left, right| left.0.total_cmp(&right.0))
        .map(|(_, edge)| format!("edge:{}", edge.id))
}
/// 🔲️ What a rectangle dragged between two canvas world points picks: every slot it touches, in document order.
pub fn preview_pick_rect(document: &Wfc2dSnapshot, from: [f64; 2], to: [f64; 2]) -> Vec<String> {
    let fit = preview_fit(document);
    let (left, right, top, bottom) = (from[0].min(to[0]), from[0].max(to[0]), from[1].min(to[1]), from[1].max(to[1]));
    document.slots.iter().filter(|slot| fit.x(slot.x) <= right && fit.x(slot.x + slot.width) >= left && fit.y(slot.y) <= bottom && fit.y(slot.y + slot.height) >= top).map(|slot| slot.id.clone()).collect()
}

/// 🪪️ Whether a canvas message comes from this pane's surface.
pub fn owns_surface(surface_id: &str) -> bool {
    surface_id == WFC_2D_PREVIEW_SURFACE || surface_id.ends_with(WFC_2D_PREVIEW_WINDOW)
}
//#endregion 🔖️Overlay

/// 🖼️ The board's layer array: one bounds layer and its tile media per slot, in document order.
pub fn preview_layers_json(document: &Wfc2dSnapshot, transient: &Wfc2dTransient, fill: Option<&Wfc2dFillTickPayload>) -> String {
    format!("[{}]", tile_layers(document, &collapse_view(document, transient, fill)).join(","))
}

fn tile_layers(document: &Wfc2dSnapshot, view: &Wfc2dCollapseView) -> Vec<String> {
    let fit = preview_fit(document);
    let mut layers: Vec<String> = Vec::new();
    let tiles: std::collections::HashMap<&str, &Wfc2dTile> = document.tiles.iter().map(|tile| (tile.id.as_str(), tile)).collect();
    let mut bitmaps: std::collections::HashMap<String, Option<String>> = std::collections::HashMap::new();
    for (slot, state) in document.slots.iter().zip(&view.slots) {
        let tile = state.tile.as_deref().and_then(|id| tiles.get(id).copied());
        slot_layers(&fitted_slot(slot, fit), tile, &mut layers, &mut bitmaps);
    }
    layers
}
//#endregion 🔖️Paint

//#region 🔖️Render
pub fn render(document: &Wfc2dSnapshot, transient: &Wfc2dTransient, tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, camera_x: f64, camera_y: f64, zoom: f64, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    let fill = live_fill_payload(tool_run);
    render_with_payload(document, transient, fill.as_ref(), &[], camera_x, camera_y, zoom, locale)
}
#[allow(clippy::too_many_arguments)]
pub fn render_with_payload(document: &Wfc2dSnapshot, transient: &Wfc2dTransient, fill: Option<&Wfc2dFillTickPayload>, selection: &[String], camera_x: f64, camera_y: f64, zoom: f64, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    let view = collapse_view(document, transient, fill);
    let mut layers = tile_layers(document, &view);
    layers.extend(preview_overlay_layers(document, &view, selection, zoom));
    layers.push(WFC_2D_PREVIEW_MARQUEE.to_string());
    scene_surface(WFC_2D_PREVIEW_SURFACE, semio_ui_contract::SurfaceKind::Canvas2d, &Canvas2dScene::base(camera_x, camera_y, zoom, format!("[{}]", layers.join(","))), semio_plugin::surface_name(locale, "Preview", "Vorschau"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
