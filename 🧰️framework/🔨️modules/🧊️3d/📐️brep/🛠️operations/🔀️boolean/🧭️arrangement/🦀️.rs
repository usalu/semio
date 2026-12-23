//! 🧭️ Planar-map face splitting for the boolean imprint engine: one face's boundary rings and the imprint pieces queued on it are
//! one graph in the face's `(u, v)` chart, the faces of that graph are traced by the rotation of tangent directions at every node,
//! and the traced cycles become the loops of the replacement faces. One algorithm serves every surface kind, so a pole, a cone
//! apex, a periodic seam, a face that already carries holes and a closed imprint are all just nodes and edges of the same map.
//!
//! Chart conventions: a pole (or apex) is a boundary LINE of the chart, so one vertex stands for many nodes, one per `u` it is
//! attached at; a seam is one edge whose two sides are the same region, so the cycles on its two sides are one face.

use std::collections::{HashMap, HashSet};
use semio_framework_3d_brep_curve::curve_ops::closest_parameter;
use semio_framework_3d_brep_queries::bounding_volume::face_aabb;
use semio_framework_3d_brep_queries::classification::{point_in_face_uv, point_in_face_uv_closure};
use semio_framework_3d_brep_curve::Curve2;
use semio_framework_3d_brep_intersect::IntCurve;
use semio_framework_3d_brep_representation::arena::{ArenaId, CoedgeId, Curve2Id, EdgeId, FaceId, LoopId, SolidId, VertexId};
use semio_framework_3d_brep_representation::error::{BooleanError, KernelError, ValidationIssue};
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};

#[path = "📌️clip-endpoint-snapping/🦀️.rs"]
pub mod clip_endpoint_snapping;
#[path = "✂️scoping-and-clip-curves/🦀️.rs"]
mod scoping_and_clip_curves;
pub use scoping_and_clip_curves::{clip_intcurve_to_faces, curve3_extent, intcurve_finite_bracket, issues_scoped_to_new_solids, nearest_boundary_curve, nearest_transversal_boundary_curve, outer_boundary_curves, point_in_face_uv_periodic};
use semio_framework_3d_brep_representation::arena::Curve3Id;
use {semio_framework_3d_brep_construction::euler::{add_face, split_edge_with_vertex}, semio_framework_3d_brep_representation::topology::make_loop};
use semio_framework_3d_brep_curve::curve_ops::{interpolate_curve, ParamMethod};
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_vector::matrix::Frame3;
use semio_framework_3d_brep_surface::surface_ops::closest_uv;
use std::f64::consts::{PI, TAU};

const NO_POLE: i64 = i64::MIN;
const TANGENT_EPSILON: f64 = 1e-9;
const FIT_SAMPLE_LIMIT: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct NodeKey(u32, i64, i8, i8);

/// 🧭️ The parameter chart of one face's surface: its periods and its degenerate (collapsed) boundary lines.
struct Chart {
    surface: Surface,
    u_period: Option<f64>,
    v_period: Option<f64>,
}

impl Chart {
    fn new(surface: Surface) -> Self {
        let (u_period, v_period) = (surface.is_u_periodic().then_some(TAU), surface.is_v_periodic().then_some(TAU));
        Self { surface, u_period, v_period }
    }

    fn canonical_u(&self, u: f64) -> f64 {
        match self.u_period {
            Some(period) => {
                let reduced = u - (u / period).floor() * period;
                if period - reduced < 1e-9 { 0.0 } else { reduced }
            }
            None => u,
        }
    }

    fn key(&self, vertex: VertexId, uv: Pnt2) -> NodeKey {
        if self.surface.is_degenerate_uv(uv.x, uv.y) {
            NodeKey(vertex.raw_index(), (self.canonical_u(uv.x) * 1e7).round() as i64, 0, 0)
        } else {
            NodeKey(vertex.raw_index(), NO_POLE, 0, 0)
        }
    }

    /// 🧭️ Which copy of a seam a chart point on it is: `+1` for the low side of the period (the region lies towards higher values), `-1` for the high side, `0` away from any seam. `outgoing` is the direction a half leaves the node and `travel` the direction it moves along its own p-curve; a half running along the seam is told apart by `travel`, which keeps the region on its left.
    fn seam_sides(&self, uv: (f64, f64), outgoing: (f64, f64), travel: (f64, f64)) -> (i8, i8) {
        let on_seam = |value: f64, period: Option<f64>| period.is_some_and(|p| ((value / p) - (value / p).round()).abs() * p < 1e-7);
        let u_side = if on_seam(uv.0, self.u_period) { if outgoing.0 > 1e-9 { 1 } else if outgoing.0 < -1e-9 { -1 } else if travel.1 > 0.0 { -1 } else { 1 } } else { 0 };
        let v_side = if on_seam(uv.1, self.v_period) { if outgoing.1 > 1e-9 { 1 } else if outgoing.1 < -1e-9 { -1 } else if travel.0 > 0.0 { 1 } else { -1 } } else { 0 };
        (u_side, v_side)
    }

    fn shift_towards(&self, reference: (f64, f64), uv: (f64, f64)) -> (f64, f64) {
        let along = |period: Option<f64>, target: f64, raw: f64| period.map_or(0.0, |p| ((target - raw) / p).round() * p);
        (along(self.u_period, reference.0, uv.0), along(self.v_period, reference.1, uv.1))
    }
}

/// 🧭️ One traversal of one edge inside the face: a boundary coedge, or one direction of an imprint piece.
#[derive(Clone)]
struct Half {
    edge: EdgeId,
    forward: bool,
    pcurve: Curve2Id,
    prange: (f64, f64),
    from: usize,
    to: usize,
    start: (f64, f64),
    end: (f64, f64),
    twin: Option<usize>,
    seam: bool,
}

struct Graph {
    chart: Chart,
    pcurves: HashMap<Curve2Id, Curve2>,
    nodes: HashMap<NodeKey, usize>,
    keys: Vec<NodeKey>,
    halves: Vec<Half>,
    outgoing: Vec<Vec<usize>>,
}

/// 🧭️ A closed cycle of halves with the period shifts that make its p-curves one continuous polygon.
struct Ring {
    halves: Vec<usize>,
    shifts: Vec<(f64, f64)>,
    polygon: Vec<(f64, f64)>,
    area: f64,
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn normalize(angle: f64) -> f64 {
    let reduced = angle - (angle / TAU).floor() * TAU;
    if reduced >= TAU { 0.0 } else { reduced }
}

impl Graph {
    fn node(&mut self, vertex: VertexId, uv: (f64, f64), (outgoing, travel): ((f64, f64), (f64, f64))) -> usize {
        let mut key = self.chart.key(vertex, Pnt2::new(uv.0, uv.1));
        if key.1 == NO_POLE {
            (key.2, key.3) = self.chart.seam_sides(uv, outgoing, travel);
        }
        let next = self.nodes.len();
        let index = *self.nodes.entry(key).or_insert(next);
        if index == self.outgoing.len() {
            self.outgoing.push(Vec::new());
            self.keys.push(key);
        }
        index
    }

    fn add_half(&mut self, body: &Body, edge: EdgeId, forward: bool, pcurve: Curve2Id, prange: (f64, f64)) -> Result<usize, KernelError> {
        let data = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity(format!("edge {edge} [add_half]")))?;
        let curve = self.pcurves.get(&pcurve).ok_or_else(|| KernelError::MissingEntity(format!("curve2 {pcurve}")))?;
        let (t_start, t_end) = if forward { prange } else { (prange.1, prange.0) };
        let (a, b) = (curve.eval(t_start), curve.eval(t_end));
        let (v_start, v_end) = if forward { (data.v0, data.v1) } else { (data.v1, data.v0) };
        let (start, end) = ((a.x, a.y), (b.x, b.y));
        let sense = if t_end >= t_start { 1.0 } else { -1.0 };
        let reach = 1e-3 * (t_end - t_start).abs().max(1e-9);
        let leaving = |t: f64, along: f64| {
            let d = curve.d1(t);
            let (mut x, mut y) = (d.x * along, d.y * along);
            let size = x.hypot(y);
            if size < 1e-14 || x.abs() < 1e-6 * size {
                let (here, there) = (curve.eval(t), curve.eval(t + along * reach));
                if size < 1e-14 {
                    y = there.y - here.y;
                }
                x = there.x - here.x;
            }
            (x, y)
        };
        let (out_start, out_end) = (leaving(t_start, sense), leaving(t_end, -sense));
        let from = self.node(v_start, start, (out_start, out_start));
        let to = self.node(v_end, end, (out_end, (-out_end.0, -out_end.1)));
        let index = self.halves.len();
        self.halves.push(Half { edge, forward, pcurve, prange, from, to, start, end, twin: None, seam: false });
        self.outgoing[from].push(index);
        Ok(index)
    }

    /// 🧭️ Direction angle and signed curvature of `half` leaving its start (`at_end == false`) or leaving its end backwards.
    fn leave(&self, half: &Half, at_end: bool) -> (f64, f64) {
        let curve = &self.pcurves[&half.pcurve];
        let (t_start, t_end) = if half.forward { half.prange } else { (half.prange.1, half.prange.0) };
        let direction = if t_end >= t_start { 1.0 } else { -1.0 };
        let (t, sign) = if at_end { (t_end, -direction) } else { (t_start, direction) };
        let mut d1 = curve.d1(t);
        d1 = Vec2::new(d1.x * sign, d1.y * sign);
        if d1.x.hypot(d1.y) < 1e-14 {
            let probe = curve.eval(t + sign * 1e-4 * (t_end - t_start).abs().max(1e-9));
            let here = curve.eval(t);
            d1 = Vec2::new(probe.x - here.x, probe.y - here.y);
        }
        let d2 = curve.d2(t);
        let speed = d1.x.hypot(d1.y).max(1e-300);
        (normalize(d1.y.atan2(d1.x)), (d1.x * d2.y - d1.y * d2.x) / (speed * speed * speed))
    }

    /// 🧭️ The successor of `half` when it ends on a cone apex: the apex is a chart line, not a point, so the rotation there is read along it — the region lies on the increasing-azimuth side of a ruling that runs down into the apex, so the walk continues up the ruling at the next larger azimuth (a full turn when it is the only one, which closes the seam).
    fn next_around_apex(&self, half: &Half) -> Option<usize> {
        if !matches!(self.chart.surface, Surface::Cone { .. }) {
            return None;
        }
        let at = self.keys[half.to];
        if at.1 == NO_POLE {
            return None;
        }
        let azimuth = |key: NodeKey| key.1 as f64 / 1e7;
        let arrival = azimuth(at);
        let mut best: Option<(f64, usize)> = None;
        for (node, key) in self.keys.iter().enumerate() {
            if key.0 != at.0 || key.1 == NO_POLE {
                continue;
            }
            for &candidate in &self.outgoing[node] {
                let mut turn = (azimuth(*key) - arrival).rem_euclid(TAU);
                if turn < 1e-6 || TAU - turn < 1e-6 || Some(candidate) == half.twin {
                    turn = TAU;
                }
                if best.is_none_or(|(d, _)| turn < d) {
                    best = Some((turn, candidate));
                }
            }
        }
        best.map(|(_, candidate)| candidate)
    }

    /// 🧭️ The half that follows `index` around its face: the first one met turning clockwise from the way back, and of several that leave in the same direction (a circle touching a straight edge, two curves tangent at a node) the one that curves most to the left, since it lies the farthest anticlockwise just past the node.
    fn next(&self, index: usize) -> Option<usize> {
        let half = &self.halves[index];
        if let Some(chosen) = self.next_around_apex(half) {
            return Some(chosen);
        }
        let (reference, reference_curvature) = self.leave(half, true);
        let mut best: Option<(f64, f64, usize)> = None;
        for &candidate in &self.outgoing[half.to] {
            let (angle, curvature) = self.leave(&self.halves[candidate], false);
            let mut delta = normalize(reference - angle);
            if Some(candidate) == half.twin {
                delta = 2.0 * TAU;
            } else if delta < TANGENT_EPSILON || delta > TAU - TANGENT_EPSILON {
                delta = if curvature < reference_curvature { 1e-10 * (1.0 + (reference_curvature - curvature).abs()) } else { TAU - 1e-10 * (1.0 + (curvature - reference_curvature).abs()) };
            }
            if best.is_none_or(|(d, k, _)| delta < d - TANGENT_EPSILON || ((delta - d).abs() <= TANGENT_EPSILON && curvature > k)) {
                best = Some((delta, curvature, candidate));
            }
        }
        best.map(|(.., candidate)| candidate)
    }

    fn trace(&self) -> Result<Vec<Vec<usize>>, KernelError> {
        let mut visited = vec![false; self.halves.len()];
        let mut cycles = Vec::new();
        for start in 0..self.halves.len() {
            if visited[start] {
                continue;
            }
            let mut cycle = Vec::new();
            let mut cursor = start;
            loop {
                visited[cursor] = true;
                cycle.push(cursor);
                cursor = self.next(cursor).ok_or_else(|| KernelError::Boolean(BooleanError::ImprintFailed(format!("imprint graph has a dead-end node after half {cursor} on a {}:{} nodes {:?}", format!("{:?}", self.chart.surface).split([' ', '{']).next().unwrap_or("surface"), self.halves.iter().enumerate().map(|(i, h)| format!(" #{i}:e{} {}{}->{} ({:.2},{:.2})->({:.2},{:.2}) twin {:?}", h.edge, if h.forward { '+' } else { '-' }, h.from, h.to, h.start.0, h.start.1, h.end.0, h.end.1, h.twin)).collect::<String>(), self.keys))))?;
                if cursor == start {
                    break;
                }
                if visited[cursor] {
                    let listing = self.halves.iter().enumerate().map(|(i, h)| format!(" #{i}:e{} {}{}->{} ({:.2},{:.2})->({:.2},{:.2}) twin {:?} out {:.3} in {:.3}", h.edge, if h.forward { '+' } else { '-' }, h.from, h.to, h.start.0, h.start.1, h.end.0, h.end.1, h.twin, self.leave(h, false).0, self.leave(h, true).0)).collect::<String>();
                    return Err(KernelError::Boolean(BooleanError::ImprintFailed(format!("imprint graph cycle re-entered itself at half {cursor} from start {start} path {cycle:?} on a {}:{listing} nodes {:?}", format!("{:?}", self.chart.surface).split([' ', '{']).next().unwrap_or("surface"), { let mut nodes: Vec<(usize, u32, i8, i8)> = self.nodes.iter().map(|(k, &i)| (i, k.0, k.2, k.3)).collect(); nodes.sort(); nodes }))));
                }
            }
            cycles.push(cycle);
        }
        Ok(cycles)
    }

    /// 🧭️ Joins the cycles that touch the two sides of one seam edge: a seam bounds nothing, so both sides are one face.
    fn merge_across_seams(&self, mut cycles: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
        loop {
            let owner = |cycles: &Vec<Vec<usize>>, half: usize| cycles.iter().position(|cycle| cycle.contains(&half));
            let pair = (0..self.halves.len()).find_map(|h| {
                let half = &self.halves[h];
                let twin = half.twin.filter(|_| half.seam && h < half.twin.unwrap_or(0))?;
                let (x, y) = (owner(&cycles, h)?, owner(&cycles, twin)?);
                (x != y).then_some((h, twin, x, y))
            });
            let Some((h, twin, x, y)) = pair else { return cycles };
            let (cycle_x, cycle_y) = (cycles[x].clone(), cycles[y].clone());
            let (px, py) = (cycle_x.iter().position(|&i| i == h).unwrap_or(0), cycle_y.iter().position(|&i| i == twin).unwrap_or(0));
            let mut merged: Vec<usize> = cycle_x[..px].to_vec();
            merged.extend_from_slice(&cycle_y[py + 1..]);
            merged.extend_from_slice(&cycle_y[..py]);
            merged.extend_from_slice(&cycle_x[px + 1..]);
            let (low, high) = (x.min(y), x.max(y));
            cycles.remove(high);
            cycles[low] = merged;
        }
    }

    fn ring(&self, body: &Body, halves: Vec<usize>) -> Result<Ring, KernelError> {
        let mut shifts = Vec::with_capacity(halves.len());
        let mut polygon: Vec<(f64, f64)> = Vec::new();
        let mut cursor: Option<(f64, f64)> = None;
        let mut previous: Option<&Half> = None;
        for &index in &halves {
            let half = &self.halves[index];
            let shift = cursor.map_or((0.0, 0.0), |target| match (self.chart.u_period, previous) {
                (Some(period), Some(before)) if self.chart.surface.is_degenerate_uv(target.0, target.1) && (before.end.0 - before.start.0).abs() < 1e-9 && (half.end.0 - half.start.0).abs() < 1e-9 => {
                    let ahead = (half.start.0 - target.0).rem_euclid(period);
                    (target.0 + if ahead < 1e-9 { period } else { ahead } - half.start.0, self.chart.shift_towards(target, half.start).1)
                }
                _ => self.chart.shift_towards(target, half.start),
            });
            let (t_start, t_end) = if half.forward { half.prange } else { (half.prange.1, half.prange.0) };
            let curve = &self.pcurves[&half.pcurve];
            const SAMPLES: usize = 64;
            for k in 0..SAMPLES {
                let p = curve.eval(t_start + (t_end - t_start) * k as f64 / SAMPLES as f64);
                polygon.push((p.x + shift.0, p.y + shift.1));
            }
            cursor = Some((half.end.0 + shift.0, half.end.1 + shift.1));
            previous = Some(half);
            shifts.push(shift);
        }
        let (first, last) = (polygon.first().copied().unwrap_or((0.0, 0.0)), cursor.unwrap_or((0.0, 0.0)));
        let scale = polygon.iter().fold(1.0f64, |m, p| m.max(p.0.abs()).max(p.1.abs()));
        if (first.0 - last.0).abs() > 1e-6 * scale || (first.1 - last.1).abs() > 1e-6 * scale {
            return Err(KernelError::Boolean(BooleanError::ImprintFailed(format!("a traced boundary does not close in the face's parameter chart (gap {:.3e}, {:.3e}; {} half-edge(s) on a {})", last.0 - first.0, last.1 - first.1, halves.len(), format!("{:?}", self.chart.surface).split([' ', '{']).next().unwrap_or("surface"))
                + &halves.iter().take(6).map(|&h| { let half = &self.halves[h]; format!(" [{} {}{}->{} ({:.3},{:.3})->({:.3},{:.3}) shift {:?} v0={:?} v1={:?} keys {:?}->{:?}]", half.edge, if half.forward { '+' } else { '-' }, half.from, half.to, half.start.0, half.start.1, half.end.0, half.end.1, shifts.get(halves.iter().position(|&x| x == h).unwrap_or(0)), body.edges.get(half.edge).and_then(|e| body.vertices.get(e.v0)).map(|v| (v.position.x as f32, v.position.y as f32, v.position.z as f32)), body.edges.get(half.edge).and_then(|e| body.vertices.get(e.v1)).map(|v| (v.position.x as f32, v.position.y as f32, v.position.z as f32)), self.keys[half.from], self.keys[half.to]) }).collect::<String>())));
        }
        let area = 0.5 * polygon.iter().enumerate().map(|(i, p)| { let q = polygon[(i + 1) % polygon.len()]; p.0 * q.1 - q.0 * p.1 }).sum::<f64>();
        Ok(Ring { halves, shifts, polygon, area })
    }

    fn contains(&self, ring: &Ring, point: (f64, f64)) -> bool {
        let shifts = |period: Option<f64>| -> Vec<f64> { period.map_or(vec![0.0], |p| vec![-p, 0.0, p]) };
        for du in shifts(self.chart.u_period) {
            for dv in shifts(self.chart.v_period) {
                let (x, y) = (point.0 + du, point.1 + dv);
                let mut inside = false;
                let n = ring.polygon.len();
                for i in 0..n {
                    let (a, b) = (ring.polygon[i], ring.polygon[(i + 1) % n]);
                    if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
                        inside = !inside;
                    }
                }
                if inside {
                    return true;
                }
            }
        }
        false
    }
}

/// 🧭️ The p-curve of boundary coedge `edge` when the coedge carries none: a uniform-parameter fit on `surface`. A closed edge that winds against the chart (a circle run opposite to its surface's angle) is lifted into the chart's own window `[0, 2π]` like every primitive's boundary, so a loop through a pole or apex finds its seam halves at the periods the polygon walk expects.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn fitted_pcurve(surface: &Surface, curve: &Curve3, (t0, t1): (f64, f64), tol: f64) -> (Curve2, (f64, f64)) {
    if let (Surface::Plane { frame }, Curve3::Line { origin, dir }) = (surface, curve) {
        let (o, d) = (frame.to_local(*origin), frame.to_local_vector(*dir));
        return (Curve2::Line { origin: Pnt2::new(o.x, o.y), dir: Vec2::new(d.x, d.y) }, (t0, t1));
    }
    if let Surface::Plane { frame } = surface {
        if let Some(exact) = planar_conic_pcurve(frame, curve, (t0, t1)) {
            return exact;
        }
    }
    let domain = surface.domain();
    let mut samples = 8usize;
    loop {
        let params: Vec<f64> = (0..=samples).map(|i| i as f64 / samples as f64).collect();
        let mut uv: Vec<(f64, f64, bool)> = params
            .iter()
            .map(|&s| {
                let found = closest_uv(surface, domain, curve.eval(t0 + (t1 - t0) * s), tol.min(1e-12));
                (found.u, found.v, surface.is_degenerate_uv(found.u, found.v))
            })
            .collect();
        if let Some(anchor) = uv.iter().position(|p| !p.2) {
            for i in (0..anchor).rev() {
                uv[i].0 = uv[i + 1].0;
            }
            for i in anchor + 1..uv.len() {
                if uv[i].2 {
                    uv[i].0 = uv[i - 1].0;
                }
            }
        }
        for i in 1..uv.len() {
            if surface.is_u_periodic() {
                uv[i].0 = unwrap_to(uv[i - 1].0, uv[i].0);
            }
            if surface.is_v_periodic() {
                uv[i].1 = unwrap_to(uv[i - 1].1, uv[i].1);
            }
        }
        for (axis, periodic) in [(0usize, surface.is_u_periodic()), (1, surface.is_v_periodic())] {
            let value = |p: &(f64, f64, bool)| if axis == 0 { p.0 } else { p.1 };
            let (low, high) = uv.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(value(p)), hi.max(value(p))));
            if periodic && high - low >= TAU * (1.0 - 1e-9) && low < -1e-9 {
                let lift = ((-low) / TAU - 1e-9).ceil() * TAU;
                uv.iter_mut().for_each(|p| if axis == 0 { p.0 += lift } else { p.1 += lift });
            }
        }
        let points: Vec<Pnt3> = uv.iter().map(|p| Pnt3::new(p.0, p.1, 0.0)).collect();
        if let Some(fit) = interpolate_curve(&points, 3, ParamMethod::Uniform, None, false) {
            let pcurve = Curve2::Nurbs { knots: fit.knots.clone(), controls: fit.controls.iter().map(|p| Pnt2::new(p.x, p.y)).collect(), weights: fit.weights.clone() };
            let (lo, hi) = pcurve.domain();
            let mut worst = 0.0f64;
            for i in 0..samples {
                for k in 1..=4 {
                    let s = (i as f64 + k as f64 / 5.0) / samples as f64;
                    let p = pcurve.eval(lo + (hi - lo) * s);
                    worst = worst.max(surface.eval(p.x, p.y).distance(curve.eval(t0 + (t1 - t0) * s)));
                }
            }
            if worst <= tol || samples >= FIT_SAMPLE_LIMIT {
                return (pcurve, (lo, hi));
            }
        }
        samples *= 2;
    }
}

/// 🧭️ The EXACT p-curve of a circle or ellipse lying in the plane `frame`: the conic's image in the plane's chart is the ellipse `c + cos t · A + sin t · B` over the very parameter `t` of the 3D curve, so the same-parameter law holds identically and the tangent at every point (which decides the rotation order of a circle that touches a straight boundary edge, where a fitted interpolation errs by the fit tolerance) is exact. A reflected chart runs the ellipse backwards, which the parameter `-t` over the reversed range expresses.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn planar_conic_pcurve(frame: &Frame3, curve: &Curve3, (t0, t1): (f64, f64)) -> Option<(Curve2, (f64, f64))> {
    let (origin, x, y) = match curve {
        Curve3::Circle { frame, radius } => (frame.origin, frame.x * *radius, frame.y * *radius),
        Curve3::Ellipse { frame, major_radius, minor_radius } => (frame.origin, frame.x * *major_radius, frame.y * *minor_radius),
        _ => return None,
    };
    let (center, a, b) = (frame.to_local(origin), frame.to_local_vector(x), frame.to_local_vector(y));
    let scale = a.norm().max(b.norm());
    if center.z.abs() > 1e-9 * scale.max(1.0) || a.z.abs() > 1e-9 * scale || b.z.abs() > 1e-9 * scale {
        return None;
    }
    let (a2, b2) = (Vec2::new(a.x, a.y), Vec2::new(b.x, b.y));
    let reflected = a2.perp().x * b2.x + a2.perp().y * b2.y < 0.0;
    let conic = Curve2::Ellipse { center: Pnt2::new(center.x, center.y), x_axis: a2, major_radius: a2.norm(), minor_radius: b2.norm() };
    Some(if reflected { (conic, (-t0, -t1)) } else { (conic, (t0, t1)) })
}

/// 🔀 One clipped piece of an intersection curve queued for imprint on one original face: `edge_id` is shared verbatim between the
/// two originating faces' queues (built once, used twice), so the two resulting halves share topology, not just geometry.
/// `pcurve_id` over `prange` is this face's own p-curve of that edge, in the edge's own order.
#[derive(Clone, Copy)]
pub struct Pending {
    pub edge_id: EdgeId,
    pub pcurve_id: Curve2Id,
    pub prange: (f64, f64),
    /// ✂️ A marker, not a piece: the imprint runs along this seam edge of the face, so the face must be cut open there instead of merged across it.
    pub cut_only: bool,
}

semio_framework_value::artifact_retire_leaf!(Pending);

/// 🧭️ Unwraps the periodic angle `u` to the branch nearest `prev`.
pub fn unwrap_to(prev: f64, u: f64) -> f64 {
    let tau = std::f64::consts::TAU;
    let diff = u - prev;
    prev + diff - tau * ((diff + std::f64::consts::PI) / tau).floor()
}

/// 🧭️ An existing boundary edge that splitting a face cut in two: the old id (now dead), its two replacements and the fraction of its range the cut fell at, so every imprint piece still queued on the old edge can be re-pointed.
#[derive(Clone, Copy)]
pub struct EdgeSplit {
    pub old: EdgeId,
    pub first: EdgeId,
    pub second: EdgeId,
    pub fraction: f64,
}

/// 🧭️ [`split_edge_with_vertex`] that remembers the cut.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn record_split(body: &mut Body, edge: EdgeId, t: f64, vertex: VertexId, rec: &mut OpRecorder, splits: &mut Vec<EdgeSplit>) {
    let range = body.edges.get(edge).map(|e| e.range);
    let (first, second) = split_edge_with_vertex(body, edge, t, vertex, rec);
    if let Some((lo, hi)) = range {
        splits.push(EdgeSplit { old: edge, first, second, fraction: (t - lo) / (hi - lo) });
    }
}

/// 🧭️ Makes `vertex` (the end of a queued piece, at chart point `uv`) a vertex of the face's boundary when it lies on that boundary.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn attach_to_boundary(body: &mut Body, face: FaceId, chart: &Chart, vertex: VertexId, uv: Pnt2, tol: f64, rec: &mut OpRecorder, splits: &mut Vec<EdgeSplit>) -> Result<(), KernelError> {
    let linear = tol.max(1e-9);
    let key = chart.key(vertex, uv);
    let position = body.vertices.get(vertex).ok_or_else(|| KernelError::MissingEntity(format!("vertex {vertex}")))?.position;
    let coedges: Vec<CoedgeId> = body.face_coedges(face);
    for &cid in &coedges {
        let Some((a, b)) = body.coedge_endpoints(cid) else { continue };
        let Some(coedge) = body.coedges.get(cid) else { continue };
        let Some(pcurve) = coedge.pcurve.and_then(|id| body.curves2.get(id)) else { continue };
        let (t_start, t_end) = if coedge.forward { coedge.prange } else { (coedge.prange.1, coedge.prange.0) };
        let (pa, pb) = (pcurve.eval(t_start), pcurve.eval(t_end));
        if chart.key(a, pa) == key || chart.key(b, pb) == key {
            return Ok(());
        }
    }
    if chart.surface.is_degenerate_uv(uv.x, uv.y) {
        for &cid in &coedges {
            let Some(coedge) = body.coedges.get(cid).cloned() else { continue };
            let Some(edge) = body.edges.get(coedge.edge).cloned() else { continue };
            let Some(pcurve) = coedge.pcurve.and_then(|id| body.curves2.get(id)).cloned() else { continue };
            if edge.v0 != vertex || edge.v1 != vertex || !body.vertices.get(edge.v0).is_some_and(|v| v.position.distance(position) <= linear) {
                continue;
            }
            let (u_a, u_b) = (pcurve.eval(coedge.prange.0).x, pcurve.eval(coedge.prange.1).x);
            let (low, high) = (u_a.min(u_b), u_a.max(u_b));
            let Some(period) = chart.u_period else { continue };
            for k in -2i32..=2 {
                let u = uv.x + f64::from(k) * period;
                if u > low + 1e-9 && u < high - 1e-9 {
                    let s = (u - u_a) / (u_b - u_a);
                    let t = edge.range.0 + (edge.range.1 - edge.range.0) * s;
                    record_split(body, coedge.edge, t, vertex, rec, splits);
                    return Ok(());
                }
            }
        }
        return Ok(());
    }
    let mut best: Option<(EdgeId, f64, f64)> = None;
    for &cid in &coedges {
        let Some(coedge) = body.coedges.get(cid) else { continue };
        let Some(edge) = body.edges.get(coedge.edge) else { continue };
        let Some(curve) = body.curves3.get(edge.curve) else { continue };
        if edge.v0 == edge.v1 && curve.eval(edge.range.0).distance(curve.eval(0.5 * (edge.range.0 + edge.range.1))) <= linear {
            continue;
        }
        let hit = closest_parameter(curve, edge.range, position, linear);
        let span = edge.range.1 - edge.range.0;
        let inside = hit.t > edge.range.0 + 1e-12 * span.abs().max(1.0) && hit.t < edge.range.1 - 1e-12 * span.abs().max(1.0);
        if inside && hit.distance <= linear * 10.0 && best.is_none_or(|(_, _, d)| hit.distance < d) {
            best = Some((coedge.edge, hit.t, hit.distance));
        }
    }
    if let Some((edge, t, _)) = best {
        record_split(body, edge, t, vertex, rec, splits);
    }
    Ok(())
}

/// 🧭️ Replaces `face` by the faces its boundary rings and the imprint `pieces` queued on it partition it into; the first is `face`
/// itself. A face without pieces is returned untouched.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn split_face(body: &mut Body, face: FaceId, pieces: &[Pending], tol: f64, rec: &mut OpRecorder, splits: &mut Vec<EdgeSplit>) -> Result<Vec<FaceId>, KernelError> {
    let cut_seams: HashSet<Curve3Id> = pieces.iter().filter(|piece| piece.cut_only).filter_map(|piece| body.edges.get(piece.edge_id).map(|edge| edge.curve)).collect();
    let mut placed: Vec<(EdgeId, Pnt2)> = Vec::new();
    let mut pieces: Vec<Pending> = pieces.iter().copied().filter(|piece| !piece.cut_only).collect();
    pieces.retain(|piece| {
        let Some(pcurve) = body.curves2.get(piece.pcurve_id) else { return true };
        let middle = pcurve.eval(0.5 * (piece.prange.0 + piece.prange.1));
        let repeated = placed.iter().any(|&(edge, at)| edge == piece.edge_id && (at.x - middle.x).hypot(at.y - middle.y) <= 1e-7);
        placed.push((piece.edge_id, middle));
        !repeated
    });
    let pieces = pieces.as_slice();
    if pieces.is_empty() && cut_seams.is_empty() {
        return Ok(vec![face]);
    }
    let face_data = body.faces.get(face).ok_or_else(|| KernelError::MissingEntity(format!("face {face}")))?.clone();
    let surface = body.surfaces.get(face_data.surface).ok_or_else(|| KernelError::MissingEntity(format!("surface {}", face_data.surface)))?.clone();
    let chart = Chart::new(surface.clone());
    ensure_boundary_pcurves(body, face, &surface, tol)?;
    for piece in pieces {
        let edge = body.edges.get(piece.edge_id).ok_or_else(|| KernelError::MissingEntity(format!("edge {} [piece]", piece.edge_id)))?.clone();
        let pcurve = body.curves2.get(piece.pcurve_id).ok_or_else(|| KernelError::MissingEntity(format!("curve2 {}", piece.pcurve_id)))?.clone();
        attach_to_boundary(body, face, &chart, edge.v0, pcurve.eval(piece.prange.0), tol, rec, splits)?;
        attach_to_boundary(body, face, &chart, edge.v1, pcurve.eval(piece.prange.1), tol, rec, splits)?;
    }
    let mut graph = Graph { chart, pcurves: HashMap::new(), nodes: HashMap::new(), keys: Vec::new(), halves: Vec::new(), outgoing: Vec::new() };
    let mut boundary: Vec<usize> = Vec::new();
    for loop_id in face_data.outer.into_iter().chain(face_data.inners.iter().copied()) {
        for cid in body.loop_coedges(loop_id) {
            let coedge = body.coedges.get(cid).ok_or_else(|| KernelError::MissingEntity(format!("coedge {cid}")))?.clone();
            let pcurve = coedge.pcurve.ok_or_else(|| KernelError::Operation(format!("coedge {cid} has no p-curve")))?;
            graph.pcurves.insert(pcurve, body.curves2.get(pcurve).ok_or_else(|| KernelError::MissingEntity(format!("curve2 {pcurve}")))?.clone());
            boundary.push(graph.add_half(body, coedge.edge, coedge.forward, pcurve, coedge.prange)?);
        }
    }
    for (a, &x) in boundary.iter().enumerate() {
        for &y in &boundary[a + 1..] {
            if !body.edges.get(graph.halves[x].edge).is_some_and(|edge| cut_seams.contains(&edge.curve)) && graph.halves[x].edge == graph.halves[y].edge && graph.halves[x].forward != graph.halves[y].forward && graph.halves[x].twin.is_none() && graph.halves[y].twin.is_none() {
                graph.halves[x].twin = Some(y);
                graph.halves[y].twin = Some(x);
                graph.halves[x].seam = true;
                graph.halves[y].seam = true;
            }
        }
    }
    for piece in pieces {
        graph.pcurves.insert(piece.pcurve_id, body.curves2.get(piece.pcurve_id).ok_or_else(|| KernelError::MissingEntity(format!("curve2 {}", piece.pcurve_id)))?.clone());
        let forward = graph.add_half(body, piece.edge_id, true, piece.pcurve_id, piece.prange)?;
        let backward = graph.add_half(body, piece.edge_id, false, piece.pcurve_id, piece.prange)?;
        graph.halves[forward].twin = Some(backward);
        graph.halves[backward].twin = Some(forward);
    }
    let cycles = graph.merge_across_seams(graph.trace()?);
    let mut outers: Vec<Ring> = Vec::new();
    let mut holes: Vec<Ring> = Vec::new();
    for cycle in cycles {
        let ring = graph.ring(body, cycle)?;
        if ring.area > 0.0 { outers.push(ring) } else { holes.push(ring) }
    }
    if outers.is_empty() {
        return Err(KernelError::Boolean(BooleanError::ImprintFailed(format!("face {face} has no bounded region after imprinting"))));
    }
    let mut owned: Vec<Vec<Ring>> = outers.iter().map(|_| Vec::new()).collect();
    for hole in holes {
        let probe = hole.polygon[0];
        let owner = (0..outers.len()).filter(|&i| !outers[i].halves.iter().any(|&h| graph.halves[h].twin.is_some_and(|t| hole.halves.contains(&t))) && graph.contains(&outers[i], probe)).min_by(|&a, &b| outers[a].area.partial_cmp(&outers[b].area).unwrap_or(std::cmp::Ordering::Equal));
        match owner {
            Some(i) => owned[i].push(hole),
            None if hole.area.abs() <= 1e-12 * outers.iter().map(|outer| outer.area).sum::<f64>() => {}
            None => return Err(KernelError::Boolean(BooleanError::ImprintFailed(format!("an inner boundary lies in no region of face {face} (ring area {:.3e} over {} halves, {} regions, {} pieces, surface {})", hole.area, hole.halves.len(), outers.len(), pieces.len(), if matches!(surface, Surface::Plane { .. }) { "plane" } else { "curved" })))),
        }
    }
    let old: Vec<LoopId> = face_data.outer.into_iter().chain(face_data.inners.iter().copied()).collect();
    let mut shifted: HashMap<(Curve2Id, i64, i64), Curve2Id> = HashMap::new();
    let mut build_loop = |body: &mut Body, graph: &Graph, ring: &Ring, owner: FaceId| -> LoopId {
        let members: Vec<(EdgeId, bool)> = ring.halves.iter().map(|&h| (graph.halves[h].edge, graph.halves[h].forward)).collect();
        let loop_id = make_loop(body, owner, &members);
        for ((cid, &h), &shift) in body.loop_coedges(loop_id).into_iter().zip(&ring.halves).zip(&ring.shifts) {
            let half = &graph.halves[h];
            let pcurve = if shift == (0.0, 0.0) {
                half.pcurve
            } else {
                let key = (half.pcurve, (shift.0 * 1e9).round() as i64, (shift.1 * 1e9).round() as i64);
                *shifted.entry(key).or_insert_with(|| body.curves2.insert(graph.pcurves[&half.pcurve].translated(Vec2::new(shift.0, shift.1))))
            };
            if let Some(coedge) = body.coedges.get_mut(cid) {
                coedge.pcurve = Some(pcurve);
                coedge.prange = half.prange;
            }
        }
        loop_id
    };
    let mut specs: Vec<(Ring, Vec<Ring>)> = outers.into_iter().zip(owned).collect();
    specs.sort_by(|a, b| b.0.area.partial_cmp(&a.0.area).unwrap_or(std::cmp::Ordering::Equal));
    let mut loops: Vec<(LoopId, Vec<LoopId>)> = Vec::new();
    for (outer, inners) in &specs {
        let outer_loop = build_loop(body, &graph, outer, face);
        let inner_loops = inners.iter().map(|ring| build_loop(body, &graph, ring, face)).collect();
        loops.push((outer_loop, inner_loops));
    }
    for loop_id in old {
        for cid in body.loop_coedges(loop_id) {
            body.coedges.remove(cid);
        }
        body.loops.remove(loop_id);
    }
    let mut faces = Vec::new();
    for (index, (outer_loop, inner_loops)) in loops.into_iter().enumerate() {
        if index == 0 {
            let first = body.faces.get_mut(face).ok_or_else(|| KernelError::MissingEntity(format!("face {face}")))?;
            first.outer = Some(outer_loop);
            first.inners = inner_loops;
            faces.push(face);
            continue;
        }
        let created = add_face(body, face_data.surface, Some(outer_loop), inner_loops.clone(), face_data.flipped, face_data.tol, rec);
        for loop_id in std::iter::once(outer_loop).chain(inner_loops) {
            if let Some(entry) = body.loops.get_mut(loop_id) {
                entry.face = created;
            }
        }
        for (_, shell) in body.shells.iter_mut() {
            if shell.faces.contains(&face) && !shell.faces.contains(&created) {
                shell.faces.push(created);
            }
        }
        faces.push(created);
    }
    let _ = PI;
    Ok(faces)
}

/// 🧭️ Gives every boundary coedge of `face` a p-curve, fitting the ones a hand-built ring left without.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn ensure_boundary_pcurves(body: &mut Body, face: FaceId, surface: &Surface, tol: f64) -> Result<(), KernelError> {
    for cid in body.face_coedges(face) {
        let Some(coedge) = body.coedges.get(cid).cloned() else { continue };
        if coedge.pcurve.is_some() {
            continue;
        }
        let edge = body.edges.get(coedge.edge).ok_or_else(|| KernelError::MissingEntity(format!("edge {} [pcurves]", coedge.edge)))?.clone();
        let curve = body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity(format!("curve {}", edge.curve)))?.clone();
        let (pcurve, prange) = fitted_pcurve(surface, &curve, edge.range, edge.tol.value().min(tol) * 0.5);
        let id = body.curves2.insert(pcurve);
        if let Some(entry) = body.coedges.get_mut(cid) {
            entry.pcurve = Some(id);
            entry.prange = prange;
        }
    }
    Ok(())
}
