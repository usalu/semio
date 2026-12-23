//! 🧩️ The canvas layers of one grid board, shared by the authoring and the solved pane: tile media for decided cells, candidate mosaics or counts for open ones, and shape marks so no state is told by colour alone.

use crate::editor::grid2d::cells::{mosaic_hit, mosaic_slot, CellDomain, Hand};
use crate::schema::snapshot::{Grid2dSnapshot, WfcColor, WfcPathSegment, WfcTile2d, WfcTileMedia2d};
use crate::standards::v1::subsets::any::io::binary::snapshot::decode_palette_indices;
use serde_json::{json, Value};
use std::collections::HashSet;

//#region 🔖️Detail
/// 📏️ Above this many cells a board draws one swatch per decided cell and a count per open one.
pub const MAXIMUM_DETAILED_CELLS: usize = 1024;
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
    document.width as usize * document.height as usize <= MAXIMUM_DETAILED_CELLS && document.cell_width.min(document.cell_height) * zoom >= MOSAIC_PIXELS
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

/// 🧱️ The canvas layer list of one board, O(cells).
pub fn layers(board: &Board<'_>) -> Vec<Value> {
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
            let color = match () {
                () if masked => COLOR_MASKED,
                () if empty => COLOR_EMPTY,
                () if pinned.is_some() => COLOR_PINNED,
                () if restricted => COLOR_RESTRICTED,
                () => COLOR_OPEN,
            };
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
