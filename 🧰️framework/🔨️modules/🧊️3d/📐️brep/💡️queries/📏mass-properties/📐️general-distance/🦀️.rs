//! 📐️ Distance between any two sets of faces, edges, vertices and solids: bounding-volume subdivision gives a
//! guaranteed lower bound, Newton on the closest pair a realised upper bound.
//!
//! Every cell encloses its piece of geometry along any direction (second order Taylor bound on analytic supports,
//! Bezier control points on splines), so the search is stepped, droppable and reports both bounds at any time.
//!
//! 🔗️ [Branch and bound](https://en.wikipedia.org/wiki/Branch_and_bound) · [Blossom](https://en.wikipedia.org/wiki/Blossom_(functional))

use super::*;
use semio_framework_3d_brep_curve::Curve2;
use semio_framework_3d_brep_representation::arena::VertexId;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// 🎯️ Target width of the bounds relative to the size of both operands.
const RELATIVE_TOLERANCE: f64 = 1e-7;
/// ⛽️ Cell pairs after which the search answers with the bounds it has.
const PAIR_BUDGET: usize = 400_000;
const TRIM_SAMPLES: usize = 64;
const NEWTON_STEPS: usize = 40;

/// 🧺️ One side of a separation query.
#[derive(Clone, Debug, Default)]
pub struct SeparationOperand {
    pub solids: Vec<SolidId>,
    pub faces: Vec<FaceId>,
    pub edges: Vec<EdgeId>,
    pub vertices: Vec<VertexId>,
    pub curves: Vec<(Curve3, (f64, f64))>,
}

impl SeparationOperand {
    /// 🧊️ A solid with every face, edge and vertex it reaches.
    pub fn solid(body: &Body, solid: SolidId) -> Self {
        let faces = body.solid_faces(solid);
        let mut edges = solid_unique_edges(body, solid);
        edges.sort_unstable();
        Self { solids: vec![solid], faces, edges, ..Self::default() }
    }
}

/// 📏️ The answer: `upper` is realised by the two points, no pair of points is closer than `lower`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Separation {
    pub lower: f64,
    pub upper: f64,
    pub tolerance: f64,
    pub point_a: [f64; 3],
    pub point_b: [f64; 3],
}

impl Separation {
    /// ✅️ Whether the bounds are as close as requested.
    pub fn converged(&self) -> bool {
        self.upper - self.lower <= self.tolerance
    }
}

enum Support {
    Point(Pnt3),
    Curve(Curve3, (f64, f64)),
    Face { face: FaceId, surface: Surface, trimmed: bool, segments: Vec<([f64; 2], [f64; 2], f64)>, wrap: Option<usize> },
    Spline { curve: Curve3 },
}

#[derive(Clone)]
enum Shape {
    Taylor { point: Pnt3, du: Vec3, dv: Vec3, half: [f64; 2], bend: [f64; 2] },
    Bezier { columns: usize, controls: Vec<[f64; 4]> },
}

struct Cell {
    support: usize,
    range: [(f64, f64); 2],
    shape: Shape,
    crossing: Vec<u32>,
}

enum Node {
    Group { low: [f64; 3], high: [f64; 3], children: Vec<usize> },
    Cell(Cell, Option<Vec<usize>>),
}

/// 🪜️ A resumable separation search; drop it to cancel.
pub struct SeparationJob {
    supports: Vec<Support>,
    nodes: Vec<Node>,
    heap: BinaryHeap<Reverse<(u64, usize, usize)>>,
    operands: [SeparationOperand; 2],
    tolerance: f64,
    upper: f64,
    witness: (Pnt3, Pnt3),
    floor: f64,
    pairs: usize,
    opening: f64,
    reported: f64,
    done: Option<Separation>,
}

fn refused(en: &str, de: &str) -> KernelError {
    KernelError::Operation(format!("brep.measure.distance-unavailable: {en} / {de}"))
}

fn axes() -> [Vec3; 3] {
    [Vec3::X, Vec3::Y, Vec3::Z]
}

fn coordinate(point: Pnt3, axis: Vec3) -> f64 {
    point.x * axis.x + point.y * axis.y + point.z * axis.z
}

fn euclidean(control: &[f64; 4]) -> Pnt3 {
    Pnt3::new(control[0] / control[3], control[1] / control[3], control[2] / control[3])
}

fn blend(a: [f64; 4], b: [f64; 4], t: f64) -> [f64; 4] {
    std::array::from_fn(|k| a[k] * (1.0 - t) + b[k] * t)
}

/// 🌸️ Control point `index` of the Bezier piece `[low, high]` inside knot span `span`, by blossoming.
fn blossom(knots: &[f64], degree: usize, span: usize, (low, high): (f64, f64), index: usize, control: impl Fn(usize) -> [f64; 4]) -> [f64; 4] {
    let mut row: Vec<[f64; 4]> = (0..=degree).map(|j| control(span - degree + j)).collect();
    for round in 1..=degree {
        let argument = if round <= degree - index { low } else { high };
        for j in (round..=degree).rev() {
            let at = j + span - degree;
            let t = (argument - knots[at]) / (knots[at + degree - round + 1] - knots[at]);
            row[j] = blend(row[j - 1], row[j], t);
        }
    }
    row[degree]
}

/// 🧩️ The non-empty knot spans of the domain clipped to `range`, as `(span, low, high)`.
fn spans(knots: &[f64], degree: usize, (low, high): (f64, f64)) -> Vec<(usize, f64, f64)> {
    (degree..knots.len().saturating_sub(degree + 1))
        .filter_map(|span| {
            let (a, b) = (knots[span].max(low), knots[span + 1].min(high));
            (b > a).then_some((span, a, b))
        })
        .collect()
}

fn weighted(point: Pnt3, weight: f64) -> Result<[f64; 4], KernelError> {
    if !(weight > 0.0 && weight.is_finite()) {
        return Err(refused("spline weights must be positive", "Spline-Gewichte müssen positiv sein"));
    }
    Ok([point.x * weight, point.y * weight, point.z * weight, weight])
}

/// ✂️ Splits a Bezier line of controls at its middle.
fn halve_line(line: &[[f64; 4]]) -> (Vec<[f64; 4]>, Vec<[f64; 4]>) {
    let mut row = line.to_vec();
    let (mut left, mut right) = (Vec::with_capacity(row.len()), Vec::with_capacity(row.len()));
    while !row.is_empty() {
        left.push(row[0]);
        right.push(row[row.len() - 1]);
        row = row.windows(2).map(|pair| blend(pair[0], pair[1], 0.5)).collect();
    }
    right.reverse();
    (left, right)
}

fn halve_net(columns: usize, controls: &[[f64; 4]], direction: usize) -> [Vec<[f64; 4]>; 2] {
    let rows = controls.len() / columns;
    let (count, length) = if direction == 0 { (columns, rows) } else { (rows, columns) };
    let index = |line: usize, step: usize| if direction == 0 { step * columns + line } else { line * columns + step };
    let mut out = [controls.to_vec(), controls.to_vec()];
    for line in 0..count {
        let (left, right) = halve_line(&(0..length).map(|step| controls[index(line, step)]).collect::<Vec<_>>());
        for step in 0..length {
            out[0][index(line, step)] = left[step];
            out[1][index(line, step)] = right[step];
        }
    }
    out
}

/// 📐️ Point, first derivatives and second derivative bound of an analytic support over one parameter box.
fn taylor(support: &Support, range: [(f64, f64); 2]) -> Shape {
    let at = [0.5 * (range[0].0 + range[0].1), 0.5 * (range[1].0 + range[1].1)];
    let half = [0.5 * (range[0].1 - range[0].0), 0.5 * (range[1].1 - range[1].0)];
    let (point, du, dv, bound) = match support {
        Support::Point(point) => (*point, Vec3::ZERO, Vec3::ZERO, [0.0; 3]),
        Support::Curve(curve, _) => {
            let bound = match curve {
                Curve3::Circle { frame, radius } => radius.abs() * (frame.x.norm() + frame.y.norm()),
                Curve3::Ellipse { frame, major_radius, minor_radius } => major_radius.abs() * frame.x.norm() + minor_radius.abs() * frame.y.norm(),
                _ => 0.0,
            };
            (curve.eval(at[0]), curve.d1(at[0]), Vec3::ZERO, [bound, 0.0, 0.0])
        }
        Support::Face { surface, .. } => {
            let bound = match surface {
                Surface::Plane { .. } | Surface::Nurbs { .. } => [0.0; 3],
                Surface::Cylinder { frame, radius } => [radius.abs() * (frame.x.norm() + frame.y.norm()), 0.0, 0.0],
                Surface::Cone { frame, half_angle } => {
                    let slope = half_angle.tan().abs() * (frame.x.norm() + frame.y.norm());
                    [slope * range[1].0.abs().max(range[1].1.abs()), slope, 0.0]
                }
                Surface::Sphere { frame, radius } => {
                    let (low, high) = range[1];
                    let widest = if low <= 0.0 && high >= 0.0 { 1.0 } else { low.cos().abs().max(high.cos().abs()) };
                    let ring = frame.x.norm() + frame.y.norm();
                    [radius.abs() * ring * widest, radius.abs() * ring, radius.abs() * (ring + frame.z.norm())]
                }
                Surface::Torus { frame, major_radius, minor_radius } => {
                    let ring = frame.x.norm() + frame.y.norm();
                    [(major_radius.abs() + minor_radius.abs()) * ring, minor_radius.abs() * ring, minor_radius.abs() * (ring + frame.z.norm())]
                }
            };
            let d = surface.derivatives(at[0], at[1]);
            (d.point, d.du, d.dv, bound)
        }
        Support::Spline { .. } => unreachable!("splines are enclosed by their controls"),
    };
    let mixed = bound[1] * half[0] * half[1];
    let bend = [bound[0] * half[0] * half[0] + mixed, bound[2] * half[1] * half[1] + mixed];
    Shape::Taylor { point, du, dv, half, bend }
}

impl Cell {
    fn extent(&self, axis: Vec3) -> (f64, f64) {
        match &self.shape {
            Shape::Taylor { point, du, dv, half, bend } => {
                let reach = du.dot(axis).abs() * half[0] + dv.dot(axis).abs() * half[1] + 0.5 * (bend[0] + bend[1]);
                let middle = coordinate(*point, axis);
                (middle - reach, middle + reach)
            }
            Shape::Bezier { controls, .. } => controls.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), control| {
                let value = coordinate(euclidean(control), axis);
                (low.min(value), high.max(value))
            }),
        }
    }

    fn center(&self) -> Pnt3 {
        match &self.shape {
            Shape::Taylor { point, .. } => *point,
            Shape::Bezier { controls, .. } => {
                let sum = controls.iter().map(euclidean).fold(Vec3::ZERO, |sum, point| sum + point.to_vec());
                Pnt3::new(0.0, 0.0, 0.0) + sum * (1.0 / controls.len() as f64)
            }
        }
    }

    /// 📏️ Approximate lengths of the two parameter directions.
    fn lengths(&self) -> [f64; 2] {
        match &self.shape {
            Shape::Taylor { du, dv, half, bend, .. } => [2.0 * du.norm() * half[0] + bend[0], 2.0 * dv.norm() * half[1] + bend[1]],
            Shape::Bezier { columns, controls } => {
                let points: Vec<Pnt3> = controls.iter().map(euclidean).collect();
                let along = |step: usize, same: &dyn Fn(usize) -> bool| (step..points.len()).filter(|&i| same(i)).map(|i| points[i].distance(points[i - step])).fold(0.0, f64::max);
                [along(*columns, &|_| true) * (points.len() / columns - 1) as f64, along(1, &|i| i % columns != 0) * (columns - 1) as f64]
            }
        }
    }

    fn normal(&self) -> Option<Vec3> {
        match &self.shape {
            Shape::Taylor { du, dv, .. } => du.cross(*dv).normalized(),
            Shape::Bezier { columns, controls } => {
                let last = controls.len() - 1;
                let rows = controls.len() / columns;
                if rows < 2 || *columns < 2 {
                    return None;
                }
                (euclidean(&controls[last]) - euclidean(&controls[0])).cross(euclidean(&controls[last + 1 - columns]) - euclidean(&controls[columns - 1])).normalized()
            }
        }
    }
}

/// ▭️ Whether the segment `a..b` meets the box `range` grown by `margin`.
fn meets(a: [f64; 2], b: [f64; 2], margin: f64, range: [(f64, f64); 2]) -> bool {
    let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
    for axis in 0..2 {
        let (low, high) = (range[axis].0 - margin, range[axis].1 + margin);
        let delta = b[axis] - a[axis];
        if delta == 0.0 {
            if a[axis] < low || a[axis] > high {
                return false;
            }
            continue;
        }
        let (first, second) = ((low - a[axis]) / delta, (high - a[axis]) / delta);
        enter = enter.max(first.min(second));
        leave = leave.min(first.max(second));
    }
    enter <= leave
}

fn periodic(surface: &Surface) -> [bool; 2] {
    [surface.is_u_periodic(), matches!(surface, Surface::Torus { .. })]
}

fn touches(surface: &Surface, segment: ([f64; 2], [f64; 2], f64), range: [(f64, f64); 2]) -> bool {
    let turns = |wraps: bool| if wraps { -2..=2 } else { 0..=0 };
    let [u, v] = periodic(surface);
    turns(u).any(|i| {
        turns(v).any(|j| {
            let shift = [f64::from(i) * std::f64::consts::TAU, f64::from(j) * std::f64::consts::TAU];
            let moved = |p: [f64; 2]| [p[0] + shift[0], p[1] + shift[1]];
            meets(moved(segment.0), moved(segment.1), segment.2, range)
        })
    })
}

/// 🔁️ The face classifier over every turn of the periodic parameters, as trim loops may be unwrapped.
fn inside_trim(body: &Body, face: FaceId, surface: &Surface, segments: &[([f64; 2], [f64; 2], f64)], wrap: Option<usize>, parameters: [f64; 2]) -> Result<bool, KernelError> {
    let wraps = periodic(surface);
    if let Some(wrap) = wrap {
        return Ok(left_of_nearest(segments, wraps, wrap, parameters));
    }
    let turns = |axis: usize| -> Vec<f64> {
        if !wraps[axis] {
            return vec![parameters[axis]];
        }
        let base = parameters[axis].rem_euclid(std::f64::consts::TAU);
        vec![base, base - std::f64::consts::TAU, base + std::f64::consts::TAU]
    };
    for u in turns(0) {
        for v in turns(1) {
            if crate::classification::point_in_face_uv_closure(body, face, Pnt2::new(u, v), 1e-9)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// 🧭️ Membership in a face whose loops run once around the periodic parameter `wrap` without a seam, so they do not close
/// in the parameter plane: cast a ray along the other parameter; the face lies on the left of its nearest boundary segment.
fn left_of_nearest(segments: &[([f64; 2], [f64; 2], f64)], wraps: [bool; 2], wrap: usize, at: [f64; 2]) -> bool {
    let cast = 1 - wrap;
    let mut ahead: Option<(f64, bool)> = None;
    let mut behind: Option<(f64, bool)> = None;
    for (a, b, _) in segments {
        let delta = b[wrap] - a[wrap];
        if delta.abs() < 1e-12 {
            continue;
        }
        let offset = at[wrap] - a[wrap];
        let along = if delta > 0.0 { offset.rem_euclid(std::f64::consts::TAU) } else { -(-offset).rem_euclid(std::f64::consts::TAU) } / delta;
        if !(0.0..1.0).contains(&along) {
            continue;
        }
        let mut height = a[cast] + along * (b[cast] - a[cast]) - at[cast];
        if wraps[cast] {
            height = height.rem_euclid(std::f64::consts::TAU);
        }
        let increasing = (delta > 0.0) == (wrap == 0);
        let (side, inside) = if height >= 0.0 { (&mut ahead, !increasing) } else { (&mut behind, increasing) };
        if side.is_none_or(|(nearest, _)| height.abs() < nearest) {
            *side = Some((height.abs(), inside));
        }
    }
    ahead.or(behind).is_some_and(|(_, inside)| inside)
}

/// ✂️ The trim boundary of a face as parameter segments, each with the slack its chord may miss the curve by.
fn trim_segments(body: &Body, face: FaceId, surface: &Surface) -> Result<(Vec<([f64; 2], [f64; 2], f64)>, Option<usize>), KernelError> {
    let mut out = Vec::new();
    let wraps = periodic(surface);
    let mut wrap = None;
    for loop_id in body.face_loops(face) {
        let first = out.len();
        for coedge_id in body.loop_coedges(loop_id) {
            let coedge = body.coedges.get(coedge_id).ok_or_else(|| KernelError::MissingEntity("coedge".into()))?;
            let straight = match coedge.pcurve {
                Some(id) => matches!(body.curves2.get(id), Some(Curve2::Line { .. })),
                None => matches!(surface, Surface::Plane { .. }) && body.edges.get(coedge.edge).is_some_and(|edge| matches!(body.curves3.get(edge.curve), Some(Curve3::Line { .. }))),
            };
            let steps = if straight { 1 } else { TRIM_SAMPLES };
            let mut previous: Option<[f64; 2]> = None;
            for i in 0..=steps {
                let uv = coedge_uv_sample(body, coedge, surface, i as f64 / steps as f64)?;
                let mut next = [uv.x, uv.y];
                if let Some(last) = previous {
                    for axis in 0..2 {
                        if wraps[axis] && coedge.pcurve.is_none() {
                            next[axis] -= ((next[axis] - last[axis]) / std::f64::consts::TAU).round() * std::f64::consts::TAU;
                        }
                    }
                    let slack = if straight { 0.0 } else { (next[0] - last[0]).hypot(next[1] - last[1]) / 16.0 };
                    out.push((last, next, slack));
                }
                previous = Some(next);
            }
        }
        for axis in 0..2 {
            let turned: f64 = out[first..].iter().map(|(a, b, _): &([f64; 2], [f64; 2], f64)| b[axis] - a[axis]).sum();
            if wraps[axis] && turned.abs() > std::f64::consts::PI {
                wrap = Some(axis);
            }
        }
    }
    Ok((out, wrap))
}

impl SeparationJob {
    /// 🚀️ Opens a search between two operands of one body.
    pub fn new(body: &Body, a: SeparationOperand, b: SeparationOperand) -> Result<Self, KernelError> {
        let mut job = Self { supports: Vec::new(), nodes: Vec::new(), heap: BinaryHeap::new(), operands: [a, b], tolerance: 0.0, upper: f64::INFINITY, witness: (Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(0.0, 0.0, 0.0)), floor: f64::INFINITY, pairs: 0, opening: 0.0, reported: 0.0, done: None };
        let mut roots = [0, 0];
        let mut boxes = Vec::new();
        for side in 0..2 {
            let leaves = job.enclose(body, side)?;
            if leaves.is_empty() {
                return Err(KernelError::InvalidInput("a shape has no geometry to measure / eine Form hat keine messbare Geometrie".into()));
            }
            roots[side] = job.group(leaves);
            boxes.push(job.bounds(roots[side]));
        }
        let size = (0..3).map(|k| (boxes[0].1[k].max(boxes[1].1[k]) - boxes[0].0[k].min(boxes[1].0[k])).powi(2)).sum::<f64>().sqrt();
        if !size.is_finite() {
            return Err(refused("the geometry must be finite", "die Geometrie muss endlich sein"));
        }
        job.tolerance = (RELATIVE_TOLERANCE * size).max(1e-12);
        job.offer(body, roots[0], roots[1], 0.0);
        Ok(job)
    }

    fn leaf(&mut self, support: usize, range: [(f64, f64); 2], shape: Option<Shape>, crossing: Vec<u32>) -> usize {
        let shape = shape.unwrap_or_else(|| taylor(&self.supports[support], range));
        self.nodes.push(Node::Cell(Cell { support, range, shape, crossing }, None));
        self.nodes.len() - 1
    }

    fn point(&mut self, point: Pnt3) -> usize {
        self.supports.push(Support::Point(point));
        self.leaf(self.supports.len() - 1, [(0.0, 0.0); 2], None, Vec::new())
    }

    fn curve(&mut self, curve: &Curve3, range: (f64, f64), leaves: &mut Vec<usize>) -> Result<(), KernelError> {
        let range = (range.0.min(range.1), range.0.max(range.1));
        if !(range.0.is_finite() && range.1.is_finite()) {
            return Err(refused("an unbounded curve has no extent to measure", "eine unbegrenzte Kurve hat keine messbare Ausdehnung"));
        }
        let Curve3::Nurbs { knots, controls, weights } = curve else {
            self.supports.push(Support::Curve(curve.clone(), range));
            leaves.push(self.leaf(self.supports.len() - 1, [range, (0.0, 0.0)], None, Vec::new()));
            return Ok(());
        };
        let net: Vec<[f64; 4]> = controls.iter().zip(weights).map(|(point, weight)| weighted(*point, *weight)).collect::<Result<_, _>>()?;
        self.supports.push(Support::Spline { curve: curve.clone() });
        let support = self.supports.len() - 1;
        for (span, low, high) in spans(&knots.knots, knots.degree, range) {
            let piece = (0..=knots.degree).map(|i| blossom(&knots.knots, knots.degree, span, (low, high), i, |j| net[j])).collect();
            leaves.push(self.leaf(support, [(low, high), (0.0, 0.0)], Some(Shape::Bezier { columns: 1, controls: piece }), Vec::new()));
        }
        Ok(())
    }

    fn surface(&mut self, body: &Body, id: FaceId, leaves: &mut Vec<usize>) -> Result<(), KernelError> {
        let face = body.faces.get(id).ok_or_else(|| KernelError::MissingEntity("face".into()))?;
        let surface = face_surface(body, id)?.clone();
        let trimmed = face.outer.is_some() || !face.inners.is_empty();
        let (segments, wrap) = if trimmed { trim_segments(body, id, &surface)? } else { (Vec::new(), None) };
        let span = |axis: usize| segments.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), (a, b, slack)| (low.min(a[axis] - slack).min(b[axis] - slack), high.max(a[axis] + slack).max(b[axis] + slack)));
        let turn = (0.0, std::f64::consts::TAU);
        let domain = match &surface {
            Surface::Plane { .. } => [span(0), span(1)],
            Surface::Cylinder { .. } => [turn, span(1)],
            Surface::Cone { .. } => [turn, (span(1).0.min(0.0), span(1).1.max(0.0))],
            Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Nurbs { .. } => [surface.domain().0, surface.domain().1],
        };
        if !domain.iter().all(|(low, high)| low.is_finite() && high.is_finite()) {
            return Err(refused("an untrimmed unbounded face has no extent to measure", "eine unbeschnittene unbegrenzte Fläche hat keine messbare Ausdehnung"));
        }
        let pieces: Vec<([(f64, f64); 2], Option<Shape>)> = match &surface {
            Surface::Nurbs { u_knots, v_knots, controls, weights } => {
                let net: Vec<Vec<[f64; 4]>> = controls.iter().zip(weights).map(|(row, weight)| row.iter().zip(weight).map(|(point, weight)| weighted(*point, *weight)).collect()).collect::<Result<_, _>>()?;
                let mut pieces = Vec::new();
                for (su, u0, u1) in spans(&u_knots.knots, u_knots.degree, domain[0]) {
                    for (sv, v0, v1) in spans(&v_knots.knots, v_knots.degree, domain[1]) {
                        let mut piece = Vec::new();
                        for i in 0..=u_knots.degree {
                            for j in 0..=v_knots.degree {
                                piece.push(blossom(&u_knots.knots, u_knots.degree, su, (u0, u1), i, |row| blossom(&v_knots.knots, v_knots.degree, sv, (v0, v1), j, |column| net[row][column])));
                            }
                        }
                        pieces.push(([(u0, u1), (v0, v1)], Some(Shape::Bezier { columns: v_knots.degree + 1, controls: piece })));
                    }
                }
                pieces
            }
            _ => vec![(domain, None)],
        };
        self.supports.push(Support::Face { face: id, surface: surface.clone(), trimmed, segments, wrap });
        let support = self.supports.len() - 1;
        for (range, shape) in pieces {
            if let Some(crossing) = self.classify(body, support, range, None)? {
                leaves.push(self.leaf(support, range, shape, crossing));
            }
        }
        Ok(())
    }

    /// 🏷️ `None` when the box lies outside the trim, otherwise the segments that cross it (none means wholly inside).
    fn classify(&self, body: &Body, support: usize, range: [(f64, f64); 2], parent: Option<&[u32]>) -> Result<Option<Vec<u32>>, KernelError> {
        let Support::Face { face, surface, trimmed, segments, wrap } = &self.supports[support] else { return Ok(Some(Vec::new())) };
        if !trimmed || parent.is_some_and(<[u32]>::is_empty) {
            return Ok(Some(Vec::new()));
        }
        let crosses = |index: &u32| touches(surface, segments[*index as usize], range);
        let crossing: Vec<u32> = match parent {
            Some(parent) => parent.iter().copied().filter(crosses).collect(),
            None => (0..segments.len() as u32).filter(crosses).collect(),
        };
        if !crossing.is_empty() {
            return Ok(Some(crossing));
        }
        let middle = [0.5 * (range[0].0 + range[0].1), 0.5 * (range[1].0 + range[1].1)];
        Ok(inside_trim(body, *face, surface, segments, *wrap, middle)?.then(Vec::new))
    }

    fn enclose(&mut self, body: &Body, side: usize) -> Result<Vec<usize>, KernelError> {
        let operand = self.operands[side].clone();
        let mut leaves = Vec::new();
        for face in operand.faces {
            self.surface(body, face, &mut leaves)?;
        }
        for id in operand.edges {
            let edge = body.edges.get(id).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
            let curve = body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?;
            self.curve(curve, edge.range, &mut leaves)?;
            for vertex in [edge.v0, edge.v1] {
                if let Some(vertex) = body.vertices.get(vertex) {
                    leaves.push(self.point(vertex.position));
                }
            }
        }
        for id in operand.vertices {
            let position = body.vertices.get(id).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position;
            leaves.push(self.point(position));
        }
        for (curve, range) in operand.curves {
            self.curve(&curve, range, &mut leaves)?;
        }
        Ok(leaves)
    }

    fn bounds(&self, node: usize) -> ([f64; 3], [f64; 3]) {
        match &self.nodes[node] {
            Node::Group { low, high, .. } => (*low, *high),
            Node::Cell(cell, _) => {
                let extents = axes().map(|axis| cell.extent(axis));
                (extents.map(|e| e.0), extents.map(|e| e.1))
            }
        }
    }

    /// 🌳️ A median-split hierarchy over the leaves.
    fn group(&mut self, mut leaves: Vec<usize>) -> usize {
        if leaves.len() == 1 {
            return leaves[0];
        }
        let boxes: Vec<_> = leaves.iter().map(|&leaf| self.bounds(leaf)).collect();
        let low: [f64; 3] = std::array::from_fn(|k| boxes.iter().map(|b| b.0[k]).fold(f64::INFINITY, f64::min));
        let high: [f64; 3] = std::array::from_fn(|k| boxes.iter().map(|b| b.1[k]).fold(f64::NEG_INFINITY, f64::max));
        let axis = (0..3).max_by(|&i, &j| (high[i] - low[i]).total_cmp(&(high[j] - low[j]))).unwrap_or(0);
        let mut keyed: Vec<(f64, usize)> = leaves.iter().zip(&boxes).map(|(&leaf, b)| (b.0[axis] + b.1[axis], leaf)).collect();
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
        leaves = keyed.into_iter().map(|(_, leaf)| leaf).collect();
        let upper_half = leaves.split_off(leaves.len() / 2);
        let children = vec![self.group(leaves), self.group(upper_half)];
        self.nodes.push(Node::Group { low, high, children });
        self.nodes.len() - 1
    }

    fn size(&self, node: usize) -> f64 {
        match &self.nodes[node] {
            Node::Group { low, high, .. } => (0..3).map(|k| (high[k] - low[k]).powi(2)).sum::<f64>().sqrt(),
            Node::Cell(cell, _) => {
                let [u, v] = cell.lengths();
                u.hypot(v)
            }
        }
    }

    fn divisible(&self, node: usize) -> bool {
        matches!(self.nodes[node], Node::Group { .. }) || self.size(node) > 0.25 * self.tolerance
    }

    fn children(&mut self, body: &Body, node: usize) -> Result<Vec<usize>, KernelError> {
        let (support, range, crossing, shape, direction) = match &self.nodes[node] {
            Node::Group { children, .. } => return Ok(children.clone()),
            Node::Cell(_, Some(children)) => return Ok(children.clone()),
            Node::Cell(cell, None) => {
                let [u, v] = cell.lengths();
                (cell.support, cell.range, cell.crossing.clone(), cell.shape.clone(), usize::from(v > u))
            }
        };
        let middle = 0.5 * (range[direction].0 + range[direction].1);
        let mut halves = match &shape {
            Shape::Bezier { columns, controls } => halve_net(*columns, controls, direction).map(|controls| Some(Shape::Bezier { columns: *columns, controls })),
            Shape::Taylor { .. } => [None, None],
        };
        let mut children = Vec::new();
        for (side, half) in halves.iter_mut().enumerate() {
            let mut part = range;
            if side == 0 { part[direction].1 = middle } else { part[direction].0 = middle }
            if let Some(crossing) = self.classify(body, support, part, Some(&crossing))? {
                children.push(self.leaf(support, part, half.take(), crossing));
            }
        }
        if let Node::Cell(_, cached) = &mut self.nodes[node] {
            *cached = Some(children.clone());
        }
        Ok(children)
    }

    /// 📏️ The widest separation of the two nodes along the likely directions.
    fn gap(&self, a: usize, b: usize) -> f64 {
        let (first, second) = (self.bounds(a), self.bounds(b));
        let mut gap = (0..3).map(|k| (first.0[k] - second.1[k]).max(second.0[k] - first.1[k]).max(0.0).powi(2)).sum::<f64>().sqrt();
        if let (Node::Cell(left, _), Node::Cell(right, _)) = (&self.nodes[a], &self.nodes[b]) {
            let along = (left.center() - right.center()).normalized();
            let best = (self.witness.0 - self.witness.1).normalized();
            for axis in [along, best, left.normal(), right.normal()].into_iter().flatten() {
                let (x, y) = (left.extent(axis), right.extent(axis));
                gap = gap.max(x.0 - y.1).max(y.0 - x.1);
            }
        }
        (gap - 1e-3 * self.tolerance).max(0.0)
    }

    /// 🎯️ A point of the cell's support at `parameters`, with its first derivatives.
    fn sample(&self, support: usize, parameters: [f64; 2]) -> (Pnt3, [Vec3; 2], usize) {
        match &self.supports[support] {
            Support::Point(point) => (*point, [Vec3::ZERO; 2], 0),
            Support::Curve(curve, _) | Support::Spline { curve } => (curve.eval(parameters[0]), [curve.d1(parameters[0]), Vec3::ZERO], 1),
            Support::Face { surface, .. } => {
                let d = surface.derivatives(parameters[0], parameters[1]);
                (d.point, [d.du, d.dv], 2)
            }
        }
    }

    fn clamp(&self, support: usize, parameters: [f64; 2], range: [(f64, f64); 2]) -> [f64; 2] {
        match &self.supports[support] {
            Support::Point(_) => parameters,
            Support::Curve(_, (low, high)) => [parameters[0].clamp(*low, *high), 0.0],
            Support::Spline { .. } => [parameters[0].clamp(range[0].0, range[0].1), 0.0],
            Support::Face { surface, .. } => {
                let wraps = periodic(surface);
                let (u, v) = surface.domain();
                let held = |axis: usize, (low, high): (f64, f64)| if wraps[axis] { parameters[axis] } else { parameters[axis].clamp(low, high) };
                [held(0, u), held(1, v)]
            }
        }
    }

    fn admits(&self, body: &Body, support: usize, parameters: [f64; 2]) -> bool {
        let Support::Face { face, surface, trimmed, segments, wrap } = &self.supports[support] else { return true };
        !trimmed || inside_trim(body, *face, surface, segments, *wrap, parameters).unwrap_or(false)
    }

    fn accept(&mut self, a: Pnt3, b: Pnt3) {
        let distance = a.distance(b);
        if distance < self.upper {
            self.upper = distance;
            self.witness = (a, b);
        }
    }

    /// 🏹️ Damped Newton on the closest pair, started at the two cell middles.
    fn descend(&mut self, body: &Body, supports: [usize; 2], ranges: [[(f64, f64); 2]; 2]) {
        let middle = |range: [(f64, f64); 2]| [0.5 * (range[0].0 + range[0].1), 0.5 * (range[1].0 + range[1].1)];
        let mut at = [middle(ranges[0]), middle(ranges[1])];
        let free: Vec<(usize, usize)> = (0..2).flat_map(|side| (0..self.sample(supports[side], at[side]).2).map(move |axis| (side, axis))).collect();
        let residual = |job: &Self, at: [[f64; 2]; 2]| job.sample(supports[0], at[0]).0 - job.sample(supports[1], at[1]).0;
        let gradient = |job: &Self, at: [[f64; 2]; 2]| -> Vec<f64> {
            let (first, second) = (job.sample(supports[0], at[0]), job.sample(supports[1], at[1]));
            let r = first.0 - second.0;
            free.iter().map(|&(side, axis)| if side == 0 { r.dot(first.1[axis]) } else { -r.dot(second.1[axis]) }).collect()
        };
        let mut damping = 1e-3;
        for _ in 0..NEWTON_STEPS {
            let slope = gradient(self, at);
            let count = free.len();
            let mut matrix = vec![vec![0.0; count + 1]; count];
            for column in 0..count {
                let (side, axis) = free[column];
                let mut moved = at;
                let step = 1e-6 * at[side][axis].abs().max(1.0);
                moved[side][axis] += step;
                for (row, value) in gradient(self, moved).into_iter().enumerate() {
                    matrix[row][column] = (value - slope[row]) / step;
                }
            }
            for row in 0..count {
                matrix[row][row] += damping * (matrix[row][row].abs() + 1e-9);
                matrix[row][count] = -slope[row];
            }
            let Some(step) = solve(matrix) else { break };
            let mut trial = at;
            for (&(side, axis), delta) in free.iter().zip(&step) {
                trial[side][axis] += delta;
            }
            trial = [self.clamp(supports[0], trial[0], ranges[0]), self.clamp(supports[1], trial[1], ranges[1])];
            if residual(self, trial).norm_sq() < residual(self, at).norm_sq() {
                at = trial;
                damping *= 0.25;
            } else {
                damping *= 8.0;
                if damping > 1e8 {
                    break;
                }
            }
        }
        if self.admits(body, supports[0], at[0]) && self.admits(body, supports[1], at[1]) {
            let (a, b) = (self.sample(supports[0], at[0]).0, self.sample(supports[1], at[1]).0);
            self.accept(a, b);
        }
    }

    fn offer(&mut self, body: &Body, a: usize, b: usize, parent: f64) {
        let mut start = None;
        if let (Node::Cell(left, _), Node::Cell(right, _)) = (&self.nodes[a], &self.nodes[b]) {
            let middle = |range: [(f64, f64); 2]| [0.5 * (range[0].0 + range[0].1), 0.5 * (range[1].0 + range[1].1)];
            let (first, second) = (self.sample(left.support, middle(left.range)).0, self.sample(right.support, middle(right.range)).0);
            if first.distance(second) < self.upper - self.tolerance {
                if left.crossing.is_empty() && right.crossing.is_empty() {
                    self.witness = (first, second);
                    self.upper = first.distance(second);
                }
                start = Some(([left.support, right.support], [left.range, right.range]));
            }
        }
        if let Some((supports, ranges)) = start {
            self.descend(body, supports, ranges);
        } else if self.pairs % 512 == 0 {
            if let (Node::Cell(left, _), Node::Cell(right, _)) = (&self.nodes[a], &self.nodes[b]) {
                let (supports, ranges) = ([left.support, right.support], [left.range, right.range]);
                self.descend(body, supports, ranges);
            }
        }
        let lower = parent.max(self.gap(a, b));
        if lower <= self.upper {
            self.heap.push(Reverse((lower.to_bits(), a, b)));
        }
    }

    /// ⏱️ Examines up to `budget` cell pairs; `Some` once the answer stands.
    pub fn step(&mut self, body: &Body, budget: usize) -> Result<Option<Separation>, KernelError> {
        if self.done.is_some() {
            return Ok(self.done);
        }
        for _ in 0..budget {
            let Some(&Reverse((bits, a, b))) = self.heap.peek() else { return self.finish(body, self.floor.min(self.upper)) };
            let lower = f64::from_bits(bits);
            if lower >= self.upper - self.tolerance || self.pairs >= PAIR_BUDGET {
                return self.finish(body, lower.min(self.floor).min(self.upper));
            }
            self.heap.pop();
            self.pairs += 1;
            let split_first = self.divisible(a) && (!self.divisible(b) || self.size(a) >= self.size(b));
            if split_first {
                for child in self.children(body, a)? {
                    self.offer(body, child, b, lower);
                }
            } else if self.divisible(b) {
                for child in self.children(body, b)? {
                    self.offer(body, a, child, lower);
                }
            } else {
                self.floor = self.floor.min(lower);
            }
        }
        self.report();
        Ok(None)
    }

    /// 📈️ The share of the search behind it, never falling: how far the bounds have closed on a logarithmic scale, or the
    /// share of the pair budget spent, whichever is further.
    pub fn progress(&self) -> f32 {
        if self.done.is_some() { 1.0 } else { self.reported as f32 }
    }

    fn report(&mut self) {
        let (lower, upper) = self.bounds_so_far();
        let gap = upper - lower;
        let mut share = self.pairs as f64 / PAIR_BUDGET as f64;
        if gap.is_finite() && gap > self.tolerance {
            self.opening = self.opening.max(gap);
            if self.opening > gap {
                share = share.max((self.opening / gap).ln() / (self.opening / self.tolerance).ln());
            }
        }
        self.reported = self.reported.max(share.min(0.999));
    }

    /// 🎟️ The most the retained tables of the search can reallocate to in one turn.
    pub fn growth_bytes(&self) -> usize {
        2 * (self.nodes.capacity() * std::mem::size_of::<Node>() + self.heap.capacity() * std::mem::size_of::<Reverse<(u64, usize, usize)>>())
    }

    /// 🔭️ The bounds proven so far.
    pub fn bounds_so_far(&self) -> (f64, f64) {
        let lower = self.heap.peek().map_or(self.floor, |Reverse((bits, ..))| f64::from_bits(*bits).min(self.floor));
        (lower.min(self.upper), self.upper)
    }

    /// 🪆️ A point of one operand inside a solid of the other: the separation of nested shapes is zero.
    fn nested(&self, body: &Body) -> Result<Option<Pnt3>, KernelError> {
        use semio_framework_3d_brep_representation::contract::PointClassification;
        for side in 0..2 {
            let (inner, outer) = (&self.operands[side], &self.operands[1 - side]);
            if outer.solids.is_empty() {
                continue;
            }
            let mut seeds = Vec::new();
            for &solid in &inner.solids {
                for shell in body.solid_shells(solid) {
                    seeds.extend(body.shell_faces(shell).into_iter().flat_map(|face| body.face_coedges(face)).find_map(|coedge| body.coedge_endpoints(coedge)).map(|(vertex, _)| vertex));
                }
            }
            if inner.solids.is_empty() {
                seeds.extend(inner.vertices.iter().copied());
                seeds.extend(inner.edges.iter().filter_map(|&edge| body.edges.get(edge)).map(|edge| edge.v0));
            }
            let mut points: Vec<Pnt3> = seeds.into_iter().filter_map(|vertex| body.vertices.get(vertex)).map(|vertex| vertex.position).collect();
            points.extend(inner.curves.iter().map(|(curve, range)| curve.eval(range.0)));
            for point in points {
                for &solid in &outer.solids {
                    if matches!(crate::classification::point_in_solid(body, solid, point, self.tolerance)?, PointClassification::Inside) {
                        return Ok(Some(point));
                    }
                }
            }
        }
        Ok(None)
    }

    fn finish(&mut self, body: &Body, lower: f64) -> Result<Option<Separation>, KernelError> {
        if !self.upper.is_finite() {
            return Err(refused("no pair of points was found", "es wurde kein Punktepaar gefunden"));
        }
        let (mut lower, mut upper, mut a, mut b) = (lower, self.upper, self.witness.0, self.witness.1);
        if upper <= self.tolerance {
            (lower, upper, b) = (0.0, 0.0, a);
        } else if let Some(point) = self.nested(body)? {
            (lower, upper, a, b) = (0.0, 0.0, point, point);
        }
        self.heap.clear();
        self.done = Some(Separation { lower, upper, tolerance: self.tolerance, point_a: a.to_array(), point_b: b.to_array() });
        Ok(self.done)
    }

    /// 🏁️ Runs the search to its end.
    pub fn run(mut self, body: &Body) -> Result<Separation, KernelError> {
        loop {
            if let Some(separation) = self.step(body, 4096)? {
                return Ok(separation);
            }
        }
    }
}

/// 🧮️ Gaussian elimination with partial pivoting of an augmented system.
fn solve(mut matrix: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let count = matrix.len();
    for column in 0..count {
        let pivot = (column..count).max_by(|&i, &j| matrix[i][column].abs().total_cmp(&matrix[j][column].abs()))?;
        matrix.swap(column, pivot);
        if matrix[column][column] == 0.0 || !matrix[column][column].is_finite() {
            return None;
        }
        for row in 0..count {
            if row != column {
                let factor = matrix[row][column] / matrix[column][column];
                for k in column..=count {
                    matrix[row][k] -= factor * matrix[column][k];
                }
            }
        }
    }
    Some((0..count).map(|row| matrix[row][count] / matrix[row][row]).collect())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
