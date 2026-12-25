//! 🧩️ The canvas layers of one grid board, shared by the authoring and the solved pane: tile media for decided cells, candidate mosaics or counts for open ones, and shape marks so no state is told by colour alone.

use crate::editor::grid2d::cells::{mosaic_hit, mosaic_slot, CellDomain, Hand};
use crate::schema::snapshot::{Grid2dSnapshot, WfcColor, WfcPathSegment, WfcTile2d, WfcTileMedia2d};
use crate::standards::v1::subsets::any::io::binary::snapshot::decode_palette_indices;
use serde_json::{json, Value};
use std::collections::HashSet;

//#region 🔖️Detail
/// 📏️ Above this many cells a board draws one swatch per decided cell and a count per open one.
pub const MAXIMUM_DETAILED_CELLS: usize = 1024;
/// 🔳️ Above this many cells no board previews mosaics, at any zoom.
pub const MAXIMUM_MOSAIC_CELLS: usize = 256;
/// 📦️ The most bytes of layer JSON one board publishes; a larger drawing does not fit its surface.
pub const BOARD_LAYERS_BUDGET_BYTES: usize = 192 * 1024;
/// 🔢️ The most bytes of candidate counts a compact board publishes.
const COMPACT_COUNT_BYTES: usize = 48 * 1024;
/// 🚩️ The most marks of one kind an overview draws.
const OVERVIEW_MARKS: usize = 256;
/// 🔳️ The most candidates one cell previews as a mosaic.
pub const MAXIMUM_MOSAIC_TILES: usize = 16;
/// 👁️ On-screen cell sizes in CSS pixels from which a mosaic and a candidate count are legible.
const MOSAIC_PIXELS: f64 = 36.0;
const COUNT_PIXELS: f64 = 14.0;
/// 🎨️ The most bitmap pixels one tile drawing paints as single rectangles.
const MAXIMUM_PIXEL_RECTS: usize = 64;
/// 🧮️ The most bitmap rectangles a whole board may publish before tiles fall back to one swatch each.
const MAXIMUM_BOARD_PIXEL_RECTS: usize = 512;

const COLOR_OPEN: &str = "#334155";
const COLOR_PINNED: &str = "#1e3a8a";
const COLOR_RESTRICTED: &str = "#4c1d95";
const COLOR_MASKED: &str = "#450a0a";
const COLOR_EMPTY: &str = "#7f1d1d";

const INK: [f64; 4] = [0.97, 0.98, 0.99, 1.0];
const SELECTION: [f64; 4] = [0.98, 0.75, 0.14, 1.0];
const DANGER: [f64; 4] = [0.97, 0.44, 0.44, 1.0];
const ACTIVE: [f64; 4] = [0.22, 0.89, 0.96, 1.0];

/// 👁️ Whether a board of this cell size, cell count and zoom previews candidates as mosaics.
pub fn mosaic_visible(document: &Grid2dSnapshot, zoom: f64) -> bool {
    document.width as usize * document.height as usize <= MAXIMUM_MOSAIC_CELLS && document.cell_width.min(document.cell_height) * zoom >= MOSAIC_PIXELS
}
//#endregion 🔖️Detail

//#region 🔖️Board
/// ⚡️ What a run is doing right now, by row-major cell index.
#[derive(Clone, Debug, Default)]
pub struct Activity {
    pub active: Option<u32>,
    pub wave: HashSet<u32>,
    pub contradiction: Option<u32>,
    pub undone: HashSet<u32>,
}

/// 🗺️ Everything one board shows. `domains` is row-major and may be empty when nothing is known about open cells.
pub struct Board<'a> {
    pub document: &'a Grid2dSnapshot,
    pub domains: &'a [CellDomain],
    pub activity: Activity,
    pub selected: HashSet<(u32, u32)>,
    pub zoom: f64,
}

fn color_rgba(color: WfcColor) -> [f64; 4] {
    [f64::from(color.r.min(255)) / 255.0, f64::from(color.g.min(255)) / 255.0, f64::from(color.b.min(255)) / 255.0, f64::from(color.a.min(255)) / 255.0]
}

/// 🎨️ One representative colour of a tile: a vector's first fill, a bitmap's palette-weighted average.
pub fn swatch(tile: &WfcTile2d) -> WfcColor {
    let fallback = WfcColor { r: 100, g: 116, b: 139, a: 255 };
    match &tile.media {
        WfcTileMedia2d::Vector { paths } => paths.iter().find_map(|path| path.fill.or(path.stroke)).unwrap_or(fallback),
        WfcTileMedia2d::Bitmap { palette, pixels, .. } if !palette.is_empty() => {
            let indices = decode_palette_indices(pixels);
            let mut totals = [0u64; 4];
            for index in &indices {
                let color = palette[usize::from(*index) % palette.len()];
                for (total, channel) in totals.iter_mut().zip([color.r, color.g, color.b, color.a]) {
                    *total += u64::from(channel);
                }
            }
            match indices.len() as u64 {
                0 => palette[0],
                count => WfcColor { r: (totals[0] / count) as u32, g: (totals[1] / count) as u32, b: (totals[2] / count) as u32, a: (totals[3] / count) as u32 },
            }
        }
        _ => fallback,
    }
}

fn hex(color: WfcColor) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r.min(255), color.g.min(255), color.b.min(255))
}

fn rect_layer(id: String, rect: [f64; 4], color: &str) -> Value {
    json!({ "id": id, "x": rect[0], "y": rect[1], "width": rect[2], "height": rect[3], "color": color })
}

/// 🖼️ The layers that draw `tile` scaled into `rect`; `detail` allows vector paths and single bitmap pixels, else one swatch.
pub fn tile_layers(tile: &WfcTile2d, id: &str, rect: [f64; 4], detail: bool, layers: &mut Vec<Value>) {
    let [x, y, width, height] = rect;
    match &tile.media {
        WfcTileMedia2d::Vector { paths } if detail && !paths.is_empty() => {
            for (index, path) in paths.iter().enumerate() {
                let segments: Vec<Value> = path
                    .segments
                    .iter()
                    .map(|segment| match segment {
                        WfcPathSegment::MoveTo { to } => json!({ "kind": "move", "to": [to.x, to.y] }),
                        WfcPathSegment::LineTo { to } => json!({ "kind": "line", "to": [to.x, to.y] }),
                        WfcPathSegment::QuadTo { ctrl, to } => json!({ "kind": "quad", "ctrl": [ctrl.x, ctrl.y], "to": [to.x, to.y] }),
                        WfcPathSegment::CubicTo { ctrl1, ctrl2, to } => json!({ "kind": "cubic", "ctrl1": [ctrl1.x, ctrl1.y], "ctrl2": [ctrl2.x, ctrl2.y], "to": [to.x, to.y] }),
                        WfcPathSegment::Close => json!({ "kind": "close" }),
                    })
                    .collect();
                let mut layer = json!({ "id": format!("{id}-path-{index}"), "transform": [width, 0.0, 0.0, height, x, y], "segments": segments });
                if let Some(fill) = path.fill {
                    layer["fill"] = json!({ "color": color_rgba(fill) });
                }
                if let Some(stroke) = path.stroke {
                    layer["stroke"] = json!({ "color": color_rgba(stroke), "width": path.stroke_width });
                }
                layers.push(layer);
            }
        }
        WfcTileMedia2d::Bitmap { width: columns, height: rows, palette, pixels } if detail && !palette.is_empty() && (1..=MAXIMUM_PIXEL_RECTS).contains(&((*columns as usize).saturating_mul(*rows as usize))) => {
            let indices = decode_palette_indices(pixels);
            let (pixel_width, pixel_height) = (width / f64::from(*columns), height / f64::from(*rows));
            for offset in 0..(*columns as usize) * (*rows as usize) {
                let color = palette[usize::from(*indices.get(offset).unwrap_or(&0)) % palette.len()];
                let column = (offset % (*columns as usize)) as f64;
                let row = (offset / (*columns as usize)) as f64;
                layers.push(rect_layer(format!("{id}-px-{offset}"), [x + column * pixel_width, y + row * pixel_height, pixel_width, pixel_height], &hex(color)));
            }
        }
        WfcTileMedia2d::Image { child } => {
            let mut layer = rect_layer(id.to_string(), rect, "#0f766e");
            layer["name"] = json!(child.child_id);
            layers.push(layer);
        }
        _ => layers.push(rect_layer(id.to_string(), rect, &hex(swatch(tile)))),
    }
}

/// ✒️ A stroked shape in the cell's unit square, its stroke width in screen pixels.
fn mark(id: String, rect: [f64; 4], color: [f64; 4], stroke: f64, dash: &[f64], points: &[[f64; 2]], closed: bool) -> Value {
    let [x, y, width, height] = rect;
    let mut segments: Vec<Value> = points.iter().enumerate().map(|(index, point)| json!({ "kind": if index == 0 { "move" } else { "line" }, "to": [x + point[0] * width, y + point[1] * height] })).collect();
    if closed {
        segments.push(json!({ "kind": "close" }));
    }
    json!({ "id": id, "segments": segments, "stroke": { "color": color, "width": stroke, "dash": dash, "screenSpace": true } })
}

/// 🔺️ The filled corner that tells a pinned cell apart.
fn pin_mark(id: String, rect: [f64; 4]) -> Value {
    let [x, y, width, height] = rect;
    let side = 0.32;
    json!({ "id": id, "segments": [{ "kind": "move", "to": [x, y] }, { "kind": "line", "to": [x + side * width, y] }, { "kind": "line", "to": [x, y + side * height] }, { "kind": "close" }], "fill": { "color": INK } })
}

fn outline(id: String, rect: [f64; 4], inset: f64, color: [f64; 4], stroke: f64, dash: &[f64]) -> Value {
    mark(id, rect, color, stroke, dash, &[[inset, inset], [1.0 - inset, inset], [1.0 - inset, 1.0 - inset], [inset, 1.0 - inset]], true)
}

fn fits(layers: &[Value]) -> bool {
    let mut left = BOARD_LAYERS_BUDGET_BYTES;
    layers.iter().all(|layer| left.checked_sub(layer.to_string().len() + 1).map(|rest| left = rest).is_some())
}

fn ground_color(masked: bool, empty: bool, pinned: bool, restricted: bool) -> &'static str {
    match () {
        () if masked => COLOR_MASKED,
        () if empty => COLOR_EMPTY,
        () if pinned => COLOR_PINNED,
        () if restricted => COLOR_RESTRICTED,
        () => COLOR_OPEN,
    }
}

/// 🧱️ The canvas layer list of one board, O(cells), within [`BOARD_LAYERS_BUDGET_BYTES`]: every cell drawn on its
/// own where that fits, else merged by style, else an overview of one colour per block of cells.
pub fn layers(board: &Board<'_>) -> Vec<Value> {
    let detailed = per_cell(board);
    if fits(&detailed) {
        return detailed;
    }
    let merged = compact(detailed, board.document.tiles.len());
    if fits(&merged) {
        return merged;
    }
    let mut block = 1;
    loop {
        let drawn = overview(board, block);
        if fits(&drawn) || block >= board.document.width.max(board.document.height) {
            return drawn;
        }
        block *= 2;
    }
}

/// 🗺️ One colour per `block` × `block` cells, taken from their first cell, with the selection, the contradictions and
/// the cell being decided outlined over it.
fn overview(board: &Board<'_>, block: u32) -> Vec<Value> {
    let document = board.document;
    let hand = Hand::of(document);
    let tiles: std::collections::HashMap<&str, &WfcTile2d> = document.tiles.iter().map(|tile| (tile.id.as_str(), tile)).collect();
    let swatches: Vec<String> = document.tiles.iter().map(|tile| hex(swatch(tile))).collect();
    let rect = |x: u32, y: u32, width: u32, height: u32| [f64::from(x) * document.cell_width, f64::from(y) * document.cell_height, f64::from(width) * document.cell_width, f64::from(height) * document.cell_height];
    let mut colors = Styles::new();
    for y in (0..document.height).step_by(block as usize) {
        for x in (0..document.width).step_by(block as usize) {
            let masked = hand.masked.contains(&(x, y));
            let domain = board.domains.get((y * document.width + x) as usize);
            let pinned = hand.pinned.get(&(x, y));
            let decided = pinned.and_then(|tile| tiles.get(tile)).map(|tile| hex(swatch(tile))).or_else(|| domain.and_then(CellDomain::decided).and_then(|tile| swatches.get(tile as usize).cloned()));
            let empty = domain.is_some_and(|domain| domain.count == 0);
            let color = decided.filter(|_| !masked && !empty).unwrap_or_else(|| ground_color(masked, empty, pinned.is_some(), hand.restricted.contains_key(&(x, y))).to_string());
            colors.group(Value::from(color)).push(rect(x, y, block.min(document.width - x), block.min(document.height - y)));
        }
    }
    let mut layers = Vec::new();
    runs("board-ground", colors, &mut layers);
    let mut selected = 0;
    for y in 0..document.height {
        let mut x = 0;
        while x < document.width && selected < OVERVIEW_MARKS {
            let run = (x..document.width).take_while(|x| board.selected.contains(&(*x, y))).count() as u32;
            if run > 0 {
                layers.push(outline(format!("board-selected-{x}-{y}"), rect(x, y, run, 1), 0.0, SELECTION, 3.0, &[]));
                selected += 1;
            }
            x += run + 1;
        }
    }
    let empty = board.domains.iter().enumerate().filter(|(_, domain)| domain.count == 0).map(|(index, _)| index as u32);
    let at = |index: u32| (index % document.width.max(1), index / document.width.max(1));
    for (x, y) in empty.chain(board.activity.contradiction).map(at).filter(|cell| !hand.masked.contains(cell)).take(OVERVIEW_MARKS) {
        layers.push(outline(format!("board-contradiction-{x}-{y}"), rect(x, y, 1, 1), 0.08, DANGER, 3.0, &[]));
    }
    if let Some((x, y)) = board.activity.active.map(at) {
        layers.push(outline("board-active".to_string(), rect(x, y, 1, 1), 0.05, ACTIVE, 3.0, &[6.0, 3.0]));
    }
    layers
}

/// 🔬️ Every cell drawn on its own.
fn per_cell(board: &Board<'_>) -> Vec<Value> {
    let document = board.document;
    let hand = Hand::of(document);
    let cells = document.width as usize * document.height as usize;
    let detail = cells <= MAXIMUM_DETAILED_CELLS;
    let pixels = document.cell_width.min(document.cell_height) * board.zoom;
    let mosaic = mosaic_visible(document, board.zoom);
    let tiles: std::collections::HashMap<&str, &WfcTile2d> = document.tiles.iter().map(|tile| (tile.id.as_str(), tile)).collect();
    let pixel_rects = document.tiles.iter().filter_map(|tile| match &tile.media {
        WfcTileMedia2d::Bitmap { width, height, .. } => Some((*width as usize).saturating_mul(*height as usize)),
        _ => None,
    });
    let largest = pixel_rects.max().unwrap_or(0);
    let painted = |drawings: usize| cells.saturating_mul(drawings).saturating_mul(largest) <= MAXIMUM_BOARD_PIXEL_RECTS;
    let mut layers = Vec::with_capacity(cells);
    let mut marks = Vec::new();
    for y in 0..document.height {
        for x in 0..document.width {
            let index = y * document.width + x;
            let id = format!("cell-{x}-{y}");
            let rect = [f64::from(x) * document.cell_width, f64::from(y) * document.cell_height, document.cell_width, document.cell_height];
            let masked = hand.masked.contains(&(x, y));
            let pinned = hand.pinned.get(&(x, y)).copied();
            let restricted = hand.restricted.contains_key(&(x, y));
            let domain = board.domains.get(index as usize);
            let empty = !masked && domain.is_some_and(|domain| domain.count == 0);
            let color = ground_color(masked, empty, pinned.is_some(), restricted);
            layers.push(rect_layer(id.clone(), rect, color));
            if masked {
                marks.push(mark(format!("{id}-mask"), rect, INK, 1.5, &[], &[[0.2, 0.2], [0.8, 0.8]], false));
                marks.push(mark(format!("{id}-mask-b"), rect, INK, 1.5, &[], &[[0.8, 0.2], [0.2, 0.8]], false));
            } else {
                let decided = pinned.and_then(|tile| tiles.get(tile).copied()).or_else(|| domain.and_then(CellDomain::decided).and_then(|tile| document.tiles.get(tile as usize)));
                match (decided, domain) {
                    (Some(tile), _) => tile_layers(tile, &format!("{id}-tile"), rect, detail && (painted(1) || !matches!(tile.media, WfcTileMedia2d::Bitmap { .. })), &mut layers),
                    (None, Some(domain)) if mosaic && (1..=MAXIMUM_MOSAIC_TILES).contains(&domain.tiles.len()) => {
                        for (slot, tile) in domain.tiles.iter().enumerate() {
                            let [u, v, width, height] = mosaic_slot(domain.tiles.len(), slot);
                            if let Some(tile) = document.tiles.get(*tile as usize) {
                                tile_layers(tile, &format!("{id}-candidate-{slot}"), [rect[0] + u * rect[2], rect[1] + v * rect[3], width * rect[2], height * rect[3]], painted(domain.tiles.len()) || !matches!(tile.media, WfcTileMedia2d::Bitmap { .. }), &mut layers);
                            }
                        }
                    }
                    _ => {}
                }
                if let Some(domain) = domain.filter(|domain| domain.count != 1 && pixels >= COUNT_PIXELS) {
                    let size = document.cell_width.min(document.cell_height) * if mosaic && !domain.tiles.is_empty() && domain.tiles.len() <= MAXIMUM_MOSAIC_TILES { 0.2 } else { 0.4 };
                    marks.push(json!({ "id": format!("{id}-count"), "x": rect[0] + rect[2] * 0.36, "y": rect[1], "text": { "content": domain.count.to_string(), "size": size, "fontFamily": "Share Tech Mono" }, "fill": { "color": INK } }));
                }
            }
            if pinned.is_some() {
                marks.push(pin_mark(format!("{id}-pin"), rect));
            }
            if restricted && !masked && pinned.is_none() {
                marks.push(mark(format!("{id}-restricted"), rect, INK, 1.5, &[], &[[0.0, 0.32], [0.32, 0.0]], false));
                marks.push(mark(format!("{id}-restricted-b"), rect, INK, 1.5, &[], &[[0.0, 0.18], [0.18, 0.0]], false));
            }
            let contradicted = !masked && board.activity.contradiction == Some(index);
            if empty || contradicted && domain.is_none() {
                marks.push(outline(format!("{id}-contradiction"), rect, 0.08, DANGER, 3.0, &[]));
                marks.push(mark(format!("{id}-contradiction-cross"), rect, DANGER, 3.0, &[], &[[0.3, 0.3], [0.7, 0.7]], false));
                marks.push(mark(format!("{id}-contradiction-cross-b"), rect, DANGER, 3.0, &[], &[[0.7, 0.3], [0.3, 0.7]], false));
            }
            if contradicted && !empty && domain.is_some() {
                marks.push(outline(format!("{id}-taken-back"), rect, 0.08, DANGER, 2.0, &[4.0, 3.0]));
            }
            if board.activity.undone.contains(&index) {
                marks.push(mark(format!("{id}-undone"), rect, DANGER, 2.0, &[2.0, 2.0], &[[0.15, 0.85], [0.85, 0.15]], false));
            }
            if board.activity.wave.contains(&index) {
                marks.push(outline(format!("{id}-wave"), rect, 0.12, ACTIVE, 1.5, &[2.0, 3.0]));
            }
            if board.activity.active == Some(index) {
                marks.push(outline(format!("{id}-active"), rect, 0.05, ACTIVE, 3.0, &[6.0, 3.0]));
            }
            if board.selected.contains(&(x, y)) {
                marks.push(outline(format!("{id}-selected"), rect, 0.02, SELECTION, 3.0, &[]));
            }
        }
    }
    layers.append(&mut marks);
    layers
}

/// 🗃️ Items grouped by the text of their style, groups in the order they first appear.
struct Styles<T> {
    index: std::collections::HashMap<String, usize>,
    groups: Vec<(Value, Vec<T>)>,
}

impl<T> Styles<T> {
    fn new() -> Self {
        Self { index: Default::default(), groups: Vec::new() }
    }

    fn group(&mut self, style: Value) -> &mut Vec<T> {
        let next = self.groups.len();
        let at = *self.index.entry(style.to_string()).or_insert(next);
        if at == next {
            self.groups.push((style, Vec::new()));
        }
        &mut self.groups[at].1
    }
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or(0.0)
}

fn rounded(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// 📐️ A path segment with its points moved by the canvas transform `[a, b, c, d, e, f]`.
fn placed(segment: &Value, [a, b, c, d, e, f]: [f64; 6]) -> Value {
    let mut placed = segment.clone();
    for key in ["to", "ctrl", "ctrl1", "ctrl2"] {
        if let Some(point) = segment.get(key) {
            let (x, y) = (number(&point[0]), number(&point[1]));
            placed[key] = json!([rounded(a * x + c * y + e), rounded(b * x + d * y + f)]);
        }
    }
    placed
}

/// 🟥️ One filled path per colour, horizontal neighbours of a colour joined into one run.
fn runs(prefix: &str, colors: Styles<[f64; 4]>, layers: &mut Vec<Value>) {
    for (at, (color, rects)) in colors.groups.into_iter().enumerate() {
        let mut joined: Vec<[f64; 4]> = Vec::new();
        for [x, y, width, height] in rects {
            match joined.iter_mut().rev().take(2).find(|run| run[1] == y && run[3] == height && (run[0] + run[2] - x).abs() < 1e-9) {
                Some(run) => run[2] += width,
                None => joined.push([x, y, width, height]),
            }
        }
        let segments: Vec<Value> = joined
            .into_iter()
            .flat_map(|[x, y, width, height]| {
                let (right, bottom) = (rounded(x + width), rounded(y + height));
                [json!({ "kind": "move", "to": [x, y] }), json!({ "kind": "line", "to": [right, y] }), json!({ "kind": "line", "to": [right, bottom] }), json!({ "kind": "line", "to": [x, bottom] }), json!({ "kind": "close" })]
            })
            .collect();
        let hex = color.as_str().unwrap_or_default();
        let channel = |from: usize| hex.get(from..from + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok()).map_or(0.0, |value| f64::from(value) / 255.0);
        layers.push(json!({ "id": format!("{prefix}-{at}"), "segments": segments, "fill": { "color": [channel(1), channel(3), channel(5), 1.0] } }));
    }
}

/// 🔗️ The same strokes with straight horizontal and vertical pieces that touch joined into one.
fn joined_lines(segments: Vec<Value>) -> Vec<Value> {
    let (mut straight, mut kept) = (std::collections::BTreeMap::<(bool, i64), Vec<(f64, f64)>>::new(), Vec::new());
    let mut rest = segments.as_slice();
    while let Some((first, tail)) = rest.split_first() {
        let end = tail.iter().position(|segment| segment["kind"] == "move").unwrap_or(tail.len());
        let (subpath, next) = rest.split_at(end + 1);
        rest = next;
        let ends = (subpath.len() == 2 && subpath[1]["kind"] == "line").then(|| ((number(&first["to"][0]), number(&first["to"][1])), (number(&subpath[1]["to"][0]), number(&subpath[1]["to"][1]))));
        match ends {
            Some(((x0, y0), (x1, y1))) if y0 == y1 => straight.entry((false, (y0 * 1000.0).round() as i64)).or_default().push((x0.min(x1), x0.max(x1))),
            Some(((x0, y0), (x1, y1))) if x0 == x1 => straight.entry((true, (x0 * 1000.0).round() as i64)).or_default().push((y0.min(y1), y0.max(y1))),
            _ => kept.extend_from_slice(subpath),
        }
    }
    for ((vertical, at), mut spans) in straight {
        spans.sort_by(|left, right| left.0.total_cmp(&right.0));
        let mut joined: Vec<(f64, f64)> = Vec::new();
        for (from, to) in spans {
            match joined.last_mut() {
                Some(last) if from <= last.1 + 1e-6 => last.1 = last.1.max(to),
                _ => joined.push((from, to)),
            }
        }
        let at = at as f64 / 1000.0;
        let point = |along: f64| if vertical { [at, along] } else { [along, at] };
        kept.extend(joined.into_iter().flat_map(|(from, to)| [json!({ "kind": "move", "to": point(from) }), json!({ "kind": "line", "to": point(to) })]));
    }
    kept
}

fn paths(prefix: &str, styles: Styles<Value>, layers: &mut Vec<Value>) {
    for (at, (mut style, segments)) in styles.groups.into_iter().enumerate() {
        let segments = if style.get("stroke").is_some() && style.get("fill").is_none() { joined_lines(segments) } else { segments };
        style["id"] = json!(format!("{prefix}-{at}"));
        style["segments"] = Value::Array(segments);
        layers.push(style);
    }
}

/// 🗜️ The same drawing with one path per style instead of layers per cell; a candidate count stays only where propagation narrowed the cell, up to [`COMPACT_COUNT_BYTES`].
fn compact(layers: Vec<Value>, tiles: usize) -> Vec<Value> {
    let (mut grounds, mut swatches) = (Styles::new(), Styles::new());
    let (mut drawings, mut marks) = (Styles::new(), Styles::new());
    let mut counts = Vec::new();
    let (full, mut spent) = (tiles.to_string(), 0usize);
    for mut layer in layers {
        if layer.get("text").is_some() {
            if layer["text"]["content"] != full.as_str() {
                spent += layer.to_string().len();
                if spent <= COMPACT_COUNT_BYTES {
                    counts.push(layer);
                }
            }
        } else if layer.get("width").is_some() {
            let id = layer["id"].as_str().unwrap_or_default();
            let ground = id.matches('-').count() == 2;
            let rect = [number(&layer["x"]), number(&layer["y"]), number(&layer["width"]), number(&layer["height"])];
            let colors = if ground { &mut grounds } else { &mut swatches };
            colors.group(layer["color"].take()).push(rect);
        } else if let Some(style) = layer.as_object_mut() {
            style.remove("id");
            let segments = match style.remove("segments") {
                Some(Value::Array(segments)) => segments,
                _ => Vec::new(),
            };
            match style.remove("transform") {
                Some(transform) => {
                    let matrix: [f64; 6] = std::array::from_fn(|at| number(&transform[at]));
                    if let Some(stroke) = style.get_mut("stroke") {
                        stroke["width"] = json!(rounded(number(&stroke["width"]) * (matrix[0].abs() + matrix[3].abs()) / 2.0));
                    }
                    drawings.group(layer).extend(segments.iter().map(|segment| placed(segment, matrix)));
                }
                None => marks.group(layer).extend(segments.iter().map(|segment| placed(segment, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]))),
            }
        }
    }
    let mut merged = Vec::new();
    runs("board-ground", grounds, &mut merged);
    runs("board-tile", swatches, &mut merged);
    paths("board-drawing", drawings, &mut merged);
    paths("board-mark", marks, &mut merged);
    merged.append(&mut counts);
    merged
}

/// 👆️ The candidate tile drawn under a world point, for a board that previews mosaics at this zoom.
pub fn candidate_at(document: &Grid2dSnapshot, domains: &[CellDomain], zoom: f64, world: (f64, f64)) -> Option<((u32, u32), u32)> {
    if !mosaic_visible(document, zoom) {
        return None;
    }
    let (column, row) = (world.0 / document.cell_width, world.1 / document.cell_height);
    if column < 0.0 || row < 0.0 || column >= f64::from(document.width) || row >= f64::from(document.height) {
        return None;
    }
    let (x, y) = (column as u32, row as u32);
    let domain = domains.get((y * document.width + x) as usize).filter(|domain| domain.count > 1 && domain.tiles.len() <= MAXIMUM_MOSAIC_TILES)?;
    let slot = mosaic_hit(domain.tiles.len(), column.fract(), row.fract())?;
    Some(((x, y), domain.tiles[slot]))
}
//#endregion 🔖️Board
