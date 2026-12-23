//! 📐️ One page of a vector PDF as a flat line drawing to trace over: polylines per optional-content layer, in PDF user space of the page as it is shown (origin at the lower
//! left corner of the crop box, rotation applied, y upwards).
//!
//! Every painted path is kept, stroked or filled; clipping paths, text, shadings and images are not. Curves are split into straight segments. A page without any vector
//! path is refused: a scanned page is a picture, not a drawing.
//!
//! @see https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf — PDF 1.7, 8.5 path construction and painting.

use crate::standards::v1_7::subsets::base::schema::snapshot::*;
use std::collections::BTreeMap;

/// 📏️ The most straight segments a drawing keeps; what follows is dropped and reported by [`PdfDrawing::truncated`].
pub const MAX_SEGMENTS: usize = 500_000;
/// 📏️ The straight segments one Bézier curve is split into.
pub const CURVE_STEPS: usize = 16;
/// 📏️ The deepest nesting of form objects that is expanded.
pub const FORM_DEPTH: usize = 8;
/// 📏️ The metres of one default user space unit on paper.
pub const UNIT_METRES: f64 = 0.0254 / 72.0;

/// 〰️ One open or closed chain of points.
#[derive(Clone, Debug, PartialEq)]
pub struct PdfPath {
    pub closed: bool,
    pub points: Vec<[f64; 2]>,
}

/// 📐️ What one page draws.
#[derive(Debug, Default, PartialEq)]
pub struct PdfDrawing {
    /// 📏️ The metres of paper per unit; the drawing scale (1:100 and the like) is not in the file and is calibrated by the person.
    pub unit_metres: f64,
    pub layers: BTreeMap<String, Vec<PdfPath>>,
    pub segments: usize,
    pub images: usize,
    pub truncated: bool,
}

/// 🧮️ `inner` applied first, then `outer`.
fn concat(outer: PdfMatrix, inner: PdfMatrix) -> PdfMatrix {
    let [a, b, c, d, e, f] = outer;
    let [p, q, r, s, t, u] = inner;
    [a * p + c * q, b * p + d * q, a * r + c * s, b * r + d * s, a * t + c * u + e, b * t + d * u + f]
}

fn apply([a, b, c, d, e, f]: PdfMatrix, [x, y]: [f64; 2]) -> [f64; 2] {
    [a * x + c * y + e, b * x + d * y + f]
}

/// 🧭️ The placement of user space onto the page as it is shown.
fn shown(page: &PdfPage) -> PdfMatrix {
    let [x0, y0, x1, y1] = page.crop_box.unwrap_or(page.media_box);
    let (left, bottom, right, top) = (x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1));
    let unit = page.user_unit.filter(|unit| *unit > 0.0).unwrap_or(1.0);
    let turned = match page.rotate.rem_euclid(360) {
        90 => [0.0, -1.0, 1.0, 0.0, -bottom, right],
        180 => [-1.0, 0.0, 0.0, -1.0, right, top],
        270 => [0.0, 1.0, -1.0, 0.0, top, -left],
        _ => [1.0, 0.0, 0.0, 1.0, -left, -bottom],
    };
    concat([unit, 0.0, 0.0, unit, 0.0, 0.0], turned)
}

/// 🖌️ The path under construction, already placed on the page.
#[derive(Default)]
struct Pending {
    paths: Vec<PdfPath>,
    open: Vec<[f64; 2]>,
    start: [f64; 2],
    current: [f64; 2],
}

impl Pending {
    fn end(&mut self, closed: bool) {
        let points = std::mem::take(&mut self.open);
        if points.len() > 1 {
            self.paths.push(PdfPath { closed, points });
        }
    }

    fn move_to(&mut self, ctm: PdfMatrix, to: [f64; 2]) {
        self.end(false);
        self.start = to;
        self.current = to;
        self.open.push(apply(ctm, to));
    }

    fn line_to(&mut self, ctm: PdfMatrix, to: [f64; 2]) {
        if self.open.is_empty() {
            self.open.push(apply(ctm, self.current));
        }
        self.current = to;
        self.open.push(apply(ctm, to));
    }

    fn curve(&mut self, ctm: PdfMatrix, first: [f64; 2], second: [f64; 2], to: [f64; 2]) {
        let from = self.current;
        for step in 1..=CURVE_STEPS {
            let t = step as f64 / CURVE_STEPS as f64;
            let s = 1.0 - t;
            let at = |axis: usize| s * s * s * from[axis] + 3.0 * s * s * t * first[axis] + 3.0 * s * t * t * second[axis] + t * t * t * to[axis];
            self.line_to(ctm, [at(0), at(1)]);
        }
        self.current = to;
    }

    fn close(&mut self) {
        if self.open.len() > 2 && self.open.first() == self.open.last() {
            self.open.pop();
        }
        self.end(true);
        self.current = self.start;
    }
}

struct Walk<'a> {
    snapshot: &'a PdfSnapshot,
    drawing: PdfDrawing,
}

impl Walk<'_> {
    /// 🗂️ The name of the optional content group a property list or a form refers to.
    fn layer_name(&self, id: &str) -> String {
        let group = self.snapshot.properties.iter().find(|list| list.name == id).and_then(|list| list.entries.iter().find(|entry| entry.key == "OCG")).and_then(|entry| entry.value.as_name()).unwrap_or(id);
        self.snapshot.optional_content.iter().flat_map(|content| &content.groups).find(|candidate| candidate.id == group).map_or_else(|| group.to_string(), |candidate| candidate.name.clone())
    }

    fn paint(&mut self, pending: &mut Pending, layer: &str) {
        pending.end(false);
        for path in pending.paths.drain(..) {
            let segments = path.points.len() - 1 + usize::from(path.closed);
            if self.drawing.segments + segments > MAX_SEGMENTS {
                self.drawing.truncated = true;
                continue;
            }
            self.drawing.segments += segments;
            self.drawing.layers.entry(layer.to_string()).or_default().push(path);
        }
    }

    fn run<'o>(&mut self, ops: impl Iterator<Item = &'o PdfOp>, mut ctm: PdfMatrix, layer: &str, depth: usize) {
        let mut saved = Vec::new();
        let mut marked: Vec<Option<String>> = Vec::new();
        let mut pending = Pending::default();
        for op in ops {
            if self.drawing.truncated {
                return;
            }
            let on = marked.iter().rev().find_map(|entry| entry.as_deref()).unwrap_or(layer);
            match op {
                PdfOp::Save => saved.push(ctm),
                PdfOp::Restore => ctm = saved.pop().unwrap_or(ctm),
                PdfOp::Transform { matrix } => ctm = concat(ctm, *matrix),
                PdfOp::MoveTo { x, y } => pending.move_to(ctm, [*x, *y]),
                PdfOp::LineTo { x, y } => pending.line_to(ctm, [*x, *y]),
                PdfOp::CurveTo { x1, y1, x2, y2, x3, y3 } => pending.curve(ctm, [*x1, *y1], [*x2, *y2], [*x3, *y3]),
                PdfOp::CurveToInitial { x2, y2, x3, y3 } => pending.curve(ctm, pending.current, [*x2, *y2], [*x3, *y3]),
                PdfOp::CurveToFinal { x1, y1, x3, y3 } => pending.curve(ctm, [*x1, *y1], [*x3, *y3], [*x3, *y3]),
                PdfOp::ClosePath => pending.close(),
                PdfOp::Rectangle { x, y, width, height } => {
                    pending.move_to(ctm, [*x, *y]);
                    pending.line_to(ctm, [x + width, *y]);
                    pending.line_to(ctm, [x + width, y + height]);
                    pending.line_to(ctm, [*x, y + height]);
                    pending.close();
                }
                PdfOp::CloseStroke | PdfOp::CloseFillStroke | PdfOp::CloseFillStrokeEvenOdd => {
                    pending.close();
                    self.paint(&mut pending, on);
                }
                PdfOp::Stroke | PdfOp::Fill | PdfOp::FillEvenOdd | PdfOp::FillStroke | PdfOp::FillStrokeEvenOdd => self.paint(&mut pending, on),
                PdfOp::EndPath => pending = Pending::default(),
                PdfOp::BeginMarkedContent { .. } => marked.push(None),
                PdfOp::BeginMarkedContentWithProperties { tag, properties } => marked.push(match properties {
                    PdfPropertyList::Named { name } if tag == "OC" => Some(self.layer_name(name)),
                    _ => None,
                }),
                PdfOp::EndMarkedContent => {
                    marked.pop();
                }
                PdfOp::InlineImage { .. } => self.drawing.images += 1,
                PdfOp::PaintXObject { name } => {
                    let snapshot = self.snapshot;
                    if let Some(form) = snapshot.forms.iter().find(|form| form.id == *name) {
                        if depth < FORM_DEPTH {
                            let inner = form.optional_content.as_deref().map_or_else(|| on.to_string(), |id| self.layer_name(id));
                            self.run(form.content.iter(), concat(ctm, form.matrix), &inner, depth + 1);
                        }
                    } else {
                        self.drawing.images += 1;
                    }
                }
                _ => {}
            }
        }
    }
}

/// 📐️ The drawing of page `index` (from 0).
pub fn pdf_drawing(snapshot: &PdfSnapshot, index: usize) -> Result<PdfDrawing, String> {
    let page = snapshot.pages.iter().nth(index).ok_or_else(|| format!("pdf: there is no page {}; the file has {}", index + 1, snapshot.pages.len()))?;
    let mut walk = Walk { snapshot, drawing: PdfDrawing { unit_metres: UNIT_METRES, ..PdfDrawing::default() } };
    walk.run(page.content.iter(), shown(page), "0", 0);
    match (walk.drawing.segments, walk.drawing.images) {
        (0, 0) => Err("this page has no vector lines".to_string()),
        (0, _) => Err("this page is a scanned picture without vector lines: import it as an image instead".to_string()),
        _ => Ok(walk.drawing),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
