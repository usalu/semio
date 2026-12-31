//! 🔍️ The exact f64 judge of a layout, sharing no geometry, collision or rule code with the solver,
//! and the support, load, balance and loading-sequence report derived from the same contacts.

use crate::math::{add, cross, dot, length, scale, sub, Aabb};
use crate::problem::{ContainerShape, OrientationPolicy, SpatialProblem, SpatialShape};
use semio_s_plugin_nest_foundation::{InstanceId, StockId, Violation, ViolationKind};
use std::collections::BTreeMap;
use std::sync::Arc;

/// 🤝️ Vertical gap up to which two parts count as touching.
pub const CONTACT: f64 = 0.5;

const TOLERANCE: f64 = 2e-6;
const BAND: f64 = 1.0;
const FLAT: f64 = 1e-6;
const STEPS: f64 = 256.0;
const SAMPLES: usize = 64;

type Point = [f64; 3];
type Triangle = [Point; 3];

/// 📍️ One placed part, rotation as `[w, x, y, z]`.
#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub instance: InstanceId,
    pub stock: StockId,
    pub rotation: [f64; 4],
    pub position: [f64; 3],
}

/// 🪵️ How one part rests.
#[derive(Clone, Debug, PartialEq)]
pub struct SupportReport {
    pub instance: InstanceId,
    pub support: f64,
    pub carried: f64,
    pub supporters: Vec<InstanceId>,
}

/// 🚛️ Cargo of one container.
#[derive(Clone, Debug, PartialEq)]
pub struct CargoReport {
    pub stock: StockId,
    pub mass: f64,
    pub centre_of_mass: [f64; 3],
    pub height: f64,
    pub fill: f64,
}

/// 📑️ Support, load, balance and the order parts are loaded in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpatialReport {
    pub supports: Vec<SupportReport>,
    pub containers: Vec<CargoReport>,
    pub packed_volume: f64,
    /// 🚚️ Loading order; parts that can never be taken out again are missing.
    pub sequence: Vec<InstanceId>,
}

struct Solid {
    triangles: Vec<Triangle>,
    normals: Vec<Point>,
    samples: Vec<Point>,
    bounds: Aabb,
    boxy: bool,
    volume: f64,
    centroid: Point,
    boxes: Vec<Aabb>,
}

struct Kind {
    interior: Aabb,
    round: Option<(f64, f64)>,
    hull: Option<Solid>,
    floor: Option<Solid>,
    obstacles: Vec<Solid>,
    volume: f64,
}

struct Scene<'a> {
    problem: &'a SpatialProblem,
    items: &'a [Item],
    solids: Vec<Arc<Solid>>,
    kinds: &'a [Kind],
}

struct Rest {
    share: f64,
    on: Vec<(usize, f64)>,
}

fn turn(q: [f64; 4], v: Point) -> Point {
    let u = [q[1], q[2], q[3]];
    let t = scale(cross(u, v), 2.0);
    add(add(v, scale(t, q[0])), cross(u, t))
}

fn axes(q: [f64; 4]) -> [Point; 3] {
    let norm = q.iter().map(|v| v * v).sum::<f64>().sqrt();
    let q = if norm > 1e-12 { q.map(|v| v / norm) } else { [1.0, 0.0, 0.0, 0.0] };
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|e| turn(q, e).map(|v| if (v - v.round()).abs() < 1e-12 { v.round() } else { v }))
}

fn apply(m: &[Point; 3], v: Point) -> Point {
    add(add(scale(m[0], v[0]), scale(m[1], v[1])), scale(m[2], v[2]))
}

fn axis_aligned(m: &[Point; 3]) -> bool {
    m.iter().flatten().all(|&v| v == 0.0 || v.abs() == 1.0)
}

fn permitted(policy: &OrientationPolicy, q: [f64; 4]) -> bool {
    let m = axes(q);
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let same = |o: [Point; 3]| m.iter().flatten().zip(o.iter().flatten()).all(|(&a, &b)| near(a, b));
    match policy {
        OrientationPolicy::Free => true,
        OrientationPolicy::Fixed => same(axes([1.0, 0.0, 0.0, 0.0])),
        OrientationPolicy::Upright => near(m[2][2], 1.0),
        OrientationPolicy::Quarter => m.iter().flatten().all(|&v| near(v, 0.0) || near(v.abs(), 1.0)),
        OrientationPolicy::List(list) => list.iter().any(|&o| same(axes(o))),
    }
}

fn box_mesh(size: Point) -> Vec<Triangle> {
    let h = scale(size, 0.5);
    let corner = |i: usize| std::array::from_fn(|k| if i >> k & 1 == 0 { -h[k] } else { h[k] });
    [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]].iter().flat_map(|f: &[usize; 4]| [[f[0], f[1], f[2]], [f[0], f[2], f[3]]]).map(|t| t.map(corner)).collect()
}

fn mesh(vertices: &[Point], triangles: &[[u32; 3]]) -> Vec<Triangle> {
    triangles.iter().map(|t| t.map(|i| vertices[i as usize])).collect()
}

impl Solid {
    fn new(mut triangles: Vec<Triangle>, boxy: bool) -> Self {
        let mut bounds = Aabb::EMPTY;
        triangles.iter().flatten().for_each(|&v| bounds.include(v));
        let origin = bounds.centre();
        let (mut six, mut moment) = (0.0, [0.0; 3]);
        for t in &triangles {
            let [a, b, c] = t.map(|v| sub(v, origin));
            let v = dot(a, cross(b, c));
            six += v;
            moment = add(moment, scale(add(add(a, b), c), v));
        }
        if six < 0.0 {
            triangles.iter_mut().for_each(|t| t.swap(1, 2));
        }
        triangles.retain(|t| length(cross(sub(t[1], t[0]), sub(t[2], t[0]))) > 1e-12);
        let normals: Vec<Point> = triangles
            .iter()
            .map(|t| {
                let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
                scale(n, 1.0 / length(n))
            })
            .collect();
        let weights: &[Point] = if boxy { &[[1.0 / 3.0; 3], [0.9, 0.05, 0.05], [0.05, 0.9, 0.05], [0.05, 0.05, 0.9], [0.45, 0.45, 0.1], [0.1, 0.45, 0.45], [0.45, 0.1, 0.45]] } else { &[[1.0 / 3.0; 3]] };
        let samples = triangles
            .iter()
            .zip(&normals)
            .flat_map(|(t, &n)| weights.iter().map(move |w| sub(add(add(scale(t[0], w[0]), scale(t[1], w[1])), scale(t[2], w[2])), scale(n, 2.0 * TOLERANCE))))
            .collect();
        let boxes = triangles
            .iter()
            .map(|t| {
                let mut own = Aabb::EMPTY;
                t.iter().for_each(|&v| own.include(v));
                own
            })
            .collect();
        let centroid = if six.abs() < 1e-12 { origin } else { add(origin, scale(moment, 0.25 / six)) };
        Self { triangles, normals, samples, bounds, boxy, volume: six.abs() / 6.0, centroid, boxes }
    }

    fn placed(shape: &SpatialShape, rotation: [f64; 4], position: Point) -> Self {
        let m = axes(rotation);
        let local = match shape {
            SpatialShape::Box { size } => box_mesh(*size),
            SpatialShape::Mesh { vertices, triangles } => mesh(vertices, triangles),
        };
        let boxy = matches!(shape, SpatialShape::Box { .. }) && axis_aligned(&m);
        Self::new(local.into_iter().map(|t| t.map(|v| add(apply(&m, v), position))).collect(), boxy)
    }

    fn holds(&self, p: Point) -> bool {
        if (0..3).any(|i| p[i] <= self.bounds.min[i] + TOLERANCE || p[i] >= self.bounds.max[i] - TOLERANCE) {
            return false;
        }
        if self.boxy {
            return true;
        }
        self.winds_around(p) && self.triangles.iter().all(|t| point_triangle(p, t) > TOLERANCE)
    }

    /// 🔦️ Parity of the crossings of a skew ray from `p`.
    fn winds_around(&self, p: Point) -> bool {
        let ray = [0.301_511_344_577_763_6, 0.904_534_033_733_290_9, 0.301_511_344_577_763_6 + 1.7e-3];
        let crossings = self
            .triangles
            .iter()
            .zip(&self.boxes)
            .filter(|(t, own)| {
                if own.max[0] < p[0] || own.max[1] < p[1] || own.max[2] < p[2] {
                    return false;
                }
                let (first, second) = (sub(t[1], t[0]), sub(t[2], t[0]));
                let normal = cross(first, second);
                let slope = dot(ray, normal);
                if slope.abs() < 1e-12 {
                    return false;
                }
                let along = dot(sub(t[0], p), normal) / slope;
                let hit = add(p, scale(ray, along));
                along > 0.0 && (0..3).all(|i| dot(cross(sub(t[(i + 1) % 3], t[i]), sub(hit, t[i])), normal) >= 0.0)
            })
            .count();
        crossings % 2 == 1
    }
}

fn pierces(p: Point, q: Point, t: &Triangle, n: Point) -> bool {
    let (d0, d1) = (dot(n, sub(p, t[0])), dot(n, sub(q, t[0])));
    if d0.max(d1) <= TOLERANCE || d0.min(d1) >= -TOLERANCE {
        return false;
    }
    let x = add(p, scale(sub(q, p), d0 / (d0 - d1)));
    (0..3).all(|i| {
        let edge = sub(t[(i + 1) % 3], t[i]);
        dot(cross(n, edge), sub(x, t[i])) > TOLERANCE * length(edge)
    })
}

/// 🔦️ Indices of the triangles whose boxes, moved by `shift`, reach `region`, sorted along x.
fn reaching(solid: &Solid, shift: Point, region: &Aabb) -> Vec<usize> {
    let mut out: Vec<usize> = (0..solid.boxes.len()).filter(|&i| solid.boxes[i].shifted(shift).distance(region) <= TOLERANCE).collect();
    out.sort_by(|&a, &b| solid.boxes[a].min[0].total_cmp(&solid.boxes[b].min[0]));
    out
}

fn edges_pierce(a: &Solid, offset: Point, b: &Solid, shift: Point) -> bool {
    let near = b.bounds.shifted(shift);
    let targets = reaching(b, shift, &a.bounds.shifted(offset));
    a.triangles.iter().zip(&a.boxes).any(|(s, own)| {
        own.shifted(offset).distance(&near) <= TOLERANCE
            && (0..3).any(|i| {
                let (p, q) = (add(s[i], offset), add(s[(i + 1) % 3], offset));
                let low: Point = std::array::from_fn(|k| p[k].min(q[k]));
                let high: Point = std::array::from_fn(|k| p[k].max(q[k]));
                targets
                    .iter()
                    .take_while(|&&j| b.boxes[j].min[0] + shift[0] <= high[0])
                    .any(|&j| (0..3).all(|k| b.boxes[j].max[k] + shift[k] >= low[k] && b.boxes[j].min[k] + shift[k] <= high[k]) && pierces(p, q, &b.triangles[j].map(|v| add(v, shift)), b.normals[j]))
            })
    })
}

/// 🎯️ Whether one of at most 64 samples of `inner`, spread over those inside its bounds, lies in `outer`.
fn swallows(outer: &Solid, inner: &Solid, offset: Point) -> bool {
    let inside: Vec<Point> = inner.samples.iter().map(|&s| add(s, offset)).filter(|p| (0..3).all(|i| p[i] > outer.bounds.min[i] && p[i] < outer.bounds.max[i])).collect();
    let stride = inside.len().div_ceil(SAMPLES).max(1);
    inside.iter().step_by(stride).any(|&p| outer.holds(p))
}

fn overlap(a: &Solid, offset: Point, b: &Solid) -> bool {
    if !a.bounds.shifted(offset).overlaps(&b.bounds, TOLERANCE) {
        return false;
    }
    if a.boxy && b.boxy {
        return true;
    }
    let back = scale(offset, -1.0);
    edges_pierce(a, offset, b, [0.0; 3]) || edges_pierce(b, [0.0; 3], a, offset) || swallows(b, a, offset) || swallows(a, b, back)
}

fn point_segment(p: Point, a: Point, b: Point) -> f64 {
    let d = sub(b, a);
    let l = dot(d, d);
    let s = if l > 0.0 { (dot(sub(p, a), d) / l).clamp(0.0, 1.0) } else { 0.0 };
    length(sub(p, add(a, scale(d, s))))
}

fn point_triangle(p: Point, t: &Triangle) -> f64 {
    let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
    let square = dot(n, n);
    let above = square > 0.0 && (0..3).all(|i| dot(cross(sub(t[(i + 1) % 3], t[i]), sub(p, t[i])), n) >= 0.0);
    if above {
        return dot(sub(p, t[0]), n).abs() / square.sqrt();
    }
    (0..3).map(|i| point_segment(p, t[i], t[(i + 1) % 3])).fold(f64::INFINITY, f64::min)
}

fn segment_segment(a: Point, b: Point, c: Point, d: Point) -> f64 {
    let mut best = point_segment(a, c, d).min(point_segment(b, c, d)).min(point_segment(c, a, b)).min(point_segment(d, a, b));
    let (u, v, w) = (sub(b, a), sub(d, c), sub(a, c));
    let (uu, uv, vv, uw, vw) = (dot(u, u), dot(u, v), dot(v, v), dot(u, w), dot(v, w));
    let det = uu * vv - uv * uv;
    if det > 1e-12 * uu * vv {
        let (s, t) = ((uv * vw - vv * uw) / det, (uu * vw - uv * uw) / det);
        if (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t) {
            best = best.min(length(sub(add(a, scale(u, s)), add(c, scale(v, t)))));
        }
    }
    best
}

fn closer(a: &Solid, b: &Solid, gap: f64) -> bool {
    let limit = gap - TOLERANCE;
    if limit <= 0.0 || a.bounds.distance(&b.bounds) >= limit {
        return false;
    }
    if a.boxy && b.boxy {
        return true;
    }
    let targets = reaching(b, [0.0; 3], &{
        let mut near = a.bounds;
        near.min = near.min.map(|v| v - limit);
        near.max = near.max.map(|v| v + limit);
        near
    });
    a.triangles.iter().zip(&a.boxes).any(|(s, own)| {
        own.distance(&b.bounds) < limit
            && targets.iter().take_while(|&&j| b.boxes[j].min[0] <= own.max[0] + limit).any(|&j| {
                let t = &b.triangles[j];
                own.distance(&b.boxes[j]) < limit && (0..3).any(|i| point_triangle(s[i], t) < limit || point_triangle(t[i], s) < limit || (0..3).any(|k| segment_segment(s[i], s[(i + 1) % 3], t[k], t[(k + 1) % 3]) < limit))
            })
    })
}

fn confined(part: &Solid, hull: &Solid, wall: f64) -> bool {
    let (p, h) = (&part.bounds, &hull.bounds);
    if (0..3).any(|i| p.min[i] < h.min[i] + wall - TOLERANCE || p.max[i] > h.max[i] - wall + TOLERANCE) {
        return false;
    }
    !edges_pierce(part, [0.0; 3], hull, [0.0; 3])
        && !edges_pierce(hull, [0.0; 3], part, [0.0; 3])
        && part.samples.iter().step_by(part.samples.len().div_ceil(SAMPLES).max(1)).all(|&s| hull.winds_around(s) || hull.triangles.iter().any(|t| point_triangle(s, t) <= TOLERANCE))
        && !closer(part, hull, wall)
}

fn clip(polygon: &[Point], keep: impl Fn(Point) -> f64) -> Vec<Point> {
    let mut out = Vec::with_capacity(polygon.len() + 1);
    for (i, &p) in polygon.iter().enumerate() {
        let q = polygon[(i + 1) % polygon.len()];
        let (a, b) = (keep(p), keep(q));
        if a >= 0.0 {
            out.push(p);
        }
        if (a >= 0.0) != (b >= 0.0) {
            out.push(add(p, scale(sub(q, p), a / (a - b))));
        }
    }
    out
}

fn area(polygon: &[Point]) -> f64 {
    let twice: f64 = (0..polygon.len())
        .map(|i| {
            let (p, q) = (sub(polygon[i], polygon[0]), sub(polygon[(i + 1) % polygon.len()], polygon[0]));
            p[0] * q[1] - q[0] * p[1]
        })
        .sum();
    twice.abs() * 0.5
}

fn base_faces(solid: &Solid) -> Vec<Vec<Point>> {
    let top = solid.bounds.min[2] + BAND;
    solid.triangles.iter().zip(&solid.normals).filter(|(_, n)| n[2] < -FLAT).map(|(t, _)| clip(t, |p| top - p[2])).filter(|p| p.len() > 2).collect()
}

fn resting_area(base: &[Vec<Point>], under: &Solid) -> f64 {
    let mut total = 0.0;
    let mut span = Aabb::EMPTY;
    base.iter().flatten().for_each(|&v| span.include(v));
    span.min = span.min.map(|v| v - CONTACT);
    span.max = span.max.map(|v| v + CONTACT);
    for ((t, &n), own) in under.triangles.iter().zip(&under.normals).zip(&under.boxes) {
        if n[2] <= FLAT || own.distance(&span) > 0.0 {
            continue;
        }
        let gap = |p: Point| p[2] - (t[0][2] - (n[0] * (p[0] - t[0][0]) + n[1] * (p[1] - t[0][1])) / n[2]);
        for face in base {
            let mut polygon = face.clone();
            for i in 0..3 {
                let (a, b) = (t[i], t[(i + 1) % 3]);
                polygon = clip(&polygon, |p| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]));
            }
            polygon = clip(&polygon, |p| CONTACT - gap(p));
            polygon = clip(&polygon, |p| CONTACT + gap(p));
            total += area(&polygon);
        }
    }
    total
}

fn kind(container: &crate::problem::SpatialContainer) -> Kind {
    let wall = container.wall_clearance;
    let obstacles: Vec<Solid> = container.obstacles.iter().map(|o| Solid::placed(&o.shape, o.rotation, o.position)).collect();
    let inner = |size: Point| Aabb { min: [wall; 3], max: size.map(|v| v - wall) };
    let (interior, round, hull, volume) = match &container.shape {
        ContainerShape::Box { size } => (inner(*size), None, None, size[0] * size[1] * size[2]),
        ContainerShape::Cylinder { radius, height } => (inner([2.0 * radius, 2.0 * radius, *height]), Some((*radius, radius - wall)), None, std::f64::consts::PI * radius * radius * height),
        ContainerShape::Mesh { vertices, triangles } => {
            let hull = Solid::new(mesh(vertices, triangles), false);
            (hull.bounds, None, Some(hull), 0.0)
        }
    };
    let volume = hull.as_ref().map_or(volume, |h| h.volume);
    let floor = hull.as_ref().map(|h| {
        let mut flipped = Solid::new(h.triangles.iter().map(|t| t.map(|v| add(v, [0.0, 0.0, wall]))).collect(), false);
        flipped.triangles.iter_mut().for_each(|t| t.swap(1, 2));
        flipped.normals.iter_mut().for_each(|n| *n = scale(*n, -1.0));
        flipped
    });
    let blocked: f64 = obstacles.iter().map(|o| o.volume).sum();
    Kind { interior, round, hull, floor, obstacles, volume: (volume - blocked).max(0.0) }
}

fn sweeps_into(a: &Solid, b: &Solid, axis: usize, sign: f64) -> bool {
    let (p, q) = (&a.bounds, &b.bounds);
    let travel = if sign > 0.0 { q.max[axis] - p.min[axis] } else { p.max[axis] - q.min[axis] };
    let beside = (0..3).any(|i| i != axis && p.max[i].min(q.max[i]) - p.min[i].max(q.min[i]) <= TOLERANCE);
    if travel <= TOLERANCE || beside {
        return false;
    }
    if a.boxy && b.boxy {
        return true;
    }
    let stride = (p.size()[axis].min(q.size()[axis]) * 0.25).max(travel / STEPS).max(1e-3);
    (1..=(travel / stride).ceil() as u32).any(|k| {
        let mut offset = [0.0; 3];
        offset[axis] = sign * (stride * f64::from(k)).min(travel);
        overlap(a, offset, b)
    })
}

impl<'a> Scene<'a> {
    fn kind(&self, i: usize) -> &Kind {
        &self.kinds[self.items[i].stock.stock as usize]
    }

    fn inside(&self, i: usize) -> bool {
        let (solid, kind) = (&self.solids[i], self.kind(i));
        if let Some(hull) = &kind.hull {
            return confined(solid, hull, self.problem.containers[self.items[i].stock.stock as usize].wall_clearance);
        }
        let (b, room) = (&solid.bounds, &kind.interior);
        if (0..3).any(|k| b.min[k] < room.min[k] - TOLERANCE || b.max[k] > room.max[k] + TOLERANCE) {
            return false;
        }
        kind.round.is_none_or(|(centre, radius)| solid.triangles.iter().flatten().all(|v| (v[0] - centre).hypot(v[1] - centre) <= radius + TOLERANCE))
    }

    fn obstructed(&self, i: usize) -> bool {
        let gap = self.problem.rules.clearance.max(self.problem.parts[self.items[i].instance.part as usize].clearance);
        self.kind(i).obstacles.iter().any(|o| overlap(&self.solids[i], [0.0; 3], o) || closer(&self.solids[i], o, gap))
    }

    fn rest(&self, i: usize) -> Rest {
        let (solid, kind) = (&self.solids[i], self.kind(i));
        let b = solid.bounds;
        let base = base_faces(solid);
        let total: f64 = base.iter().map(|f| area(f)).sum();
        let reaches = |o: &Aabb| o.min[0] < b.max[0] && b.min[0] < o.max[0] && o.min[1] < b.max[1] && b.min[1] < o.max[1] && o.max[2] >= b.min[2] - CONTACT && o.min[2] <= b.min[2] + BAND + CONTACT;
        let on: Vec<(usize, f64)> = (0..self.solids.len())
            .filter(|&j| j != i && self.items[j].stock == self.items[i].stock && reaches(&self.solids[j].bounds))
            .map(|j| (j, resting_area(&base, &self.solids[j])))
            .filter(|&(_, a)| a > TOLERANCE)
            .collect();
        let on_floor = kind.hull.is_none() && b.min[2] <= kind.interior.min[2] + CONTACT;
        let held: f64 = on.iter().map(|c| c.1).sum::<f64>() + kind.obstacles.iter().chain(&kind.floor).map(|o| resting_area(&base, o)).sum::<f64>();
        let share = if on_floor {
            1.0
        } else if total > 0.0 {
            (held / total).min(1.0)
        } else {
            0.0
        };
        Rest { share, on }
    }

    fn contacts(&self) -> (Vec<SupportReport>, Vec<CargoReport>) {
        let rests: Vec<Rest> = (0..self.items.len()).map(|i| self.rest(i)).collect();
        let mut carried = vec![0.0; self.items.len()];
        let mut order: Vec<usize> = (0..self.items.len()).collect();
        order.sort_by(|&a, &b| self.solids[b].bounds.min[2].total_cmp(&self.solids[a].bounds.min[2]).then(a.cmp(&b)));
        for &i in &order {
            let sum: f64 = rests[i].on.iter().map(|c| c.1).sum();
            let weight = self.problem.parts[self.items[i].instance.part as usize].mass + carried[i];
            for &(below, a) in &rests[i].on {
                carried[below] += weight * a / sum;
            }
        }
        let supports = rests
            .iter()
            .enumerate()
            .map(|(i, r)| SupportReport { instance: self.items[i].instance, support: r.share, carried: carried[i], supporters: r.on.iter().map(|c| self.items[c.0].instance).collect() })
            .collect();
        (supports, self.cargo())
    }

    fn cargo(&self) -> Vec<CargoReport> {
        let mut cargo: BTreeMap<StockId, (f64, Point, f64, f64)> = BTreeMap::new();
        for (item, solid) in self.items.iter().zip(&self.solids) {
            let part = &self.problem.parts[item.instance.part as usize];
            let centre = part.centre_of_mass.map_or(solid.centroid, |local| add(apply(&axes(item.rotation), local), item.position));
            let entry = cargo.entry(item.stock).or_insert((0.0, [0.0; 3], 0.0, 0.0));
            entry.0 += part.mass;
            entry.1 = add(entry.1, scale(centre, part.mass));
            entry.2 = entry.2.max(solid.bounds.max[2]);
            entry.3 += solid.volume;
        }
        cargo
            .into_iter()
            .map(|(stock, (mass, moment, height, volume))| CargoReport {
                stock,
                mass,
                centre_of_mass: if mass > 0.0 { scale(moment, 1.0 / mass) } else { [0.0; 3] },
                height,
                fill: volume / self.kinds[stock.stock as usize].volume,
            })
            .collect()
    }

    fn balanced(&self, stock: StockId, centre: Point) -> bool {
        self.problem.rules.balance.is_none_or(|limit| {
            let room = &self.kinds[stock.stock as usize].interior;
            let (middle, size) = (room.centre(), room.size());
            (centre[0] - middle[0]).abs() <= limit.x * size[0] + TOLERANCE && (centre[1] - middle[1]).abs() <= limit.y * size[1] + TOLERANCE
        })
    }

    fn door(&self, i: usize) -> (usize, f64) {
        self.problem.containers[self.items[i].stock.stock as usize].loading_side.direction()
    }

    fn sequence(&self) -> (Vec<InstanceId>, Vec<InstanceId>) {
        let stop = |i: usize| self.problem.parts[self.items[i].instance.part as usize].stop.unwrap_or(u32::MAX);
        let depth = |i: usize| {
            let (axis, sign) = self.door(i);
            let b = &self.solids[i].bounds;
            if sign > 0.0 { -b.max[axis] } else { b.min[axis] }
        };
        let mut order: Vec<usize> = (0..self.items.len()).collect();
        order.sort_by(|&a, &b| {
            stop(a)
                .cmp(&stop(b))
                .then(depth(a).total_cmp(&depth(b)))
                .then(self.solids[b].bounds.max[2].total_cmp(&self.solids[a].bounds.max[2]))
                .then(self.items[a].instance.cmp(&self.items[b].instance))
        });
        let mut present = vec![true; self.items.len()];
        let mut removed = Vec::with_capacity(self.items.len());
        let mut progressed = true;
        while progressed {
            progressed = false;
            for &i in &order {
                if !present[i] {
                    continue;
                }
                let mut ways = vec![self.door(i), (2, 1.0)];
                if !self.problem.rules.gravity {
                    ways.extend([(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0), (2, -1.0)]);
                }
                let free = ways.iter().any(|&(axis, sign)| {
                    let hits = |other: &Solid| sweeps_into(&self.solids[i], other, axis, sign);
                    !(0..self.items.len()).any(|j| j != i && present[j] && self.items[j].stock == self.items[i].stock && hits(&self.solids[j])) && !self.kind(i).obstacles.iter().any(hits)
                });
                if free {
                    present[i] = false;
                    removed.push(self.items[i].instance);
                    progressed = true;
                }
            }
        }
        removed.reverse();
        let stuck = (0..self.items.len()).filter(|&i| present[i]).map(|i| self.items[i].instance).collect();
        (removed, stuck)
    }

    fn judge(&self, pairs: &mut BTreeMap<PairKey, Option<ViolationKind>>) -> Vec<Violation> {
        let rules = &self.problem.rules;
        let mut out = Vec::new();
        let violation = |kind, instances, stock| Violation { kind, instances, stock: Some(stock) };
        for (i, item) in self.items.iter().enumerate() {
            let part = &self.problem.parts[item.instance.part as usize];
            let mut own = |kind| out.push(violation(kind, vec![item.instance], item.stock));
            if !self.problem.allows(item.instance.part, item.stock.stock) {
                own(ViolationKind::StockNotAllowed);
            }
            if !permitted(&part.orientations, item.rotation) {
                own(ViolationKind::Rotation);
            }
            if !self.inside(i) {
                own(ViolationKind::OutsideStock);
            }
            if self.obstructed(i) {
                own(ViolationKind::Overlap);
            }
        }
        let reach = self.problem.parts.iter().fold(rules.clearance, |m, p| m.max(p.clearance));
        let mut sweep: Vec<usize> = (0..self.items.len()).collect();
        sweep.sort_by(|&a, &b| self.items[a].stock.cmp(&self.items[b].stock).then(self.solids[a].bounds.min[0].total_cmp(&self.solids[b].bounds.min[0])));
        for (k, &i) in sweep.iter().enumerate() {
            let (first, a) = (&self.items[i], &self.solids[i]);
            let right = a.bounds.max[0] + reach;
            for &j in sweep[k + 1..].iter().take_while(|&&j| self.items[j].stock == first.stock && self.solids[j].bounds.min[0] <= right) {
                let (second, b) = (&self.items[j], &self.solids[j]);
                if a.bounds.distance(&b.bounds) > reach {
                    continue;
                }
                let verdict = *pairs.entry(pair_key(first, second)).or_insert_with(|| pair_verdict(self.problem, (first, a), (second, b)));
                let Some(kind) = verdict else { continue };
                out.push(violation(kind, vec![first.instance.min(second.instance), first.instance.max(second.instance)], first.stock));
            }
        }
        let parts = &self.problem.parts;
        let loaded = rules.gravity && (rules.min_support > 0.0 || parts.iter().any(|p| p.fragile || !p.stackable || p.max_load.is_some()));
        let (supports, cargo) = if loaded { self.contacts() } else { (Vec::new(), self.cargo()) };
        if loaded {
            let carried: BTreeMap<InstanceId, f64> = supports.iter().map(|s| (s.instance, s.carried)).collect();
            for (item, report) in self.items.iter().zip(&supports) {
                let part = &self.problem.parts[item.instance.part as usize];
                if report.support + 1e-9 < rules.min_support {
                    out.push(violation(ViolationKind::Support, vec![item.instance], item.stock));
                }
                for below in &report.supporters {
                    let carrier = &self.problem.parts[below.part as usize];
                    let pair = |kind| violation(kind, vec![*below, item.instance], item.stock);
                    if carrier.fragile {
                        out.push(pair(ViolationKind::Fragile));
                    }
                    if !carrier.stackable {
                        out.push(pair(ViolationKind::Stackable));
                    }
                    if carrier.max_load.is_some_and(|max| carried[below] > max + 1e-9) && part.mass > 0.0 {
                        out.push(pair(ViolationKind::Load));
                    }
                }
            }
        }
        for load in &cargo {
            let members = || self.items.iter().filter(|i| i.stock == load.stock).map(|i| i.instance).collect::<Vec<_>>();
            if self.problem.containers[load.stock.stock as usize].max_mass.is_some_and(|max| load.mass > max + 1e-9) {
                out.push(violation(ViolationKind::Mass, members(), load.stock));
            }
            if !self.balanced(load.stock, load.centre_of_mass) {
                out.push(violation(ViolationKind::Balance, members(), load.stock));
            }
        }
        let mut groups: BTreeMap<u32, (StockId, InstanceId)> = BTreeMap::new();
        for item in self.items {
            if let Some(group) = self.problem.parts[item.instance.part as usize].group {
                let first = *groups.entry(group).or_insert((item.stock, item.instance));
                if first.0 != item.stock {
                    out.push(violation(ViolationKind::Group, vec![first.1, item.instance], item.stock));
                }
            }
        }
        if rules.unload_order {
            for (i, a) in self.items.iter().enumerate() {
                let Some(first) = self.problem.parts[a.instance.part as usize].stop else { continue };
                let (axis, sign) = self.door(i);
                for (j, b) in self.items.iter().enumerate() {
                    let later = self.problem.parts[b.instance.part as usize].stop.is_some_and(|s| s > first);
                    if later && a.stock == b.stock && (sweeps_into(&self.solids[i], &self.solids[j], axis, sign) || sweeps_into(&self.solids[i], &self.solids[j], 2, 1.0)) {
                        out.push(violation(ViolationKind::UnloadOrder, vec![a.instance, b.instance], a.stock));
                    }
                }
            }
        }
        if rules.no_interlocking {
            let (_, stuck) = self.sequence();
            if !stuck.is_empty() {
                out.push(Violation { kind: ViolationKind::Interlocked, instances: stuck, stock: None });
            }
        }
        out
    }
}

type PairKey = [u64; 12];

const REMEMBERED: usize = 1 << 16;

fn pair_key(first: &Item, second: &Item) -> PairKey {
    let mut key = [0u64; 12];
    key[0] = u64::from(first.instance.part) << 32 | u64::from(second.instance.part);
    first.rotation.iter().chain(&second.rotation).copied().chain((0..3).map(|k| second.position[k] - first.position[k])).zip(&mut key[1..]).for_each(|(v, slot)| *slot = v.to_bits());
    key
}

fn pair_verdict(problem: &SpatialProblem, (first, a): (&Item, &Solid), (second, b): (&Item, &Solid)) -> Option<ViolationKind> {
    if overlap(a, [0.0; 3], b) {
        Some(ViolationKind::Overlap)
    } else {
        closer(a, b, problem.pair_clearance(first.instance.part, second.instance.part)).then_some(ViolationKind::Spacing)
    }
}

fn solid_key(item: &Item) -> [u64; 8] {
    let mut key = [u64::from(item.instance.part); 8];
    item.rotation.iter().chain(&item.position).zip(&mut key[1..]).for_each(|(v, slot)| *slot = v.to_bits());
    key
}

/// 🧑‍⚖️ The judge of one problem. It remembers placed geometry and pair verdicts between layouts, so
/// judging an edit only costs what the edit changed.
pub struct Judge {
    problem: SpatialProblem,
    kinds: Vec<Kind>,
    solids: BTreeMap<[u64; 8], Arc<Solid>>,
    pairs: BTreeMap<PairKey, Option<ViolationKind>>,
}

impl Judge {
    /// 🆕️ A judge of a validated problem.
    pub fn new(problem: SpatialProblem) -> Self {
        let kinds = problem.containers.iter().map(kind).collect();
        Self { problem, kinds, solids: BTreeMap::new(), pairs: BTreeMap::new() }
    }

    #[cfg(test)]
    pub(crate) fn cache_counts(&self) -> (usize, usize) { (self.solids.len(), self.pairs.len()) }

    fn scene<'a>(&'a mut self, items: &'a [Item]) -> (Scene<'a>, &'a mut BTreeMap<PairKey, Option<ViolationKind>>) {
        if self.solids.len() > REMEMBERED.min(8 * items.len() + 64) {
            self.solids.clear();
        }
        if self.pairs.len() > REMEMBERED {
            self.pairs.clear();
        }
        let solids = items
            .iter()
            .map(|i| Arc::clone(self.solids.entry(solid_key(i)).or_insert_with(|| Arc::new(Solid::placed(&self.problem.parts[i.instance.part as usize].shape, i.rotation, i.position)))))
            .collect();
        (Scene { problem: &self.problem, items, solids, kinds: &self.kinds }, &mut self.pairs)
    }

    /// 🔥️ Remembers up to `budget` solids and pair verdicts that judging `items` will need; answers
    /// whether nothing is left, so that the judgement itself is quick.
    pub fn prepare(&mut self, items: &[Item], mut budget: usize) -> bool {
        for item in items {
            let key = solid_key(item);
            if !self.solids.contains_key(&key) {
                if budget == 0 {
                    return false;
                }
                budget -= 1;
                self.solids.insert(key, Arc::new(Solid::placed(&self.problem.parts[item.instance.part as usize].shape, item.rotation, item.position)));
            }
        }
        let reach = self.problem.parts.iter().fold(self.problem.rules.clearance, |m, p| m.max(p.clearance));
        let mut placed: Vec<(&Item, &Arc<Solid>)> = items.iter().map(|i| (i, &self.solids[&solid_key(i)])).collect();
        placed.sort_by(|a, b| a.0.stock.cmp(&b.0.stock).then(a.1.bounds.min[0].total_cmp(&b.1.bounds.min[0])));
        for (k, &(first, a)) in placed.iter().enumerate() {
            let right = a.bounds.max[0] + reach;
            for &(second, b) in placed[k + 1..].iter().take_while(|other| other.0.stock == first.stock && other.1.bounds.min[0] <= right) {
                let key = pair_key(first, second);
                if a.bounds.distance(&b.bounds) <= reach && !self.pairs.contains_key(&key) {
                    if budget == 0 {
                        return false;
                    }
                    budget -= 1;
                    self.pairs.insert(key, pair_verdict(&self.problem, (first, a), (second, b)));
                }
            }
        }
        true
    }

    /// ⚖️ Every rule a layout breaks; the items name existing instances and containers, each once.
    pub fn judge(&mut self, items: &[Item]) -> Vec<Violation> {
        let (scene, pairs) = self.scene(items);
        scene.judge(pairs)
    }
}

/// ⚖️ Every rule a layout breaks, judged without memory.
pub fn judge(problem: &SpatialProblem, items: &[Item]) -> Vec<Violation> {
    Judge::new(problem.clone()).judge(items)
}

/// 🧷️ Support and load of every item and the cargo of every used container.
pub fn contacts(problem: &SpatialProblem, items: &[Item]) -> (Vec<SupportReport>, Vec<CargoReport>) {
    Judge::new(problem.clone()).scene(items).0.contacts()
}

/// 🔢️ Loading order found by taking parts out one by one; parts that are stuck come back second.
pub fn loading_sequence(problem: &SpatialProblem, items: &[Item]) -> (Vec<InstanceId>, Vec<InstanceId>) {
    Judge::new(problem.clone()).scene(items).0.sequence()
}
