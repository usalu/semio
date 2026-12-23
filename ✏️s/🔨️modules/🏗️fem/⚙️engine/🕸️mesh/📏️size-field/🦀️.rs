//! 📏️ Meshing controls, the graded size field `h(x)` and singularity detection for [`mesh_domain`].

use super::*;

/// 🔺️ Whether elements carry corner nodes only (Tri3) or corner and midside nodes (Tri6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementOrder {
    Linear,
    Quadratic,
}

/// 🚨️ What the mesher does about singularities: ignore, report only, or report and refine around them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SingularityMode {
    Off,
    Detect,
    Refine,
}

/// 🚨️ Singularity detection and refinement settings: a corner with an interior angle at or above `corner_angle_deg` is re-entrant; the size there is `size_ratio` times the surrounding size and grades back out over `radius` (default: 3 times the surrounding size).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SingularityControls {
    pub mode: SingularityMode,
    pub corner_angle_deg: f64,
    pub size_ratio: f64,
    pub radius: Option<f64>,
    pub point_loads: bool,
    pub point_supports: bool,
}

impl Default for SingularityControls {
    fn default() -> Self {
        Self { mode: SingularityMode::Refine, corner_angle_deg: 200.0, size_ratio: 0.2, radius: None, point_loads: true, point_supports: true }
    }
}

/// 📍️ A local size control: `size` holds within `radius` (default 0) of the point or segment and grows with the growth rate beyond it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SizeSource {
    Point { at: [f64; 2], size: f64, radius: Option<f64> },
    Segment { a: [f64; 2], b: [f64; 2], size: f64, radius: Option<f64> },
}

/// 🎛️ Everything that steers [`mesh_domain`]; `anchor_points` inside the domain become mesh nodes. `size` is the base edge length clamped to `[min_size, max_size]`; `growth_rate` bounds the ratio of neighbouring sizes; `min_angle_deg` is the Ruppert quality target, capped at [`MAX_TARGET_ANGLE_DEG`] so the refinement terminates; `max_elements` is the triangle budget.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshControls {
    pub order: ElementOrder,
    pub size: f64,
    pub min_size: f64,
    pub max_size: f64,
    pub growth_rate: f64,
    pub min_angle_deg: f64,
    pub max_elements: usize,
    pub smoothing_iterations: u32,
    pub singularities: SingularityControls,
    pub sources: Vec<SizeSource>,
    pub load_points: Vec<[f64; 2]>,
    pub support_points: Vec<[f64; 2]>,
    pub anchor_points: Vec<[f64; 2]>,
}

impl Default for MeshControls {
    fn default() -> Self {
        Self { order: ElementOrder::Linear, size: 0.25, min_size: 0.001, max_size: 10.0, growth_rate: 1.3, min_angle_deg: 25.0, max_elements: 50_000, smoothing_iterations: 3, singularities: SingularityControls::default(), sources: Vec::new(), load_points: Vec::new(), support_points: Vec::new(), anchor_points: Vec::new() }
    }
}

/// 🔗️ The legacy lattice options as controls: `max_edge` becomes the base size (`0` is a boundary-only mesh) and `min_angle_deg` is read as the quality target; no smoothing, grading or singularity work.
impl From<&MeshOpts> for MeshControls {
    fn from(opts: &MeshOpts) -> Self {
        let size = if opts.max_edge > 0.0 { opts.max_edge } else { f64::MAX };
        Self { size, min_size: f64::MIN_POSITIVE, max_size: f64::MAX, growth_rate: 1.0, min_angle_deg: opts.min_angle_deg, smoothing_iterations: 0, singularities: SingularityControls { mode: SingularityMode::Off, ..SingularityControls::default() }, ..Self::default() }
    }
}

/// 🚩️ What makes a point a singularity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SingularityKind {
    ReentrantCorner { angle_deg: f64 },
    PointLoad,
    PointSupport,
}

/// 🚩️ A singular point and the element size the mesher targets around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Singularity {
    pub at: [f64; 2],
    pub kind: SingularityKind,
    pub size: f64,
}

/// 🎯️ The Ruppert minimum-angle target never exceeds this: beyond it the refinement is not guaranteed to terminate.
pub const MAX_TARGET_ANGLE_DEG: f64 = 30.0;

#[derive(Clone, Copy, Debug)]
enum Source {
    Point { at: [f64; 2], size: f64, radius: f64 },
    Segment { a: [f64; 2], b: [f64; 2], size: f64, radius: f64 },
    Ramp { at: [f64; 2], size: f64, outer: f64, radius: f64 },
}

pub(super) fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub(super) fn segment_distance(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length2 = dx * dx + dy * dy;
    let t = if length2 > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / length2).clamp(0.0, 1.0) } else { 0.0 };
    distance(p, [a[0] + dx * t, a[1] + dy * t])
}

/// 📏️ The size field: the minimum of the base size and every source, graded by `growth_rate`, clamped to `[min_size, max_size]`.
#[derive(Clone, Debug)]
pub(super) struct SizeField {
    base: f64,
    min: f64,
    max: f64,
    gradient: f64,
    sources: Vec<Source>,
}

impl SizeField {
    pub(super) fn new(controls: &MeshControls) -> Self {
        let sources = controls.sources.iter().map(|source| match *source {
            SizeSource::Point { at, size, radius } => Source::Point { at, size, radius: radius.unwrap_or(0.0).max(0.0) },
            SizeSource::Segment { a, b, size, radius } => Source::Segment { a, b, size, radius: radius.unwrap_or(0.0).max(0.0) },
        });
        Self { base: controls.size, min: controls.min_size, max: controls.max_size, gradient: controls.growth_rate - 1.0, sources: sources.collect() }
    }

    pub(super) fn at(&self, p: [f64; 2]) -> f64 {
        let mut h = self.base;
        for source in &self.sources {
            h = h.min(match *source {
                Source::Point { at, size, radius } => size + self.gradient * (distance(p, at) - radius).max(0.0),
                Source::Segment { a, b, size, radius } => size + self.gradient * (segment_distance(p, a, b) - radius).max(0.0),
                Source::Ramp { at, size, outer, radius } => size + (outer - size) * (distance(p, at) / radius).min(1.0),
            });
        }
        h.clamp(self.min, self.max.max(self.min))
    }

    pub(super) fn ramp_size(&self, local: f64, ratio: f64) -> f64 {
        (local * ratio).max(self.min).min(local)
    }

    pub(super) fn add_ramp(&mut self, at: [f64; 2], local: f64, ratio: f64, radius: Option<f64>) {
        self.sources.push(Source::Ramp { at, size: self.ramp_size(local, ratio), outer: local, radius: radius.unwrap_or(3.0 * local).max(f64::MIN_POSITIVE) });
    }
}

pub(super) fn validate_controls(controls: &MeshControls) -> Result<(), MeshError> {
    let finite_positive = |value: f64| value > 0.0 && value.is_finite();
    let reasons = [
        (!finite_positive(controls.size), "size must be positive"),
        (!finite_positive(controls.min_size) || !finite_positive(controls.max_size) || controls.min_size > controls.max_size, "min_size and max_size must be positive with min_size <= max_size"),
        (!(controls.growth_rate >= 1.0 && controls.growth_rate.is_finite()), "growth_rate must be at least 1"),
        (!(0.0..90.0).contains(&controls.min_angle_deg), "min_angle_deg must be in [0, 90)"),
        (controls.max_elements == 0, "max_elements must be at least 1"),
        (!(controls.singularities.size_ratio > 0.0 && controls.singularities.size_ratio <= 1.0), "singularity size_ratio must be in (0, 1]"),
        (!(controls.singularities.corner_angle_deg > 180.0 && controls.singularities.corner_angle_deg < 360.0), "singularity corner_angle_deg must be in (180, 360)"),
    ];
    match reasons.iter().find(|(violated, _)| *violated) {
        Some((_, reason)) => Err(MeshError::InvalidControls((*reason).to_string())),
        None => Ok(()),
    }
}

pub(super) fn signed_area(polygon: &[[f64; 2]]) -> f64 {
    (0..polygon.len()).map(|i| { let (p, q) = (polygon[i], polygon[(i + 1) % polygon.len()]); p[0] * q[1] - q[0] * p[1] }).sum::<f64>() * 0.5
}

/// 🧭️ The domain's loops with the interior always on the left: the outer loop counter-clockwise, holes clockwise, consecutive duplicates removed.
pub(super) fn oriented_loops(domain: &PlanarDomain) -> Result<Vec<Vec<[f64; 2]>>, MeshError> {
    let mut loops = Vec::with_capacity(domain.holes.len() + 1);
    for (index, polygon) in std::iter::once(&domain.outer).chain(domain.holes.iter()).enumerate() {
        let mut points: Vec<[f64; 2]> = Vec::with_capacity(polygon.len());
        for &point in polygon {
            if points.last() != Some(&point) {
                points.push(point);
            }
        }
        while points.len() > 1 && points.first() == points.last() {
            points.pop();
        }
        let area = signed_area(&points);
        if points.len() < 3 || area == 0.0 || !points.iter().all(|p| p[0].is_finite() && p[1].is_finite()) {
            return Err(MeshError::DegenerateDomain);
        }
        if (area > 0.0) != (index == 0) {
            points.reverse();
        }
        loops.push(points);
    }
    Ok(loops)
}

/// 🚨️ The re-entrant corners of the oriented `loops`: vertices whose interior angle is at or above `corner_angle_deg`.
pub(super) fn reentrant_corners(loops: &[Vec<[f64; 2]>], corner_angle_deg: f64) -> Vec<([f64; 2], f64)> {
    let mut corners = Vec::new();
    for polygon in loops {
        let n = polygon.len();
        for i in 0..n {
            let (prev, here, next) = (polygon[(i + n - 1) % n], polygon[i], polygon[(i + 1) % n]);
            let (a, b) = ([here[0] - prev[0], here[1] - prev[1]], [next[0] - here[0], next[1] - here[1]]);
            let turn = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]).to_degrees();
            let interior = 180.0 - turn;
            if interior >= corner_angle_deg {
                corners.push((here, interior));
            }
        }
    }
    corners
}
