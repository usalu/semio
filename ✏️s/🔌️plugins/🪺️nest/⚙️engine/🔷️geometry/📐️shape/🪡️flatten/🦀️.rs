//! 🪡️ Resumable, tolerance-aware contour subdivision.

use crate::problem::{Contour, Edge, Point};
use semio_s_plugin_nest_foundation::trig;

const MAX_EDGE_STEPS: usize = 256;
const PAGE_POINTS: usize = 128;

/// 🧵️ Stable indexed contour edges supplied without materializing an engine contour.
/// Each lookup must take bounded work, return the same edge throughout a run, and return `None` only after the final edge.
pub trait ContourSource {
    /// 📍️ First point of the contour.
    fn start(&self) -> Point;
    /// ➡️ One edge by index, or `None` after the final edge.
    fn edge(&self, index: usize) -> Option<Edge>;
}

impl ContourSource for &Contour {
    fn start(&self) -> Point { self.start }
    fn edge(&self, index: usize) -> Option<Edge> { self.edges.get(index).copied() }
}

/// 🚦️ State of a contour flattening cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlattenStatus { Pending, Complete, Refused }

#[derive(Clone, Copy)]
struct Sample { edge: Edge, from: Point, count: usize, next: usize, radial: Point, sweep: f64 }

/// 🪡️ A contour source subdivided one edge or sample at a time.
pub struct FlattenCursor<S: ContourSource> {
    source: S,
    start: Point,
    tolerance: f64,
    checked: bool,
    epsilon: f64,
    edge: usize,
    from: Point,
    sample: Option<Sample>,
    pages: Vec<Vec<Point>>,
    points: usize,
    curved: bool,
    trimming: bool,
    status: FlattenStatus,
}

impl<S: ContourSource> FlattenCursor<S> {
    fn new(source: S, tolerance: f64, checked: bool) -> Self {
        let start = source.start();
        let mut page = Vec::with_capacity(PAGE_POINTS);
        page.push(start);
        Self { source, start, tolerance, checked, epsilon: if checked { 0.0 } else { 1e-9 }, edge: 0, from: start, sample: None, pages: vec![page], points: 1, curved: false, trimming: false, status: FlattenStatus::Pending }
    }

    /// 🖼️ Uses the existing bounded display approximation for each edge.
    pub fn display(source: S, tolerance: f64) -> Self { Self::new(source, tolerance.max(1e-4), false) }

    /// 📐️ Refuses solver edges whose requested tolerance exceeds the subdivision budget.
    pub fn checked(source: S, tolerance: f64) -> Self { Self::new(source, tolerance, true) }

    /// 🚦️ The latest cursor state.
    pub fn status(&self) -> FlattenStatus { self.status }

    /// 📊️ Points currently retained, including any closing tail not yet trimmed.
    pub fn point_count(&self) -> usize { self.points }

    /// 📦️ Borrowed point pages; the final tail can be removed until completion.
    pub fn pages(&self) -> impl Iterator<Item = &[Point]> { self.pages.iter().map(Vec::as_slice) }

    /// 📍️ Reads a point without joining the pages.
    pub(crate) fn point(&self, index: usize) -> Point { self.pages[index / PAGE_POINTS][index % PAGE_POINTS] }

    /// 🌙️ Reports whether a boundary edge required curve tolerance.
    pub(crate) fn curved(&self) -> bool { self.curved }

    /// 🧹️ Retires one point page. A retired cursor cannot resume.
    pub(crate) fn retire_page(&mut self) -> bool {
        self.pages.pop().is_some()
    }

    fn steps(&self, estimate: f64) -> Option<usize> {
        if self.checked && (!estimate.is_finite() || estimate > MAX_EDGE_STEPS as f64) { return None; }
        Some((estimate.ceil() as usize).clamp(1, MAX_EDGE_STEPS))
    }

    fn last(&self) -> Point { *self.pages.last().and_then(|page| page.last()).expect("cursor retains its first point") }

    fn push(&mut self, point: Point) {
        let last = self.last();
        if !((last[0] - point[0]).abs() > self.epsilon || (last[1] - point[1]).abs() > self.epsilon) { return; }
        if self.pages.last().is_none_or(|page| page.len() == PAGE_POINTS) { self.pages.push(Vec::with_capacity(PAGE_POINTS)); }
        self.pages.last_mut().expect("point page").push(point);
        self.points += 1;
    }

    fn pop(&mut self) {
        self.pages.last_mut().expect("point page").pop();
        self.points -= 1;
        if self.pages.last().is_some_and(Vec::is_empty) { self.pages.pop(); }
    }

    fn complete_edge(&mut self, to: Point) {
        self.push(to);
        self.from = to;
        self.edge += 1;
        self.sample = None;
    }

    fn prepare_edge(&mut self, edge: Edge) {
        let from = self.from;
        let mut radial = [0.0; 2];
        let mut sweep = 0.0;
        let count = match edge {
            Edge::Line { to } => { self.complete_edge(to); return; }
            Edge::Arc { to, bulge } => {
                let chord = [to[0] - from[0], to[1] - from[1]];
                let length = (chord[0] * chord[0] + chord[1] * chord[1]).sqrt();
                if !(bulge != 0.0 && length != 0.0 && (self.checked || (bulge.abs() >= 1e-9 && length >= 1e-12))) { self.complete_edge(to); return; }
                self.curved = true;
                if !(bulge.abs() >= 1e-9 || length * (bulge.abs() * 0.5) > self.tolerance) { self.complete_edge(to); return; }
                let radius = length * (1.0 + bulge * bulge) / (4.0 * bulge.abs());
                let rise = (1.0 - bulge * bulge) / (4.0 * bulge);
                radial = [-chord[0] * 0.5 + chord[1] * rise, -chord[1] * 0.5 - chord[0] * rise];
                sweep = 4.0 * trig::atan2(bulge, 1.0);
                let step = 2.0 * (2.0 * self.tolerance.min(radius) / radius).sqrt();
                self.steps((sweep.abs() / step).max(sweep.abs() * 4.0 / std::f64::consts::PI))
            }
            Edge::Quadratic { control, to } => {
                self.curved = true;
                let dd = ((from[0] - 2.0 * control[0] + to[0]).powi(2) + (from[1] - 2.0 * control[1] + to[1]).powi(2)).sqrt();
                self.steps((dd / (4.0 * self.tolerance)).sqrt())
            }
            Edge::Cubic { first, second, to } => {
                self.curved = true;
                let bend = |a: Point, b: Point, c: Point| ((a[0] - 2.0 * b[0] + c[0]).powi(2) + (a[1] - 2.0 * b[1] + c[1]).powi(2)).sqrt();
                self.steps((3.0 * bend(from, first, second).max(bend(first, second, to)) / (4.0 * self.tolerance)).sqrt())
            }
        };
        match count {
            None => self.status = FlattenStatus::Refused,
            Some(1) => self.complete_edge(edge.to()),
            Some(count) => self.sample = Some(Sample { edge, from, count, next: 1, radial, sweep }),
        }
    }

    fn sample_one(&mut self, mut sample: Sample) {
        if sample.next == sample.count { self.complete_edge(sample.edge.to()); return; }
        let t = sample.next as f64 / sample.count as f64;
        let u = 1.0 - t;
        let point = match sample.edge {
            Edge::Arc { .. } => {
                let angle = sample.sweep * sample.next as f64 / sample.count as f64;
                let sine = |angle: f64| if angle.abs() < 1e-8 { angle } else { trig::sin_cos(angle).0 };
                let sin = sine(angle);
                let half = sine(angle * 0.5);
                let cosine_delta = -2.0 * half * half;
                [sample.from[0] + cosine_delta * sample.radial[0] - sin * sample.radial[1], sample.from[1] + sin * sample.radial[0] + cosine_delta * sample.radial[1]]
            }
            Edge::Quadratic { control, to } => [u * u * sample.from[0] + 2.0 * u * t * control[0] + t * t * to[0], u * u * sample.from[1] + 2.0 * u * t * control[1] + t * t * to[1]],
            Edge::Cubic { first, second, to } => {
                let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                [w[0] * sample.from[0] + w[1] * first[0] + w[2] * second[0] + w[3] * to[0], w[0] * sample.from[1] + w[1] * first[1] + w[2] * second[1] + w[3] * to[1]]
            }
            Edge::Line { .. } => unreachable!("lines do not subdivide"),
        };
        self.push(point);
        sample.next += 1;
        self.sample = Some(sample);
    }

    /// ⏭️ Spends at most `budget` edge setups, samples or closing-tail removals.
    pub fn advance(&mut self, budget: usize) -> FlattenStatus {
        for _ in 0..budget {
            if self.status != FlattenStatus::Pending { break; }
            if self.trimming {
                let last = self.last();
                if self.points > 1 && (self.start[0] - last[0]).abs() <= self.epsilon && (self.start[1] - last[1]).abs() <= self.epsilon { self.pop(); }
                else { self.status = FlattenStatus::Complete; }
            } else if let Some(sample) = self.sample.take() {
                self.sample_one(sample);
            } else if let Some(edge) = self.source.edge(self.edge) {
                self.prepare_edge(edge);
            } else { self.trimming = true; }
        }
        self.status
    }

    /// 📤️ Joins completed pages into the batch result; page joining is synchronous.
    pub fn finish(mut self) -> Option<(Vec<Point>, bool)> {
        if self.status != FlattenStatus::Complete { return None; }
        if self.pages.len() == 1 { return Some((self.pages.pop().expect("point page"), self.curved)); }
        let mut points = Vec::with_capacity(self.points);
        for page in self.pages { points.extend(page); }
        Some((points, self.curved))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
