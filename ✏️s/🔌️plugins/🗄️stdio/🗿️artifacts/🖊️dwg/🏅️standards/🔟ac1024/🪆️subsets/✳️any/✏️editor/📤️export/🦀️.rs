//! 📤️ The shown space as a PNG raster, a PDF page or a DXF drawing; PNG and PDF are painted from the same scene items as the canvas.
//! [PDF](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf) · [DXF](https://help.autodesk.com/view/OARX/2024/ENU/?guid=GUID-235B22E0-A567-4CF6-92D3-38A2306D73F3)

#[path = "🔤️outline/🦀️.rs"]
pub mod outline;
#[path = "🗂️dxf/🦀️.rs"]
mod drawing_exchange;

pub use drawing_exchange::dxf;

#[cfg(test)]
use semio_s_artifact_stdio_dwg_viewer::viewer;

use semio_s_artifact_stdio_dwg_scene::{DwgScene, DwgSceneItem, DwgSceneText, DwgSegment, DwgTextAlign};
use std::collections::HashMap;
use std::fmt::Write;
use std::task::Poll;

const CUBIC_STEPS: usize = 16;
const PNG_LONG_SIDE: f64 = 2048.0;
const PNG_SAMPLES: usize = 2;
const PDF_PAGE: [f64; 2] = [842.0, 595.0];
const PDF_MARGIN: f64 = 24.0;

/// 🧵️ The straight-line subpaths of `segments`, each with its closed flag.
pub fn flatten(segments: &[DwgSegment]) -> Vec<(Vec<[f64; 2]>, bool)> {
    let mut paths: Vec<(Vec<[f64; 2]>, bool)> = Vec::new();
    for segment in segments {
        match segment {
            DwgSegment::Move(to) => paths.push((vec![*to], false)),
            DwgSegment::Line(to) => match paths.last_mut() {
                Some((points, _)) => points.push(*to),
                None => paths.push((vec![*to], false)),
            },
            DwgSegment::Cubic(first, second, to) => {
                if let Some((points, _)) = paths.last_mut() {
                    let from = points[points.len() - 1];
                    for step in 1..=CUBIC_STEPS {
                        let t = step as f64 / CUBIC_STEPS as f64;
                        let u = 1.0 - t;
                        let at = |axis: usize| u * u * u * from[axis] + 3.0 * u * u * t * first[axis] + 3.0 * u * t * t * second[axis] + t * t * t * to[axis];
                        points.push([at(0), at(1)]);
                    }
                }
            }
            DwgSegment::Close => {
                if let Some((_, closed)) = paths.last_mut() { *closed = true; }
            }
        }
    }
    paths
}

fn content(text: &DwgSceneText) -> String {
    text.runs.iter().map(|run| run.text.as_str()).collect()
}

/// 📐️ Maps the em coordinates of a shaped line `advance` ems wide into the world.
fn place(text: &DwgSceneText, advance: f64) -> impl Fn([f64; 2]) -> [f64; 2] {
    let natural = advance * text.height;
    let factor = match text.fit_width {
        Some(width) if natural > 0.0 => width / natural,
        _ => text.width_factor.max(1e-3),
    };
    let shift = match text.align {
        DwgTextAlign::Left => 0.0,
        DwgTextAlign::Center => -natural * factor / 2.0,
        DwgTextAlign::Right => -natural * factor,
    };
    let (sin, cos) = text.rotation.sin_cos();
    let mirror = if text.mirrored { -1.0 } else { 1.0 };
    let along = [cos * factor * mirror, sin * factor * mirror];
    let slant = text.oblique.tan();
    let up = [-sin + slant * cos, cos + slant * sin];
    let start = [text.anchor[0] + shift * cos, text.anchor[1] + shift * sin];
    let height = text.height;
    move |[x, y]: [f64; 2]| [start[0] + (along[0] * x + up[0] * y) * height, start[1] + (along[1] * x + up[1] * y) * height]
}

/// ✒️ The world outlines of one scene text, shaped once per distinct string.
fn outlines(shaped: &mut HashMap<String, outline::Line>, text: &DwgSceneText) -> Result<Vec<DwgSegment>, String> {
    let value = content(text);
    if value.is_empty() || text.height <= 0.0 {
        return Ok(Vec::new());
    }
    let line = match shaped.entry(value) {
        std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
        std::collections::hash_map::Entry::Vacant(entry) => {
            let line = outline::shape(entry.key())?;
            entry.insert(line)
        }
    };
    let map = place(text, line.advance);
    Ok(line.segments.iter().map(|segment| match *segment {
        DwgSegment::Move(to) => DwgSegment::Move(map(to)),
        DwgSegment::Line(to) => DwgSegment::Line(map(to)),
        DwgSegment::Cubic(first, second, to) => DwgSegment::Cubic(map(first), map(second), map(to)),
        DwgSegment::Close => DwgSegment::Close,
    }).collect())
}

fn extent(scene: &DwgScene) -> [f64; 4] {
    scene.bounds().filter(|b| b.iter().all(|v| v.is_finite())).unwrap_or([0.0, 0.0, 1.0, 1.0])
}

/// 🗺️ Fits the drawing into a `width` × `height` page: the scale and the offset of the world origin.
fn fit(bounds: [f64; 4], size: [f64; 2], margin: f64) -> (f64, [f64; 2]) {
    let span = [(bounds[2] - bounds[0]).max(1e-9), (bounds[3] - bounds[1]).max(1e-9)];
    let scale = ((size[0] - 2.0 * margin) / span[0]).min((size[1] - 2.0 * margin) / span[1]);
    let offset = |axis: usize| (size[axis] - span[axis] * scale) / 2.0 - bounds[axis] * scale;
    (scale, [offset(0), offset(1)])
}

//#region 🔖️Png
struct Raster {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Raster {
    /// 🪣️ Fills `contours` by the even-odd rule, or by the non-zero rule glyph outlines are drawn for.
    fn fill(&mut self, contours: &[Vec<[f64; 2]>], color: [u8; 3], nonzero: bool) {
        let ys = contours.iter().flatten().map(|p| p[1]);
        let (low, high) = ys.fold((f64::MAX, f64::MIN), |(low, high), y| (low.min(y), high.max(y)));
        if low > high { return; }
        let first = (low - 0.5).ceil().max(0.0) as usize;
        let last = ((high - 0.5).floor() + 1.0).clamp(0.0, self.height as f64) as usize;
        for row in first..last {
            let y = row as f64 + 0.5;
            let mut crossings = Vec::new();
            for contour in contours {
                for (index, &a) in contour.iter().enumerate() {
                    let b = contour[(index + 1) % contour.len()];
                    if (a[1] <= y) != (b[1] <= y) { crossings.push((a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]), if a[1] <= y { 1 } else { -1 })); }
                }
            }
            crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut winding = 0i32;
            for pair in crossings.windows(2) {
                winding += pair[0].1;
                if !(if nonzero { winding != 0 } else { winding % 2 != 0 }) { continue; }
                let span = [pair[0].0, pair[1].0];
                let from = (span[0] - 0.5).ceil().max(0.0) as usize;
                let to = ((span[1] - 0.5).floor() + 1.0).clamp(0.0, self.width as f64) as usize;
                for column in from..to {
                    self.pixels[(row * self.width + column) * 3..][..3].copy_from_slice(&color);
                }
            }
        }
    }

    fn line(&mut self, a: [f64; 2], b: [f64; 2], width: f64, color: [u8; 3]) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = dx.hypot(dy);
        let half = width / 2.0;
        let (ux, uy) = if length > 0.0 { (dx / length * half, dy / length * half) } else { (half, 0.0) };
        self.fill(&[vec![[a[0] - ux - uy, a[1] - uy + ux], [b[0] + ux - uy, b[1] + uy + ux], [b[0] + ux + uy, b[1] + uy - ux], [a[0] - ux + uy, a[1] - uy - ux]]], color, false);
    }
}

/// ┄️ The drawn pieces of a polyline under an on/off `pattern`, which is solid when empty or finer than a pixel.
pub fn dashed(points: &[[f64; 2]], pattern: &[f64]) -> Vec<[[f64; 2]; 2]> {
    let solid = pattern.is_empty() || pattern.iter().map(|d| d.abs()).sum::<f64>() < 2.0;
    let mut pieces = Vec::new();
    let (mut index, mut left) = (0usize, pattern.first().map_or(0.0, |d| d.abs().max(0.5)));
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        if solid || length == 0.0 {
            pieces.push([a, b]);
            continue;
        }
        let mut walked = 0.0;
        while walked < length {
            let step = left.min(length - walked);
            let at = |d: f64| [a[0] + (b[0] - a[0]) * d / length, a[1] + (b[1] - a[1]) * d / length];
            if index % 2 == 0 { pieces.push([at(walked), at(walked + step)]); }
            walked += step;
            left -= step;
            if left <= 0.0 {
                index = (index + 1) % pattern.len();
                left = pattern[index].abs().max(0.5);
            }
        }
    }
    pieces
}

fn rgb(color: [f64; 4]) -> [u8; 3] {
    [0, 1, 2].map(|i| (color[i].clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// 🖼️ The raster an antialiased PNG is painted on, item by item.
struct PngPage {
    size: [f64; 2],
    scale: f64,
    offset: [f64; 2],
    raster: Raster,
}

impl PngPage {
    fn new(scene: &DwgScene) -> Self {
        let bounds = extent(scene);
        let span = [(bounds[2] - bounds[0]).max(1e-9), (bounds[3] - bounds[1]).max(1e-9)];
        let longest = span[0].max(span[1]);
        let size = [0, 1].map(|axis| (span[axis] / longest * PNG_LONG_SIDE).max(PNG_LONG_SIDE / 8.0).round());
        let samples = PNG_SAMPLES as f64;
        let canvas = [size[0] * samples, size[1] * samples];
        let (scale, offset) = fit(bounds, canvas, 16.0 * samples);
        Self { size, scale, offset, raster: Raster { width: canvas[0] as usize, height: canvas[1] as usize, pixels: vec![255; canvas[0] as usize * canvas[1] as usize * 3] } }
    }

    fn paint(&mut self, item: &DwgSceneItem, shaped: &mut HashMap<String, outline::Line>) -> Result<(), String> {
        let (scale, offset, height, samples) = (self.scale, self.offset, self.raster.height as f64, PNG_SAMPLES as f64);
        let map = |p: [f64; 2]| [p[0] * scale + offset[0], height - (p[1] * scale + offset[1])];
        let color = rgb(item.resolved_color(false));
        let paths: Vec<(Vec<[f64; 2]>, bool)> = flatten(&item.segments).into_iter().map(|(points, closed)| (points.into_iter().map(map).collect(), closed)).collect();
        if let Some(fill) = &item.fill {
            let contours: Vec<Vec<[f64; 2]>> = paths.iter().map(|(points, _)| points.clone()).collect();
            self.raster.fill(&contours, if fill.foreground { color } else { rgb(fill.color) }, false);
        }
        if item.stroke {
            let width = (item.width / 297.0 * PNG_LONG_SIDE).max(1.0) * samples;
            let pattern: Vec<f64> = item.dashes.iter().map(|d| d.abs() * scale).collect();
            for (points, closed) in &paths {
                let mut points = points.clone();
                if *closed { points.extend(points.first().copied()); }
                for [a, b] in dashed(&points, &pattern) { self.raster.line(a, b, width, color); }
            }
        }
        for text in &item.texts {
            let contours: Vec<Vec<[f64; 2]>> = flatten(&outlines(shaped, text)?).into_iter().map(|(points, _)| points.into_iter().map(map).collect()).collect();
            self.raster.fill(&contours, color, true);
        }
        Ok(())
    }

    fn encode(&self) -> Result<Vec<u8>, String> {
        let (width, height) = (self.size[0] as usize, self.size[1] as usize);
        let raster = &self.raster;
        let mut rgba = Vec::with_capacity(width * height * 4);
        for row in 0..height {
            for column in 0..width {
                for channel in 0..3 {
                    let sum: usize = (0..PNG_SAMPLES * PNG_SAMPLES).map(|sample| usize::from(raster.pixels[((row * PNG_SAMPLES + sample / PNG_SAMPLES) * raster.width + column * PNG_SAMPLES + sample % PNG_SAMPLES) * 3 + channel])).sum();
                    rgba.push((sum / (PNG_SAMPLES * PNG_SAMPLES)) as u8);
                }
                rgba.push(255);
            }
        }
        semio_framework_pixels::encode_png_rgba8(width as u32, height as u32, &rgba).map_err(|error| error.to_string())
    }
}

/// 🖼️ An antialiased PNG of the scene on white, its longer side [`PNG_LONG_SIDE`] pixels.
pub fn png(scene: &DwgScene) -> Result<Vec<u8>, String> {
    DwgExportJob::new(DwgExportKind::Png).finish(scene)
}
//#endregion 🔖️Png

//#region 🔖️Pdf
fn ink(color: [f64; 4]) -> String {
    format!("{:.3} {:.3} {:.3}", color[0], color[1], color[2])
}

/// 🔤️ The UTF-16BE hex string PDF text extractors read for a marked run of outlines.
fn actual_text(text: &str) -> String {
    let mut out = String::from("<FEFF");
    for unit in text.encode_utf16() { let _ = write!(out, "{unit:04X}"); }
    out.push('>');
    out
}

fn pdf_path(segments: &[DwgSegment], scale: f64, offset: [f64; 2]) -> String {
    let map = |p: [f64; 2]| format!("{:.3} {:.3}", p[0] * scale + offset[0], p[1] * scale + offset[1]);
    let mut path = String::new();
    for segment in segments {
        let _ = match segment {
            DwgSegment::Move(to) => writeln!(path, "{} m", map(*to)),
            DwgSegment::Line(to) => writeln!(path, "{} l", map(*to)),
            DwgSegment::Cubic(first, second, to) => writeln!(path, "{} {} {} c", map(*first), map(*second), map(*to)),
            DwgSegment::Close => writeln!(path, "h"),
        };
    }
    path
}

fn pdf_item(out: &mut String, item: &DwgSceneItem, scale: f64, offset: [f64; 2], shaped: &mut HashMap<String, outline::Line>) -> Result<(), String> {
    let color = item.resolved_color(false);
    out.push_str("q\n");
    if let Some(clip) = item.clip {
        let _ = writeln!(out, "{:.3} {:.3} {:.3} {:.3} re W n", clip[0] * scale + offset[0], clip[1] * scale + offset[1], (clip[2] - clip[0]) * scale, (clip[3] - clip[1]) * scale);
    }
    let path = pdf_path(&item.segments, scale, offset);
    if !path.is_empty() {
        if let Some(fill) = &item.fill {
            let _ = write!(out, "{} rg\n{path}f*\n", ink(if fill.foreground { color } else { fill.color }));
        }
        if item.stroke {
            let width = (item.width * 72.0 / 25.4).max(0.25);
            let dashes: Vec<String> = item.dashes.iter().map(|d| format!("{:.3}", (d.abs() * scale).max(0.5))).collect();
            let _ = write!(out, "{} RG {width:.3} w [{}] 0 d\n{path}S\n", ink(color), dashes.join(" "));
        }
    }
    for text in &item.texts {
        let path = pdf_path(&outlines(shaped, text)?, scale, offset);
        if path.is_empty() { continue; }
        let _ = write!(out, "/Span << /ActualText {} >> BDC\n{} rg\n{path}f\nEMC\n", actual_text(&content(text)), ink(color));
    }
    out.push_str("Q\n");
    Ok(())
}

/// 📄️ Wraps the page content `stream` into a one-page PDF file.
fn pdf_file(stream: &str) -> Vec<u8> {
    let objects: [Vec<u8>; 4] = [
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents 4 0 R /Resources << >> >>", PDF_PAGE[0], PDF_PAGE[1]).into_bytes(),
        format!("<< /Length {} >>\nstream\n{stream}\nendstream", stream.len()).into_bytes(),
    ];
    let mut out = b"%PDF-1.5\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let table = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes());
    for offset in offsets { out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes()); }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n", objects.len() + 1).as_bytes());
    out
}

/// 📄️ One A4 landscape vector page of the scene; text is glyph outlines marked with its characters.
pub fn pdf(scene: &DwgScene) -> Result<Vec<u8>, String> {
    DwgExportJob::new(DwgExportKind::Pdf).finish(scene)
}
//#endregion 🔖️Pdf

//#region 🔖️Job
/// 🗃️ The raster formats that are painted item by item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgExportKind {
    Png,
    Pdf,
}

impl DwgExportKind {
    /// 🪪️ The format a command of the editor writes in slices.
    pub fn of(action: &str) -> Option<Self> {
        match action {
            "export-png" => Some(Self::Png),
            "export-pdf" => Some(Self::Pdf),
            _ => None,
        }
    }
}

/// ⏳️ A cooperative export: step it in slices, show progress, drop it to cancel. Every step must see the same scene.
pub struct DwgExportJob {
    kind: DwgExportKind,
    next: usize,
    shaped: HashMap<String, outline::Line>,
    page: Option<PngPage>,
    stream: String,
}

impl DwgExportJob {
    pub fn new(kind: DwgExportKind) -> Self {
        Self { kind, next: 0, shaped: HashMap::new(), page: None, stream: String::from("1 J 1 j\n") }
    }

    /// 📊️ Items painted and items to paint.
    pub fn progress(&self, scene: &DwgScene) -> (usize, usize) {
        (self.next, scene.items().len())
    }

    /// 👣️ Paints up to `items` more items; the call after the last one encodes the file.
    pub fn step(&mut self, scene: &DwgScene, items: usize) -> Poll<Result<Vec<u8>, String>> {
        if self.kind == DwgExportKind::Png && self.page.is_none() { self.page = Some(PngPage::new(scene)); }
        let all = scene.items();
        if self.next < all.len() {
            let end = all.len().min(self.next.saturating_add(items.max(1)));
            let (scale, offset) = fit(extent(scene), PDF_PAGE, PDF_MARGIN);
            for item in &all[self.next..end] {
                let painted = match &mut self.page {
                    Some(page) => page.paint(item, &mut self.shaped),
                    None => pdf_item(&mut self.stream, item, scale, offset, &mut self.shaped),
                };
                if let Err(fault) = painted { return Poll::Ready(Err(fault)); }
            }
            self.next = end;
            return Poll::Pending;
        }
        Poll::Ready(match &self.page {
            Some(page) => page.encode(),
            None => Ok(pdf_file(&self.stream)),
        })
    }

    fn finish(mut self, scene: &DwgScene) -> Result<Vec<u8>, String> {
        loop {
            if let Poll::Ready(file) = self.step(scene, usize::MAX) { return file; }
        }
    }
}
//#endregion 🔖️Job

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
