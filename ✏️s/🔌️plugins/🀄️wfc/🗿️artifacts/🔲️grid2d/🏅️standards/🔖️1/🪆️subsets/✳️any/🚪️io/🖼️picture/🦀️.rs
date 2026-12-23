//! 🖼️ The grid2d tiling as a drawing: one outlined rectangle per unmasked cell, the media of the tile it shows, outlines alone where
//! nothing is solved.

use crate::schema::snapshot::{cell_rect, Grid2dSnapshot, WfcColor, WfcPathSegment, WfcPoint2, WfcTileMedia2d, WFC_GRID2D_MAX_EXTENT};
use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use std::collections::{BTreeMap, BTreeSet};

/// 📏️ The longer side of the drawn board in page units.
pub const PICTURE_EXTENT: f64 = 1024.0;
const PICTURE_PAD: f64 = 16.0;
/// 🧮️ Bitmap pixels drawn as rectangles before a tile falls back to its average colour.
const PICTURE_MAX_PIXEL_RUNS: usize = 200_000;

/// 🎨️ Interns one named style per distinct paint.
#[derive(Default)]
struct Styles(Vec<DrawStyle>);

impl Styles {
    fn name(&mut self, fill: Option<SemioRgba>, stroke: Option<SemioRgba>, stroke_width: Option<f64>) -> Option<String> {
        if let Some(style) = self.0.iter().find(|style| style.fill == fill && style.stroke == stroke && style.stroke_width == stroke_width) {
            return Some(style.name.clone());
        }
        let name = format!("style-{}", self.0.len());
        self.0.push(DrawStyle { name: name.clone(), fill, stroke, stroke_width, opacity: None, paint: None });
        Some(name)
    }
}

fn rgba(color: &WfcColor) -> SemioRgba {
    SemioRgba { r: color.r.min(255) as f32 / 255.0, g: color.g.min(255) as f32 / 255.0, b: color.b.min(255) as f32 / 255.0, a: color.a.min(255) as f32 / 255.0 }
}

/// ▭️ A closed rectangle path.
fn rectangle(x: f64, y: f64, width: f64, height: f64, style: Option<String>) -> DrawNode {
    let at = |x: f64, y: f64| SemioPoint2 { x, y };
    DrawNode::Path { segments: vec![PathSegment::MoveTo { to: at(x, y) }, PathSegment::LineTo { to: at(x + width, y) }, PathSegment::LineTo { to: at(x + width, y + height) }, PathSegment::LineTo { to: at(x, y + height) }, PathSegment::Close], style }
}

/// 📍️ One cell's rectangle on the page.
#[derive(Clone, Copy)]
struct Box2 {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl Box2 {
    fn at(&self, point: &WfcPoint2) -> SemioPoint2 {
        SemioPoint2 { x: self.x + point.x * self.width, y: self.y + point.y * self.height }
    }
}

#[derive(Default)]
struct Losses {
    images: usize,
    bitmaps: usize,
    coarse: usize,
}

fn draw_media(media: &WfcTileMedia2d, into: Box2, styles: &mut Styles, nodes: &mut Vec<DrawNode>, runs: &mut usize, losses: &mut Losses) {
    match media {
        WfcTileMedia2d::Image { .. } => losses.images += 1,
        WfcTileMedia2d::Vector { paths } => {
            for path in paths {
                let segments = path
                    .segments
                    .iter()
                    .map(|segment| match segment {
                        WfcPathSegment::Close => PathSegment::Close,
                        WfcPathSegment::MoveTo { to } => PathSegment::MoveTo { to: into.at(to) },
                        WfcPathSegment::LineTo { to } => PathSegment::LineTo { to: into.at(to) },
                        WfcPathSegment::QuadTo { ctrl, to } => PathSegment::QuadTo { c: into.at(ctrl), to: into.at(to) },
                        WfcPathSegment::CubicTo { ctrl1, ctrl2, to } => PathSegment::CubicTo { c1: into.at(ctrl1), c2: into.at(ctrl2), to: into.at(to) },
                    })
                    .collect();
                let stroke = path.stroke.as_ref().map(rgba);
                let width = stroke.map(|_| path.stroke_width * (into.width + into.height) / 2.0);
                let style = styles.name(path.fill.as_ref().map(rgba), stroke, width);
                nodes.push(DrawNode::Path { segments, style });
            }
        }
        WfcTileMedia2d::Bitmap { width, height, palette, pixels } => {
            let (columns, rows) = (*width as usize, *height as usize);
            let Ok(bytes) = base64_codec::base64_standard_decode(pixels.as_bytes()) else {
                losses.bitmaps += 1;
                return;
            };
            if columns == 0 || rows == 0 || bytes.len() != columns * rows || bytes.iter().any(|&index| usize::from(index) >= palette.len()) {
                losses.bitmaps += 1;
                return;
            }
            let cell = (into.width / columns as f64, into.height / rows as f64);
            let mut found = Vec::new();
            for row in 0..rows {
                let line = &bytes[row * columns..(row + 1) * columns];
                let mut start = 0;
                while start < columns {
                    let end = (start + 1..columns).find(|&column| line[column] != line[start]).unwrap_or(columns);
                    found.push((start, row, end - start, &palette[usize::from(line[start])]));
                    start = end;
                }
            }
            if *runs + found.len() > PICTURE_MAX_PIXEL_RUNS {
                losses.coarse += 1;
                let average = |channel: fn(&WfcColor) -> u32| bytes.iter().map(|&index| u64::from(channel(&palette[usize::from(index)]))).sum::<u64>() / bytes.len() as u64;
                let color = WfcColor { r: average(|c| c.r) as u32, g: average(|c| c.g) as u32, b: average(|c| c.b) as u32, a: average(|c| c.a) as u32 };
                let style = styles.name(Some(rgba(&color)), None, None);
                nodes.push(rectangle(into.x, into.y, into.width, into.height, style));
                return;
            }
            *runs += found.len();
            for (column, row, length, color) in found {
                if color.a == 0 {
                    continue;
                }
                let style = styles.name(Some(rgba(color)), None, None);
                nodes.push(rectangle(into.x + column as f64 * cell.0, into.y + row as f64 * cell.1, length as f64 * cell.0, cell.1, style));
            }
        }
    }
}

/// 🖼️ The grid with `assignments` (cell to tile id) over the authored pins, and what the picture cannot hold. Masked cells stay empty.
pub fn picture(snapshot: &Grid2dSnapshot, assignments: &BTreeMap<(u32, u32), String>) -> Result<Noticed<SemioDrawingSnapshot>, String> {
    let (columns, rows) = (snapshot.width, snapshot.height);
    if columns == 0 || rows == 0 || columns > WFC_GRID2D_MAX_EXTENT || rows > WFC_GRID2D_MAX_EXTENT {
        return Err("the grid has no drawable extent / das Raster hat keine zeichenbare Ausdehnung".into());
    }
    let size = [snapshot.cell_width * f64::from(columns), snapshot.cell_height * f64::from(rows)];
    if !size.iter().all(|value| value.is_finite() && *value > 0.0) {
        return Err("the grid has no finite area / das Raster hat keine endliche Fläche".into());
    }
    let scale = PICTURE_EXTENT / size[0].max(size[1]);
    let tiles: BTreeMap<&str, &WfcTileMedia2d> = snapshot.tiles.iter().map(|tile| (tile.id.as_str(), &tile.media)).collect();
    let pins: BTreeMap<(u32, u32), &str> = snapshot.pinned.iter().map(|cell| ((cell.x, cell.y), cell.tile_id.as_str())).collect();
    let masked: BTreeSet<(u32, u32)> = snapshot.masked.iter().map(|cell| (cell.x, cell.y)).collect();
    let mut styles = Styles::default();
    let outline = styles.name(None, Some(SemioRgba { r: 0.62, g: 0.66, b: 0.72, a: 1.0 }), Some(1.0));
    let (mut nodes, mut runs, mut losses, mut unsolved) = (Vec::new(), 0, Losses::default(), 0usize);
    for y in 0..rows {
        for x in 0..columns {
            if masked.contains(&(x, y)) {
                continue;
            }
            let (left, top, width, height) = cell_rect(snapshot, x, y);
            let into = Box2 { x: left * scale + PICTURE_PAD, y: top * scale + PICTURE_PAD, width: width * scale, height: height * scale };
            let tile = pins.get(&(x, y)).copied().filter(|id| tiles.contains_key(id)).or_else(|| assignments.get(&(x, y)).map(String::as_str));
            match tile.and_then(|id| tiles.get(id)) {
                Some(media) => draw_media(media, into, &mut styles, &mut nodes, &mut runs, &mut losses),
                None => unsolved += 1,
            }
            nodes.push(rectangle(into.x, into.y, into.width, into.height, outline.clone()));
        }
    }
    let mut notices = Vec::new();
    let mut note = |code: &str, count: usize, en: String, de: String| {
        if count > 0 {
            notices.push(Notice::new(code, &[("count", count.to_string())], en, de));
        }
    };
    note("export.wfc.unsolved", unsolved, format!("{unsolved} unsolved cell(s) are drawn as outlines; solve the grid first"), format!("{unsolved} ungelöste Zelle(n) werden als Umriss gezeichnet; das Raster zuerst lösen"));
    note("export.wfc.image", losses.images, format!("{} composed image tile(s) are drawn as outlines", losses.images), format!("{} eingebundene Bildkachel(n) werden als Umriss gezeichnet", losses.images));
    note("export.wfc.bitmap", losses.bitmaps, format!("{} bitmap tile(s) with unreadable pixels are drawn as outlines", losses.bitmaps), format!("{} Bitmapkachel(n) mit unlesbaren Pixeln werden als Umriss gezeichnet", losses.bitmaps));
    note("export.wfc.coarse", losses.coarse, format!("{} bitmap tile(s) are drawn in their average colour to keep the file small", losses.coarse), format!("{} Bitmapkachel(n) werden in ihrer Mittelfarbe gezeichnet, damit die Datei klein bleibt", losses.coarse));
    let kept = snapshot.tiles.len() + snapshot.rules.len();
    note("export.wfc.problem", kept, "the picture holds no tile set, adjacency rules or weights; export JSON to keep the problem".into(), "das Bild enthält keinen Kachelsatz, keine Nachbarschaftsregeln oder Gewichte; als JSON exportieren, um das Problem zu behalten".into());
    let height = size[1] * scale + 2.0 * PICTURE_PAD;
    let width = size[0] * scale + 2.0 * PICTURE_PAD;
    let root = DrawNode::Group { transform: SemioTransform::identity(), children: nodes };
    let value = SemioDrawingSnapshot { canvas: DrawCanvas { width, height, background: None }, styles: styles.0, layers: vec![DrawLayer { id: "grid".into(), name: "grid".into(), visible: true, root }], ..SemioDrawingSnapshot::default() };
    Ok(Noticed { value, notices })
}
