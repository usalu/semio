//! ✂️ Clipping of bulged view paths against the rectangle a viewport shows, in view metres: R12 model space has no viewport clip, so the linework itself is cut. Arcs stay arcs, with the bulge of the part that is inside.
//! 📎 https://help.autodesk.com/view/OARX/2023/ENU/?guid=GUID-ABF6B778-BE20-4B49-9B58-A94E64CEFFF3

use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanBounds, PlanVertex};
use std::f64::consts::{PI, TAU};

const EPSILON: f64 = 1e-9;

/// 〰️ One part of a path that is inside the window.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub closed: bool,
    pub vertices: Vec<PlanVertex>,
}

/// 📍️ Whether a point lies in the window, its edges included.
pub fn inside(bounds: &PlanBounds, x: f64, y: f64) -> bool {
    x >= bounds.min_x - EPSILON && x <= bounds.max_x + EPSILON && y >= bounds.min_y - EPSILON && y <= bounds.max_y + EPSILON
}

/// 🌀️ One segment as a function of `t` in `0..=1`: a straight line or a circular arc of signed sweep.
#[derive(Clone, Copy)]
enum Segment {
    Line { from: (f64, f64), to: (f64, f64) },
    Arc { center: (f64, f64), radius: f64, start: f64, sweep: f64 },
}

impl Segment {
    fn new(from: PlanVertex, to: PlanVertex) -> Self {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        if from.bulge.abs() <= EPSILON || dx.hypot(dy) <= EPSILON {
            return Self::Line { from: (from.x, from.y), to: (to.x, to.y) };
        }
        let k = (1.0 - from.bulge * from.bulge) / (4.0 * from.bulge);
        let center = ((from.x + to.x) / 2.0 - dy * k, (from.y + to.y) / 2.0 + dx * k);
        let radius = (from.x - center.0).hypot(from.y - center.1);
        Self::Arc { center, radius, start: (from.y - center.1).atan2(from.x - center.0), sweep: 4.0 * from.bulge.atan() }
    }

    fn point(&self, t: f64) -> (f64, f64) {
        match *self {
            Self::Line { from, to } => (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t),
            Self::Arc { center, radius, start, sweep } => (center.0 + radius * (start + sweep * t).cos(), center.1 + radius * (start + sweep * t).sin()),
        }
    }

    fn bulge(&self, span: f64) -> f64 {
        match *self {
            Self::Line { .. } => 0.0,
            Self::Arc { sweep, .. } => (sweep * span / 4.0).tan(),
        }
    }

    /// ✂️ The parameters strictly inside the segment at which it meets an edge line of the window.
    fn cuts(&self, bounds: &PlanBounds) -> Vec<f64> {
        let mut found = Vec::new();
        match *self {
            Self::Line { from, to } => {
                for (edge, a, b) in [(bounds.min_x, from.0, to.0), (bounds.max_x, from.0, to.0), (bounds.min_y, from.1, to.1), (bounds.max_y, from.1, to.1)] {
                    if (b - a).abs() > EPSILON {
                        found.push((edge - a) / (b - a));
                    }
                }
            }
            Self::Arc { center, radius, start, sweep } => {
                let mut angles = Vec::new();
                for edge in [bounds.min_x, bounds.max_x] {
                    let cosine = (edge - center.0) / radius;
                    if cosine.abs() <= 1.0 {
                        angles.extend([cosine.acos(), -cosine.acos()]);
                    }
                }
                for edge in [bounds.min_y, bounds.max_y] {
                    let sine = (edge - center.1) / radius;
                    if sine.abs() <= 1.0 {
                        angles.extend([sine.asin(), PI - sine.asin()]);
                    }
                }
                found.extend(angles.into_iter().map(|angle| ((angle - start) * sweep.signum()).rem_euclid(TAU) / sweep.abs()));
            }
        }
        found.retain(|t| *t > EPSILON && *t < 1.0 - EPSILON);
        found.sort_by(f64::total_cmp);
        found
    }

    /// ✂️ The parameter intervals of the segment that lie in the window.
    fn visible(&self, bounds: &PlanBounds) -> Vec<(f64, f64)> {
        let mut stops = vec![0.0];
        stops.extend(self.cuts(bounds));
        stops.push(1.0);
        let mut out: Vec<(f64, f64)> = Vec::new();
        for pair in stops.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (x, y) = self.point((a + b) / 2.0);
            if b - a <= EPSILON || !inside(bounds, x, y) {
                continue;
            }
            match out.last_mut() {
                Some(last) if a - last.1 <= EPSILON => last.1 = b,
                _ => out.push((a, b)),
            }
        }
        out
    }
}

/// ✂️ The parts of a path that lie in the window: a path wholly inside is kept as it is, a cut ring becomes open pieces (joined across its first vertex), a path outside gives nothing.
pub fn clip_path(vertices: &[PlanVertex], closed: bool, bounds: &PlanBounds) -> Vec<Piece> {
    if vertices.len() < 2 {
        return Vec::new();
    }
    let count = if closed { vertices.len() } else { vertices.len() - 1 };
    let mut runs: Vec<Vec<PlanVertex>> = Vec::new();
    let (mut whole, mut open, mut starts_at_first, mut ends_at_last) = (true, false, false, false);
    for index in 0..count {
        let segment = Segment::new(vertices[index], vertices[(index + 1) % vertices.len()]);
        let spans = segment.visible(bounds);
        let full = matches!(spans.as_slice(), [(a, b)] if *a <= EPSILON && *b >= 1.0 - EPSILON);
        whole &= full;
        if spans.is_empty() {
            open = false;
        }
        for (a, b) in spans {
            let ((from_x, from_y), (to_x, to_y)) = (segment.point(a), segment.point(b));
            let end = PlanVertex { x: to_x, y: to_y, bulge: 0.0 };
            match runs.last_mut().filter(|_| open && a <= EPSILON) {
                Some(run) => {
                    if let Some(last) = run.last_mut() {
                        last.bulge = segment.bulge(b - a);
                    }
                    run.push(end);
                }
                None => {
                    starts_at_first |= index == 0 && a <= EPSILON;
                    runs.push(vec![PlanVertex { x: from_x, y: from_y, bulge: segment.bulge(b - a) }, end]);
                }
            }
            open = b >= 1.0 - EPSILON;
        }
        if index + 1 == count {
            ends_at_last = open;
        }
    }
    if whole {
        return vec![Piece { closed, vertices: vertices.to_vec() }];
    }
    if closed && starts_at_first && ends_at_last && runs.len() > 1 {
        if let Some(mut tail) = runs.pop() {
            tail.pop();
            tail.extend(runs[0].drain(..));
            runs[0] = tail;
        }
    }
    runs.into_iter().map(|vertices| Piece { closed: false, vertices }).collect()
}
