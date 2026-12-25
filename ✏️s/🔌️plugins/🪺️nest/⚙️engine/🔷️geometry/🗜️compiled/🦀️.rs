//! 🗜️ A validated problem compiled for solving: flattened part shapes, their allowed orientations per
//! stock, stock borders and obstacles, and the clearances between them.

use crate::problem::{Contour, PlanarPart, PlanarProblem, Point, Rotation};
use crate::shape::{flatten, perimeter, poles, signed_area, Aabb, Circle, Polygon};
use semio_s_plugin_nest_foundation::{trig, InstanceId, NestRefusal};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

/// 🤏️ Separation demanded where the rules allow touching.
pub const CONTACT: f64 = 1e-7;
/// 🪟️ How far a part may stick out of a sheet: absorbs the contacts that add up along a full row.
pub const PLAY: f64 = 1e-4;
/// 🔢️ Most copies one problem may ask for.
pub const MAX_INSTANCES: usize = 100_000;
const FREE_SAMPLES: usize = 24;
const ANGLE_EPSILON: f64 = 1e-7;

/// 🧭️ A part under one rotation and mirroring, about the part origin.
#[derive(Debug)]
pub struct Oriented {
    pub angle: f64,
    pub mirrored: bool,
    pub polygon: Polygon,
    pub bounds: Aabb,
    pub poles: Vec<Circle>,
}

/// 🧱️ One compiled part.
#[derive(Debug)]
pub struct Part {
    pub source: PlanarPart,
    /// ✂️ Outline counter-clockwise, then holes clockwise.
    pub rings: Vec<Vec<Point>>,
    pub area: f64,
    pub cut_length: f64,
    /// 📐️ Extra clearance covering the flattening error of curved boundaries.
    pub slack: f64,
    pub base: Arc<Oriented>,
    /// 🔄️ Allowed orientations per stock index; empty where the part may not go there.
    pub orientations: Vec<Vec<Arc<Oriented>>>,
}

impl Part {
    /// 🔄️ The part under an arbitrary rotation and mirroring.
    pub fn orient(&self, angle: f64, mirrored: bool) -> Arc<Oriented> {
        orient(&self.base, angle, mirrored)
    }

    /// 🆓️ Whether any angle is allowed.
    pub fn free(&self) -> bool {
        matches!(self.source.rotation, Rotation::Free)
    }
}

/// 🚧️ A region of a sheet no part may enter, with the clearance around it.
#[derive(Debug)]
pub struct Obstacle {
    pub polygon: Polygon,
    pub clearance: f64,
    /// 💎️ Parts requiring more than this grade must avoid the region; `None` blocks every part.
    pub grade: Option<u32>,
}

/// 🗒️ One compiled sheet type.
#[derive(Debug)]
pub struct Stock {
    /// ▫️ Usable box: the sheet bounds, shrunk by the margins when the outline is a rectangle.
    pub inner: Aabb,
    /// 🔶️ Outline of a non rectangular sheet.
    pub border: Option<Polygon>,
    pub border_clearance: f64,
    pub obstacles: Vec<Obstacle>,
    pub area: f64,
    pub bounds: Aabb,
}

/// 🗜️ The compiled problem.
#[derive(Debug)]
pub struct Model {
    pub problem: PlanarProblem,
    pub parts: Vec<Part>,
    pub stock: Vec<Stock>,
    pub instances: Vec<InstanceId>,
}

/// 🔄️ Mirrors (x to -x), then rotates.
#[inline]
pub fn transform(p: Point, sin: f64, cos: f64, mirrored: bool) -> Point {
    let x = if mirrored { -p[0] } else { p[0] };
    [x * cos - p[1] * sin, x * sin + p[1] * cos]
}

fn orient(base: &Oriented, angle: f64, mirrored: bool) -> Arc<Oriented> {
    let (sin, cos) = trig::sin_cos(angle);
    let map = |p: Point| transform(p, sin, cos, mirrored);
    let polygon = base.polygon.mapped(map);
    Arc::new(Oriented { angle, mirrored, bounds: polygon.aabb(), poles: base.poles.iter().map(|c| Circle { centre: map(c.centre), radius: c.radius }).collect(), polygon })
}

fn same_angle(a: f64, b: f64) -> bool {
    let difference = (a - b).rem_euclid(TAU);
    difference < ANGLE_EPSILON || TAU - difference < ANGLE_EPSILON
}

fn finite(contour: &Contour) -> bool {
    let point = |p: Point| p[0].is_finite() && p[1].is_finite() && p[0].abs() < 1e9 && p[1].abs() < 1e9;
    point(contour.start)
        && contour.edges.iter().all(|edge| match *edge {
            crate::problem::Edge::Line { to } => point(to),
            crate::problem::Edge::Arc { to, bulge } => point(to) && bulge.is_finite() && bulge.abs() < 1e4,
            crate::problem::Edge::Quadratic { control, to } => point(control) && point(to),
            crate::problem::Edge::Cubic { first, second, to } => point(first) && point(second) && point(to),
        })
}

fn ring(contour: &Contour, tolerance: f64, counter_clockwise: bool) -> Result<(Vec<Point>, bool), &'static str> {
    if !finite(contour) {
        return Err("coordinates");
    }
    let (mut points, curved) = flatten(contour, tolerance);
    let area = signed_area(&points);
    if points.len() < 3 || area.abs() < 1e-6 {
        return Err("degenerate-contour");
    }
    if (area > 0.0) != counter_clockwise {
        points.reverse();
    }
    Ok((points, curved))
}

fn non_negative(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

/// ✅️ Whether `angle` (mirrored or not) is one the rules permit for the part, grain aside.
pub fn rotation_allowed(part: &PlanarPart, angle: f64) -> bool {
    match &part.rotation {
        Rotation::Fixed => same_angle(angle, 0.0),
        Rotation::Step(step) => {
            let k = (angle / step).round();
            same_angle(angle, k * step)
        }
        Rotation::List(angles) => angles.iter().any(|&a| same_angle(angle, a)),
        Rotation::Free => true,
    }
}

/// 🌾️ Whether the part grain lies along the sheet grain.
pub fn grain_aligned(part: &PlanarPart, sheet: Option<f64>, angle: f64, mirrored: bool) -> bool {
    match (part.grain, sheet) {
        (Some(grain), Some(sheet)) => {
            let turned = if mirrored { PI - grain } else { grain } + angle;
            let difference = (turned - sheet).rem_euclid(PI);
            difference < 1e-6 || PI - difference < 1e-6
        }
        _ => true,
    }
}

fn candidate_angles(part: &PlanarPart, sheet_grain: Option<f64>) -> Vec<f64> {
    match &part.rotation {
        Rotation::Fixed => vec![0.0],
        Rotation::Step(step) => {
            let count = ((TAU / step).round() as usize).clamp(1, 360);
            (0..count).map(|k| k as f64 * step).collect()
        }
        Rotation::List(angles) => angles.clone(),
        Rotation::Free => match (part.grain, sheet_grain) {
            (Some(grain), Some(sheet)) => vec![sheet - grain, sheet - grain + PI, sheet + grain - PI, sheet + grain],
            _ => (0..FREE_SAMPLES).map(|k| k as f64 * (TAU / FREE_SAMPLES as f64)).collect(),
        },
    }
}

/// 🤝️ Whether material, thickness and the allowed list let the part use the stock.
pub fn stock_usable(problem: &PlanarProblem, part: usize, stock: usize) -> bool {
    let (part, sheet) = (&problem.parts[part], &problem.stock[stock]);
    let material = part.material.is_none() || sheet.material.is_none() || part.material == sheet.material;
    let thickness = match (part.thickness, sheet.thickness) {
        (Some(a), Some(b)) => (a - b).abs() < 1e-6,
        _ => true,
    };
    let listed = part.allowed_stock.is_empty() || part.allowed_stock.contains(&(stock as u32));
    material && thickness && listed
}

impl Obstacle {
    /// 🚫️ Whether a part with this requirement must stay off the region.
    #[inline]
    pub fn blocks(&self, minimum_grade: Option<u32>) -> bool {
        self.grade.is_none_or(|grade| minimum_grade.is_some_and(|least| least > grade))
    }
}

impl Model {
    /// 🏗️ Validates and compiles.
    pub fn new(problem: PlanarProblem) -> Result<Self, NestRefusal> {
        Self::compile(problem, None)
    }

    /// ♻️ Compiles, reusing the inscribed discs of parts whose shape `previous` already prepared.
    pub fn compile(problem: PlanarProblem, previous: Option<&Self>) -> Result<Self, NestRefusal> {
        let rules = &problem.rules;
        if problem.parts.is_empty() || problem.stock.is_empty() {
            return Err(NestRefusal::EmptyProblem);
        }
        if !non_negative(rules.spacing) || !non_negative(rules.kerf) || !rules.tolerance.is_finite() || rules.tolerance <= 0.0 {
            return Err(NestRefusal::InvalidRules { reason: "spacing-kerf-tolerance" });
        }
        let total: u64 = problem.parts.iter().map(|p| u64::from(p.quantity)).sum();
        if total > MAX_INSTANCES as u64 {
            return Err(NestRefusal::TooManyInstances);
        }
        let mut stock = Vec::with_capacity(problem.stock.len());
        for (index, sheet) in problem.stock.iter().enumerate() {
            let refuse = |reason| NestRefusal::InvalidStock { stock: index as u32, reason };
            let margins = sheet.margins;
            if ![margins.left, margins.right, margins.bottom, margins.top, sheet.cost].into_iter().all(non_negative) {
                return Err(refuse("margins-cost"));
            }
            let (outline, curved) = ring(&sheet.outline, rules.tolerance, true).map_err(refuse)?;
            let bounds = Aabb::of(&outline);
            let rectangle = !curved && outline.len() == 4 && outline.iter().all(|p| (p[0] == bounds.min[0] || p[0] == bounds.max[0]) && (p[1] == bounds.min[1] || p[1] == bounds.max[1]));
            let widest = margins.left.max(margins.right).max(margins.bottom).max(margins.top);
            let inner = if rectangle {
                Aabb { min: [bounds.min[0] + margins.left, bounds.min[1] + margins.bottom], max: [bounds.max[0] - margins.right, bounds.max[1] - margins.top] }
            } else {
                bounds
            };
            if inner.width() <= 0.0 || inner.height() <= 0.0 {
                return Err(refuse("margins-leave-nothing"));
            }
            if rules.guillotine && !rectangle {
                return Err(refuse("guillotine-needs-rectangle"));
            }
            let mut area = signed_area(&outline);
            let border_clearance = (widest + if curved { rules.tolerance } else { 0.0 }).max(CONTACT);
            let border = (!rectangle).then(|| Polygon::new(&[outline]));
            let mut obstacles = Vec::new();
            let regions = sheet.holes.iter().map(|c| (c, widest, None)).chain(sheet.defects.iter().map(|c| (c, 0.0, None))).chain(sheet.zones.iter().map(|z| (&z.contour, 0.0, Some(z.grade))));
            for (contour, clearance, grade) in regions {
                let (points, curved) = ring(contour, rules.tolerance, true).map_err(refuse)?;
                if grade.is_none() {
                    area -= signed_area(&points);
                }
                obstacles.push(Obstacle { polygon: Polygon::new(&[points]), clearance: (clearance + if curved { rules.tolerance } else { 0.0 }).max(CONTACT), grade });
            }
            stock.push(Stock { inner, border, border_clearance, obstacles, area: area.max(0.0), bounds });
        }
        let mut parts = Vec::with_capacity(problem.parts.len());
        for (index, source) in problem.parts.iter().enumerate() {
            let refuse = |reason| NestRefusal::InvalidPart { part: index as u32, reason };
            if !non_negative(source.spacing) || !source.value.is_finite() {
                return Err(refuse("spacing-value"));
            }
            match &source.rotation {
                Rotation::Step(step) if !(step.is_finite() && *step > 1e-3) => return Err(refuse("rotation-step")),
                Rotation::List(angles) if angles.is_empty() || angles.iter().any(|a| !a.is_finite()) => return Err(refuse("rotation-list")),
                _ => {}
            }
            let (outline, mut curved) = ring(&source.outline, rules.tolerance, true).map_err(refuse)?;
            let mut area = signed_area(&outline);
            let mut cut_length = perimeter(&outline);
            let mut rings = vec![outline];
            for hole in &source.holes {
                let (points, hole_curved) = ring(hole, rules.tolerance, false).map_err(refuse)?;
                curved |= hole_curved;
                area += signed_area(&points);
                cut_length += perimeter(&points);
                rings.push(points);
            }
            if area <= 0.0 {
                return Err(refuse("holes-exceed-outline"));
            }
            let polygon = Polygon::new(if rules.part_in_hole { &rings } else { &rings[..1] });
            let prepared = previous.filter(|m| m.problem.rules.tolerance == rules.tolerance && m.problem.rules.part_in_hole == rules.part_in_hole).and_then(|m| m.parts.iter().find(|p| p.source.outline == source.outline && p.source.holes == source.holes));
            let discs = prepared.map_or_else(|| poles(&polygon, 24), |p| p.base.poles.clone());
            let base = Arc::new(Oriented { angle: 0.0, mirrored: false, bounds: polygon.aabb(), poles: discs, polygon });
            let orientations = (0..problem.stock.len())
                .map(|s| {
                    let mut list: Vec<Arc<Oriented>> = Vec::new();
                    if !stock_usable(&problem, index, s) {
                        return list;
                    }
                    let grain = problem.stock[s].grain;
                    for mirrored in [false, true] {
                        if mirrored && !source.mirrorable {
                            break;
                        }
                        for angle in candidate_angles(source, grain) {
                            if rotation_allowed(source, angle) && grain_aligned(source, grain, angle, mirrored) && !list.iter().any(|o| o.mirrored == mirrored && same_angle(o.angle, angle)) {
                                list.push(orient(&base, angle, mirrored));
                            }
                        }
                    }
                    list
                })
                .collect();
            parts.push(Part { source: source.clone(), rings, area, cut_length, slack: if curved { rules.tolerance } else { 0.0 }, base, orientations });
        }
        let instances = problem.parts.iter().enumerate().flat_map(|(p, part)| (0..part.quantity).map(move |c| InstanceId::new(p as u32, c))).collect();
        Ok(Self { problem, parts, stock, instances })
    }

    /// 📏️ Least distance allowed between copies of two parts.
    #[inline]
    pub fn gap(&self, a: usize, b: usize) -> f64 {
        let rules = &self.problem.rules;
        let spacing = if rules.common_line { 0.0 } else { rules.spacing.max(self.parts[a].source.spacing).max(self.parts[b].source.spacing) };
        let gap = rules.kerf + spacing + self.parts[a].slack + self.parts[b].slack;
        if gap > 0.0 {
            gap - 1e-8
        } else {
            CONTACT
        }
    }

    /// 🗂️ Index into `instances` of an instance.
    pub fn index_of(&self, instance: InstanceId) -> Option<usize> {
        self.instances.binary_search(&instance).ok()
    }
}
