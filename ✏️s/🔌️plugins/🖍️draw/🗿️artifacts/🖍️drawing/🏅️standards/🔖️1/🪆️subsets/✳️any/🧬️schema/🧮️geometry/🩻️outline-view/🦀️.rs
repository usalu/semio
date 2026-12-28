//! 🩻️ The outline view of the canvas: every visible layer as a hairline of constant screen width, and picking by the
//! distance to that line only. Paint, opacity, effects and masks are not read. Twin of `🟦️.ts`.

use semio_s_artifact_draw_drawing_model::PathSegment;

use crate::picking::PathHitCursor;

/// 🪡️ The hairline width in screen pixels, at every zoom.
pub const OUTLINE_WIDTH_PX: f64 = 1.0;

/// 🖼️ What the outline reads of one painted scene node; text arrives as its glyph contours.
#[derive(Clone, Copy, Debug)]
pub struct OutlineSource<'a> {
    pub id: &'a str,
    pub transform: [f64; 6],
    pub segments: &'a [PathSegment],
    pub image: Option<[f64; 2]>,
    pub visible: bool,
}

/// ✏️ One hairline: no fill, normal blending, full opacity, stroke [`OUTLINE_WIDTH_PX`] in screen space.
#[derive(Clone, Debug, PartialEq)]
pub struct OutlineNode {
    pub id: String,
    pub transform: [f64; 6],
    pub segments: Vec<PathSegment>,
}

/// 🗺️ An image of `[width, height]` as its box with both diagonals.
pub fn image_outline([width, height]: [f64; 2]) -> Vec<PathSegment> {
    vec![
        PathSegment::Move { to: [0.0, 0.0] },
        PathSegment::Line { to: [width, 0.0] },
        PathSegment::Line { to: [width, height] },
        PathSegment::Line { to: [0.0, height] },
        PathSegment::Close,
        PathSegment::Move { to: [0.0, 0.0] },
        PathSegment::Line { to: [width, height] },
        PathSegment::Move { to: [width, 0.0] },
        PathSegment::Line { to: [0.0, height] },
    ]
}

/// 🦴️ The outline of one node, `None` for a hidden or empty one.
pub fn outline_node(source: &OutlineSource<'_>) -> Option<OutlineNode> {
    if !source.visible {
        return None;
    }
    let segments = source.image.map_or_else(|| source.segments.to_vec(), image_outline);
    (!segments.is_empty()).then(|| OutlineNode { id: source.id.to_string(), transform: source.transform, segments })
}

/// 🎯️ The topmost outline whose line passes within `tolerance` world units of `point`, as a resumable job over nodes in
/// paint order. Dropping it cancels it.
#[derive(Clone, Debug)]
pub struct OutlinePick {
    point: [f64; 2],
    tolerance: f64,
    remaining: usize,
    cursor: Option<PathHitCursor>,
    found: Option<usize>,
}

impl OutlinePick {
    pub fn new(point: [f64; 2], tolerance: f64, nodes: usize) -> Self {
        Self { point, tolerance, remaining: nodes, cursor: None, found: None }
    }

    /// ⏭️ At most `maximum` flattening steps over the same `nodes`; `true` once the answer is known.
    pub fn advance(&mut self, nodes: &[OutlineNode], maximum: usize) -> bool {
        for _ in 0..maximum.max(1) {
            if self.found.is_some() || self.remaining == 0 {
                break;
            }
            let Some(node) = nodes.get(self.remaining - 1) else {
                self.remaining -= 1;
                continue;
            };
            let (point, tolerance) = (self.point, self.tolerance);
            let cursor = self.cursor.get_or_insert_with(|| PathHitCursor::new(point, node.transform, tolerance, (tolerance / 16.0).max(1e-6)));
            if cursor.step(&node.segments) {
                if cursor.contains(false, true, false) {
                    self.found = Some(self.remaining - 1);
                } else {
                    self.remaining -= 1;
                }
                self.cursor = None;
            }
        }
        self.found.is_some() || self.remaining == 0
    }

    /// 📊️ Nodes not yet ruled out.
    pub fn remaining(&self) -> usize {
        self.remaining
    }

    /// 🏁️ The index of the hit node.
    pub fn found(&self) -> Option<usize> {
        self.found
    }
}

/// 📏️ Straight pieces a curve is cut into for a region test.
const OUTLINE_CURVE_PIECES: u32 = 32;

/// 🔎️ Whether the line of one layer is hit: within `tolerance` of a point, or touching or lying inside a polygon (the
/// rectangle and lasso selections of the outline view). One segment or flattening step per [`Self::advance`].
#[derive(Clone, Debug)]
pub struct OutlineProbe {
    polygon: Vec<[f64; 2]>,
    cursor: Option<PathHitCursor>,
    next: usize,
    current: [f64; 2],
    start: [f64; 2],
}

impl OutlineProbe {
    pub fn point(point: [f64; 2], tolerance: f64, transform: [f64; 6]) -> Self {
        Self { polygon: Vec::new(), cursor: Some(PathHitCursor::new(point, transform, tolerance, (tolerance / 16.0).max(1e-6))), next: 0, current: [0.0; 2], start: [0.0; 2] }
    }

    pub fn polygon(polygon: Vec<[f64; 2]>) -> Self {
        Self { polygon, cursor: None, next: 0, current: [0.0; 2], start: [0.0; 2] }
    }

    /// ⏭️ `None` while undecided. `transform` and `segments` are those of the same layer on every call.
    pub fn advance(&mut self, transform: [f64; 6], segments: &[PathSegment]) -> Option<bool> {
        if let Some(cursor) = self.cursor.as_mut() {
            return cursor.step(segments).then(|| cursor.contains(false, true, false));
        }
        let Some(segment) = segments.get(self.next) else { return Some(false) };
        self.next += 1;
        let from = self.current;
        let hit = match *segment {
            PathSegment::Move { to } => {
                (self.current, self.start) = (to, to);
                false
            }
            PathSegment::Line { to } => self.piece(transform, from, to),
            PathSegment::Close => {
                let to = self.start;
                self.piece(transform, from, to)
            }
            PathSegment::Quad { ctrl, to } => self.curve(transform, |t| {
                let u = 1.0 - t;
                [0, 1].map(|axis| u * u * from[axis] + 2.0 * u * t * ctrl[axis] + t * t * to[axis])
            }),
            PathSegment::Cubic { ctrl1, ctrl2, to } => self.curve(transform, |t| {
                let u = 1.0 - t;
                [0, 1].map(|axis| u * u * u * from[axis] + 3.0 * u * u * t * ctrl1[axis] + 3.0 * u * t * t * ctrl2[axis] + t * t * t * to[axis])
            }),
            PathSegment::Arc { rx, ry, rotation, large_arc, sweep, to } => match crate::arc_geometry(from, [rx.abs(), ry.abs()], rotation, large_arc, sweep, to) {
                Some(arc) => {
                    let (sin, cos) = arc.rotation.sin_cos();
                    self.curve(transform, |t| {
                        let (y, x) = (arc.start + arc.sweep * t).sin_cos();
                        let (x, y) = (arc.radii[0] * x, arc.radii[1] * y);
                        [arc.center[0] + cos * x - sin * y, arc.center[1] + sin * x + cos * y]
                    })
                }
                None => self.piece(transform, from, to),
            },
        };
        hit.then_some(true)
    }

    fn curve(&mut self, transform: [f64; 6], at: impl Fn(f64) -> [f64; 2]) -> bool {
        (1..=OUTLINE_CURVE_PIECES).any(|index| {
            let from = self.current;
            self.piece(transform, from, at(f64::from(index) / f64::from(OUTLINE_CURVE_PIECES)))
        })
    }

    fn piece(&mut self, [a, b, c, d, e, f]: [f64; 6], from: [f64; 2], to: [f64; 2]) -> bool {
        self.current = to;
        let world = |[x, y]: [f64; 2]| [a * x + c * y + e, b * x + d * y + f];
        segment_touches(&self.polygon, world(from), world(to))
    }
}

fn segment_touches(polygon: &[[f64; 2]], from: [f64; 2], to: [f64; 2]) -> bool {
    let side = |a: [f64; 2], b: [f64; 2], p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let mut inside = false;
    for (index, &a) in polygon.iter().enumerate() {
        let b = polygon[(index + 1) % polygon.len()];
        if side(a, b, from) * side(a, b, to) < 0.0 && side(from, to, a) * side(from, to, b) < 0.0 {
            return true;
        }
        if (a[1] > from[1]) != (b[1] > from[1]) && from[0] < a[0] + (b[0] - a[0]) * (from[1] - a[1]) / (b[1] - a[1]) {
            inside = !inside;
        }
    }
    inside
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
