//! 🪟️ Funded preview of rectangular UV trims on original cylinders, cones, and spheres.

use semio_framework_3d_brep_representation::arena::{CoedgeId, FaceId, LoopId, SurfaceId};
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_vector::Pnt3;
use semio_framework_3d_brep_curve::{Curve2, Curve3};
use semio_framework_3d_brep_representation::topology::history::PersistentLabel;
use semio_framework_mesh_engine::{ComponentReferenceTable, MeshData};
use semio_framework_value::{RetainedCloneGrant as Grant, RetainedCloneProgress as Progress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::{f64::consts::TAU, mem::{size_of, take}};

#[path = "🧭️composite-face-walk/🦀️.rs"]
mod composite_face_walk;
pub use composite_face_walk::{CompositeFaceEvent, CompositeFaceKind, CompositeFaceWalk};

type Uv = [f64; 2];
const DOMAINS: [&str; 3] = ["face", "edge", "vertex"];
const MAXIMUM_TRIANGLES: usize = 24_000;

#[derive(Clone, Copy, Default)]
struct Trim {
    uv: [Uv; 2],
    vertices: [u64; 2],
    edge: u64,
    samples: usize,
}

#[derive(Clone, Copy)]
enum Turn {
    Begin,
    Trim,
    Reserve(usize),
    Label { domain: usize, index: usize },
    Triangle(usize),
    Edge { trim: usize, segment: usize },
}

/// 🪧️ Progress, preallocation fallback, or the completed original preview.
pub enum AxialFacePreviewStep {
    Working,
    Unsupported,
    Ready(MeshData),
}

/// 🪟️ Owns one retained native axial face tessellation until publication or cancellation.
pub struct AxialFacePreview {
    face: FaceId,
    revision: u64,
    deflection: f64,
    turn: Turn,
    surface: Option<SurfaceId>,
    ring: Option<LoopId>,
    first: Option<CoedgeId>,
    current: Option<CoedgeId>,
    flipped: bool,
    face_label: u64,
    trims: [Trim; 4],
    count: usize,
    bounds: [Uv; 2],
    divisions: [usize; 2],
    apex: bool,
    poles: [bool; 2],
    periodic: bool,
    edges: [u64; 4],
    vertices: [u64; 4],
    edge_count: usize,
    vertex_count: usize,
    mesh: MeshData,
    references: Vec<(String, Vec<String>)>,
}

semio_framework_value::artifact_retire_leaf!(Trim, Turn);
semio_framework_value::artifact_retire_struct!(AxialFacePreview { face, revision, deflection, turn, surface, ring, first, current, flipped, face_label, trims, count, bounds, divisions, apex, poles, periodic, edges, vertices, edge_count, vertex_count, mesh, references });

fn invalid() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "axial face preview requires finite original topology")
}

fn limit() -> ValueError {
    ValueError::literal(ValueRefusalKind::WorkLimit, "axial face preview exceeds its triangle limit")
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-10 * a.abs().max(b.abs()).max(1.0)
}

fn same(a: Uv, b: Uv) -> bool { close(a[0], b[0]) && close(a[1], b[1]) }

fn grid_triangle_rows(rows: usize, [lower, upper]: [bool; 2]) -> Option<usize> {
    rows.checked_mul(2)?.checked_sub(usize::from(lower) + usize::from(upper))
}

/// ⭕️ A bounded shared subdivision for a circular cap rim and its axial wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CircularRimPlan { segments: usize }

impl CircularRimPlan {
    /// 📐️ Uses the axial surface curvature bound; `radial_bound` includes the frame scale.
    pub fn new(radial_bound: f64, sweep: f64, deflection: f64, maximum: usize) -> Result<Self, ValueError> {
        if !radial_bound.is_finite() || radial_bound <= 0.0 || !sweep.is_finite() || sweep <= 0.0
            || !deflection.is_finite() || deflection <= 0.0 { return Err(invalid()); }
        let count = (2.0 * radial_bound * sweep * sweep / deflection).sqrt().ceil()
            .max((sweep / (TAU / 4.0)).ceil()).max(3.0);
        if !count.is_finite() || count > maximum as f64 { return Err(limit()); }
        Ok(Self { segments: count as usize })
    }

    /// 🔢️ Returns the common number of ordered rim segments.
    pub fn segments(self) -> usize { self.segments }

    /// 🧭️ Returns the parameter of one ordered rim sample, including both ends.
    pub fn parameter(self, first: f64, end: f64, index: usize) -> Option<f64> {
        circular_rim_parameter(first, end, index, self.segments)
    }
}

/// 🧭️ Evaluates the same ordinal on a shared cap and wall parameter interval.
pub fn circular_rim_parameter(a: f64, b: f64, i: usize, n: usize) -> Option<f64> {
    if n == 0 || i > n || !a.is_finite() || !b.is_finite() { return None; }
    Some(if i == n { b } else { a + (b - a) * (i as f64 / n as f64) })
}

fn lerp(a: f64, b: f64, i: usize, n: usize) -> f64 {
    circular_rim_parameter(a, b, i, n).expect("validated preview subdivision")
}

fn sample(surface: &Surface, u: f64, v: f64) -> Result<(Pnt3, Option<semio_framework_3d_brep_vector::Vec3>), ValueError> {
    if let Surface::Sphere { frame, radius } = surface {
        if v.abs() == std::f64::consts::FRAC_PI_2 {
            return Ok((frame.origin + frame.z * (*radius * v.signum()), (frame.x.cross(frame.y) * v.signum()).normalized()));
        }
    }
    Ok((surface.point_original(u, v).ok_or_else(invalid)?, surface.normal_original(u, v)))
}

fn reserve<T>(buffer: &mut Vec<T>, count: usize) -> Result<usize, ValueError> {
    buffer.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "axial face preview allocation failed"))?;
    Ok(buffer.capacity() * size_of::<T>())
}

fn label(text: &str) -> Result<String, ValueError> {
    let mut value = String::new();
    value.try_reserve_exact(text.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "axial face preview label allocation failed"))?;
    value.push_str(text);
    Ok(value)
}

fn insert_label(labels: &mut [u64; 4], count: &mut usize, label: u64) {
    if !labels[..*count].contains(&label) {
        labels[*count] = label;
        *count += 1;
    }
}

/// 📐️ A bounded indexed mesh of one authenticated axial face, in the source coordinate frame.
pub struct IndexedAxialFace {
    pub positions: Vec<[f64; 3]>,
    pub normals: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    pub trim_vertices: Vec<Vec<u32>>,
}

/// 🧮️ An authenticated axial grid whose division counts can be raised to match adjoining faces.
pub struct IndexedAxialPlan {
    plan: AxialFacePreview,
    surface: Surface,
}

/// 🪟️ Validates an authored rectangular cylinder, cone, or sphere trim and computes its minimum divisions.
pub fn plan_indexed_axial_face(body: &Body, face: FaceId, deflection: f64) -> Result<Option<IndexedAxialPlan>, ValueError> {
    if !deflection.is_finite() || deflection <= 0.0 { return Err(invalid()); }
    let mut plan = AxialFacePreview::new(face, 0, deflection);
    if !plan.begin(body)? { return Ok(None); }
    while matches!(plan.turn, Turn::Trim) {
        if !plan.read_trim(body)? { return Ok(None); }
    }
    let surface = plan.surface(body)?.clone();
    Ok(Some(IndexedAxialPlan { plan, surface }))
}

impl IndexedAxialPlan {
    /// 📏️ The minimum subdivision count along each surface parameter.
    pub fn divisions(&self) -> [usize; 2] { self.plan.divisions }

    /// ↔️ The surface parameter that varies along an authored trim in the outer loop.
    pub fn trim_axis(&self, ordinal: usize) -> Option<usize> {
        let [a, b] = self.plan.trims[..self.plan.count].get(ordinal)?.uv;
        Some(usize::from(!close(a[1], b[1])))
    }

    /// 🔺️ Samples the authenticated patch after adjoining owners agree on the grid.
    pub fn mesh(&self, divisions: [usize; 2], vertex_limit: usize, triangle_limit: usize) -> Result<IndexedAxialFace, ValueError> {
        let [nu, nv] = std::array::from_fn(|axis| self.plan.divisions[axis].max(divisions[axis]));
        let mut seams = self.plan.trims[..self.plan.count].iter()
            .filter(|trim| close(trim.uv[0][0], trim.uv[1][0]));
        let weld = self.plan.periodic && matches!((seams.next(), seams.next()),
            (Some(first), Some(last)) if first.edge == last.edge);
        let columns = nu.checked_add(usize::from(!weld)).ok_or_else(limit)?;
        let rows = nv.checked_add(1).ok_or_else(limit)?;
        let compact = matches!(self.surface, Surface::Sphere { .. });
        let low = usize::from(compact && self.plan.poles[0]);
        let high = usize::from(compact && self.plan.poles[1]);
        let column_rows = rows.checked_sub(low + high).ok_or_else(limit)?;
        let interior = columns.checked_mul(column_rows).ok_or_else(limit)?;
        let count = interior.checked_add(low + high).ok_or_else(limit)?;
        let triangles_per_column = grid_triangle_rows(nv, self.plan.poles).ok_or_else(limit)?;
        let triangle_count = nu.checked_mul(triangles_per_column).ok_or_else(limit)?;
        if count > vertex_limit || triangle_count > triangle_limit || triangle_count > MAXIMUM_TRIANGLES { return Err(limit()); }
        let mut positions = Vec::new();
        let mut normals = Vec::new();
        let mut triangles = Vec::new();
        reserve(&mut positions, count)?;
        reserve(&mut normals, count)?;
        reserve(&mut triangles, triangle_count)?;
        let mut push = |u, row| -> Result<(), ValueError> {
            let v = lerp(self.plan.bounds[1][0], self.plan.bounds[1][1], row, nv);
            let (point, normal) = sample(&self.surface, u, v)?;
            let point = point.to_array();
            let normal = normal
                .or_else(|| if self.plan.apex && row == 0 { self.surface.normal_original(u, self.plan.bounds[1][1]) } else { None })
                .ok_or_else(invalid)?;
            let normal = if self.plan.flipped { -normal } else { normal }.to_array();
            if !point.into_iter().chain(normal).all(f64::is_finite) { return Err(invalid()); }
            positions.push(point);
            normals.push(normal);
            Ok(())
        };
        for column in 0..columns {
            let u = lerp(self.plan.bounds[0][0], self.plan.bounds[0][1], if self.plan.periodic && column == nu { 0 } else { column }, nu);
            for row in low..rows - high { push(u, row)?; }
        }
        if low != 0 { push(self.plan.bounds[0][0], 0)?; }
        if high != 0 { push(self.plan.bounds[0][0], nv)?; }
        let corners = |u, v| {
            if low != 0 && v == 0 { interior as u32 }
            else if high != 0 && v == nv { (interior + low) as u32 }
            else {
                let column = if (weld && u == nu) || (v == 0 && self.plan.poles[0]) || (v == nv && self.plan.poles[1]) { 0 } else { u };
                (column * column_rows + v - low) as u32
            }
        };
        for u in 0..nu {
            for v in 0..nv {
                let (a, b, c, d) = (corners(u, v), corners(u + 1, v), corners(u + 1, v + 1), corners(u, v + 1));
                if !self.plan.poles[0] || v != 0 { triangles.push([a, b, c]); }
                if !self.plan.poles[1] || v + 1 != nv { triangles.push([a, c, d]); }
            }
        }
        if self.plan.flipped { triangles.iter_mut().for_each(|triangle| triangle.swap(1, 2)); }
        let mut trim_vertices = Vec::new();
        reserve(&mut trim_vertices, self.plan.count)?;
        for trim in &self.plan.trims[..self.plan.count] {
            let [a, b] = trim.uv;
            let mut samples = Vec::new();
            if close(a[1], b[1]) {
                let v = if close(a[1], self.plan.bounds[1][0]) { 0 } else { nv };
                reserve(&mut samples, nu + 1)?;
                for u in 0..=nu {
                    samples.push(corners(if a[0] < b[0] { u } else { nu - u }, v));
                }
            } else {
                let u = if close(a[0], self.plan.bounds[0][0]) { 0 } else { nu };
                reserve(&mut samples, nv + 1)?;
                for v in 0..=nv {
                    samples.push(corners(u, if a[1] < b[1] { v } else { nv - v }));
                }
            }
            trim_vertices.push(samples);
        }
        Ok(IndexedAxialFace { positions, normals, triangles, trim_vertices })
    }
}

/// 🪟️ Builds an indexed preview for a rectangular cylinder, cone, or sphere trim under output caps.
pub fn indexed_axial_face(
    body: &Body, face: FaceId, deflection: f64, vertex_limit: usize, triangle_limit: usize,
) -> Result<Option<IndexedAxialFace>, ValueError> {
    plan_indexed_axial_face(body, face, deflection)?
        .map(|plan| plan.mesh(plan.divisions(), vertex_limit, triangle_limit)).transpose()
}

impl AxialFacePreview {
    /// 🎟️ Pins the requested face and revision without allocating a result.
    pub fn new(face: FaceId, revision: u64, deflection: f64) -> Self {
        Self {
            face, revision, deflection, turn: Turn::Begin, surface: None, ring: None, first: None, current: None,
            flipped: false, face_label: 0, trims: [Trim::default(); 4], count: 0, bounds: [[0.; 2]; 2],
            divisions: [1; 2], apex: false, poles: [false; 2], periodic: false, edges: [0; 4], vertices: [0; 4],
            edge_count: 0, vertex_count: 0, mesh: MeshData::default(), references: Vec::new(),
        }
    }

    /// 🧭️ Reports whether the native trim has been accepted for meshing.
    pub fn is_meshing(&self) -> bool { !matches!(self.turn, Turn::Begin | Turn::Trim) }

    fn check_source(&self, id: FaceId, revision: u64) -> Result<(), ValueError> {
        if self.face == id && self.revision == revision { Ok(()) }
        else { Err(ValueError::invariant("axial face preview source changed")) }
    }

    fn surface<'a>(&self, body: &'a Body) -> Result<&'a Surface, ValueError> {
        self.surface.and_then(|id| body.surfaces.get(id)).ok_or_else(invalid)
    }

    fn labels(&self, domain: usize) -> &[u64] {
        match domain {
            0 => std::slice::from_ref(&self.face_label),
            1 => &self.edges[..self.edge_count],
            _ => &self.vertices[..self.vertex_count],
        }
    }

    fn triangle_count(&self) -> usize {
        self.divisions[0] * grid_triangle_rows(self.divisions[1], self.poles).expect("validated preview divisions")
    }

    fn elements(&self, slot: usize) -> usize {
        let triangles = self.triangle_count();
        let edges: usize = self.trims[..self.count].iter().map(|trim| trim.samples).sum();
        match slot {
            0 | 1 => triangles * 9,
            2 | 3 => triangles * 3,
            4 => triangles,
            5 => edges * 6,
            6 => edges,
            _ => unreachable!(),
        }
    }

    fn reserve_demand(&self, slot: usize) -> (usize, usize) {
        match slot {
            0..=6 => (0, self.elements(slot) * size_of::<u32>()),
            7 => (0, 3 * size_of::<(String, Vec<String>)>()),
            8..=10 => { let n = DOMAINS[slot - 8].len(); (n, n) }
            11..=13 => (0, self.labels(slot - 11).len() * size_of::<String>()),
            _ => unreachable!(),
        }
    }

    /// 📏️ Quotes the next original trim, backing or mesh event.
    pub fn demand(&self, body: &Body, face: FaceId, revision: u64) -> Result<RetirementDemand, ValueError> {
        self.check_source(face, revision)?;
        let mut depth = body.faces.next_remove_depth_demand(face)?;
        let row = body.faces.get(face).ok_or_else(invalid)?;
        depth = depth.max(body.surfaces.next_remove_depth_demand(row.surface)?);
        let (copy_bytes, capacity_bytes) = match self.turn {
            Turn::Begin => {
                if let Some(ring) = row.outer { depth = depth.max(body.loops.next_remove_depth_demand(ring)?); }
                (size_of::<u64>() + size_of::<LoopId>() + size_of::<SurfaceId>(), 0)
            }
            Turn::Trim => {
                let id = self.current.ok_or_else(invalid)?;
                depth = depth.max(body.coedges.next_remove_depth_demand(id)?);
                let coedge = body.coedges.get(id).ok_or_else(invalid)?;
                if let Some(trim) = coedge.pcurve { depth = depth.max(body.curves2.next_remove_depth_demand(trim)?); }
                depth = depth.max(body.edges.next_remove_depth_demand(coedge.edge)?);
                let edge = body.edges.get(coedge.edge).ok_or_else(invalid)?;
                depth = depth.max(body.curves3.next_remove_depth_demand(edge.curve)?)
                    .max(body.vertices.next_remove_depth_demand(edge.v0)?).max(body.vertices.next_remove_depth_demand(edge.v1)?);
                (size_of::<Trim>() + size_of::<CoedgeId>(), 0)
            }
            Turn::Reserve(slot) => self.reserve_demand(slot),
            Turn::Label { domain, index } => {
                let n = PersistentLabel(self.labels(domain)[index]).decimal(&mut [0; 20]).len();
                (n, n)
            }
            Turn::Triangle(_) => (18 * size_of::<f32>() + 7 * size_of::<u32>(), 0),
            Turn::Edge { .. } => (6 * size_of::<f32>() + size_of::<u32>(), 0),
        };
        Ok(RetirementDemand { copy_bytes, capacity_bytes, depth, ..Default::default() })
    }

    fn begin(&mut self, body: &Body) -> Result<bool, ValueError> {
        let face = body.faces.get(self.face).ok_or_else(invalid)?;
        if !face.inners.is_empty() || !matches!(body.surfaces.get(face.surface), Some(Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Sphere { .. })) {
            return Ok(false);
        }
        let Some(ring) = face.outer else { return Ok(false); };
        let row = body.loops.get(ring).filter(|row| row.face == self.face).ok_or_else(invalid)?;
        self.surface = Some(face.surface);
        self.ring = Some(ring);
        self.first = Some(row.first);
        self.current = Some(row.first);
        self.flipped = face.flipped;
        self.face_label = face.label.0;
        self.turn = Turn::Trim;
        Ok(true)
    }

    fn read_trim(&mut self, body: &Body) -> Result<bool, ValueError> {
        let coedge = body.coedges.get(self.current.ok_or_else(invalid)?).ok_or_else(invalid)?;
        if Some(coedge.loop_id) != self.ring { return Ok(false); }
        let Some(trim) = coedge.pcurve.and_then(|id| body.curves2.get(id)) else { return Ok(false); };
        if !matches!(trim, Curve2::Line { .. }) { return Ok(false); }
        let edge = body.edges.get(coedge.edge).ok_or_else(invalid)?;
        let curve = body.curves3.get(edge.curve).ok_or_else(invalid)?;
        if !matches!(curve, Curve3::Line { .. } | Curve3::Circle { .. } | Curve3::Ellipse { .. }) { return Ok(false); }
        let get_uv = |t| { let p = trim.eval(t); [p.x, p.y] };
        let mut uv = [get_uv(coedge.prange.0), get_uv(coedge.prange.1)];
        if !uv.into_iter().flatten().all(f64::is_finite) || same(uv[0], uv[1])
            || close(uv[0][0], uv[1][0]) == close(uv[0][1], uv[1][1]) { return Ok(false); }
        let tolerance = edge.tol.value().max(1e-10);
        let surface = self.surface(body)?;
        for t in [0., 0.25, 0.5, 0.75, 1.] {
            let [u, v] = get_uv(coedge.prange.0 + (coedge.prange.1 - coedge.prange.0) * t);
            let Some(point) = surface.point_original(u, v) else { return Ok(false); };
            let actual = curve.eval(edge.range.0 + (edge.range.1 - edge.range.0) * t);
            if !(point.distance(actual) <= tolerance) { return Ok(false); }
        }
        let a = body.vertices.get(edge.v0).ok_or_else(invalid)?;
        let b = body.vertices.get(edge.v1).ok_or_else(invalid)?;
        if !(curve.eval(edge.range.0).distance(a.position) <= tolerance && curve.eval(edge.range.1).distance(b.position) <= tolerance) {
            return Ok(false);
        }
        let mut labels = [a.label.0, b.label.0];
        if !coedge.forward { uv.reverse(); labels.reverse(); }
        self.trims[self.count] = Trim { uv, vertices: labels, edge: edge.label.0, samples: 0 };
        self.count += 1;
        self.current = Some(coedge.next);
        if self.current == self.first { return self.finish_trims(body); }
        Ok(self.count < self.trims.len())
    }

    fn finish_trims(&mut self, body: &Body) -> Result<bool, ValueError> {
        let trims = &self.trims[..self.count];
        if !(3..=4).contains(&trims.len()) { return Ok(false); }
        let mut bounds = [[f64::INFINITY, f64::NEG_INFINITY]; 2];
        for uv in trims.iter().flat_map(|trim| trim.uv) {
            for (axis, coord) in uv.into_iter().enumerate() {
                bounds[axis][0] = bounds[axis][0].min(coord);
                bounds[axis][1] = bounds[axis][1].max(coord);
            }
        }
        let [[ua, ub], [va, vb]] = bounds;
        let sweep = ub - ua;
        let height = vb - va;
        if close(ua, ub) || close(va, vb) || sweep > TAU && !close(sweep, TAU) { return Ok(false); }
        let (radial, mixed, vertical, poles, factor) = match self.surface(body)? {
            Surface::Cylinder { frame, radius } if *radius > 0. =>
                (frame.x.norm().hypot(frame.y.norm()) * radius, 0., 0., [false; 2], 2.),
            Surface::Cone { frame, half_angle } if va >= 0. && *half_angle > 0. && *half_angle < std::f64::consts::FRAC_PI_2 => {
                let slope = frame.x.norm().hypot(frame.y.norm()) * half_angle.tan();
                (slope * vb, slope, 0., [va == 0., false], 2.)
            }
            Surface::Sphere { frame, radius } if *radius > 0. && va >= -std::f64::consts::FRAC_PI_2 && vb <= std::f64::consts::FRAC_PI_2 => {
                let axes = [frame.x, frame.y, frame.z];
                let size = axes.iter().map(|a| axes.iter().map(|b| a.dot(*b).abs()).sum::<f64>()).fold(0., f64::max).sqrt() * radius;
                (size, size * va.sin().abs().max(vb.sin().abs()), size, [va == -std::f64::consts::FRAC_PI_2, vb == std::f64::consts::FRAC_PI_2], 0.5)
            }
            _ => return Ok(false),
        };
        let apex = poles[0];
        let periodic = close(sweep, TAU);
        let mut sides = 0;
        for (i, trim) in trims.iter().enumerate() {
            let next = &trims[(i + 1) % trims.len()];
            if trim.vertices[1] != next.vertices[0] { return Ok(false); }
            if !same(trim.uv[1], next.uv[0]) && !((poles[0] && close(trim.uv[1][1], va) && close(next.uv[0][1], va)) || (poles[1] && close(trim.uv[1][1], vb) && close(next.uv[0][1], vb))) {
                return Ok(false);
            }
            let [a, b] = trim.uv;
            let side = if close(a[1], b[1]) && close(a[0].min(b[0]), ua) && close(a[0].max(b[0]), ub) {
                if close(a[1], va) { 1 } else if close(a[1], vb) { 2 } else { return Ok(false); }
            } else if close(a[0], b[0]) && close(a[1].min(b[1]), va) && close(a[1].max(b[1]), vb) {
                if close(a[0], ua) { 4 } else if close(a[0], ub) { 8 } else { return Ok(false); }
            } else { return Ok(false); };
            if sides & side != 0 { return Ok(false); }
            sides |= side;
        }
        if sides | u8::from(poles[0]) | (u8::from(poles[1]) << 1) != 15 { return Ok(false); }
        let cross = mixed * sweep * height;
        let bound = [radial * sweep * sweep + cross, vertical * height * height + cross];
        if !bound.into_iter().all(f64::is_finite) { return Err(invalid()); }
        let mut divisions = bound.map(|value| (factor * value / self.deflection).sqrt().ceil().max(1.) as usize);
        if matches!(self.surface(body)?, Surface::Cylinder { .. }) {
            divisions[0] = CircularRimPlan::new(radial, sweep, self.deflection, MAXIMUM_TRIANGLES / 2)?.segments();
        } else {
            divisions[0] = divisions[0].max((sweep / (TAU / 4.)).ceil() as usize);
        }
        if poles[0] && poles[1] { divisions[1] = divisions[1].max(2); }
        if grid_triangle_rows(divisions[1], poles).and_then(|n| n.checked_mul(divisions[0]))
            .is_none_or(|n| n > MAXIMUM_TRIANGLES) { return Err(limit()); }
        self.bounds = bounds;
        self.divisions = divisions;
        self.periodic = periodic;
        self.apex = apex;
        self.poles = poles;
        for trim in &mut self.trims[..self.count] {
            let latitudes = [trim.uv[0][1], trim.uv[1][1]];
            let collapsed = (poles[0] && latitudes == [va; 2]) || (poles[1] && latitudes == [vb; 2]);
            if !collapsed && !self.edges[..self.edge_count].contains(&trim.edge) {
                trim.samples = if close(latitudes[0], latitudes[1]) { divisions[0] } else { divisions[1] };
                insert_label(&mut self.edges, &mut self.edge_count, trim.edge);
            }
            for vertex in trim.vertices { insert_label(&mut self.vertices, &mut self.vertex_count, vertex); }
        }
        self.turn = Turn::Reserve(0);
        Ok(true)
    }

    fn allocate(&mut self, slot: usize) -> Result<usize, ValueError> {
        let count = if slot <= 6 { self.elements(slot) } else { 0 };
        let bytes = match slot {
            0 => reserve(&mut self.mesh.positions, count)?,
            1 => reserve(&mut self.mesh.normals, count)?,
            2 => reserve(&mut self.mesh.indices, count)?,
            3 => reserve(&mut self.mesh.vertex_ids, count)?,
            4 => reserve(&mut self.mesh.face_ids, count)?,
            5 => reserve(&mut self.mesh.edge_positions, count)?,
            6 => reserve(&mut self.mesh.edge_ids, count)?,
            7 => reserve(&mut self.references, DOMAINS.len())?,
            8..=10 => {
                let name = label(DOMAINS[slot - 8])?;
                let bytes = name.capacity();
                self.references.push((name, Vec::new()));
                bytes
            }
            11..=13 => {
                let domain = slot - 11;
                let count = self.labels(domain).len();
                reserve(&mut self.references[domain].1, count)?
            }
            _ => unreachable!(),
        };
        self.turn = if slot == 13 { Turn::Label { domain: 0, index: 0 } } else { Turn::Reserve(slot + 1) };
        Ok(bytes)
    }

    fn position(&self, surface: &Surface, [u, v]: Uv) -> Result<[f32; 3], ValueError> {
        let u = if self.periodic && close(u, self.bounds[0][1]) { self.bounds[0][0] } else { u };
        let point = sample(surface, u, v)?.0;
        let xyz = point.to_array().map(|axis| axis as f32);
        if !xyz.into_iter().all(f32::is_finite) || point.distance(Pnt3::from_array(xyz.map(f64::from))) > self.deflection * 0.5 { return Err(invalid()); }
        Ok(xyz)
    }

    fn vertex_id(&self, uv: Uv) -> u32 {
        for trim in &self.trims[..self.count] {
            for (point, label) in trim.uv.into_iter().zip(trim.vertices) {
                if same(point, uv) || ((self.poles[0] && point[1] == self.bounds[1][0]) || (self.poles[1] && point[1] == self.bounds[1][1])) && uv[1] == point[1] {
                    return self.labels(2).iter().position(|&x| x == label).map_or(u32::MAX, |i| i as u32);
                }
            }
        }
        u32::MAX
    }

    fn triangle(&mut self, surface: &Surface, index: usize) -> Result<bool, ValueError> {
        let [nu, nv] = self.divisions;
        let triangles_per_column = grid_triangle_rows(nv, self.poles).ok_or_else(limit)?;
        let u = index / triangles_per_column;
        let local = index % triangles_per_column + usize::from(self.poles[0]);
        let v = local / 2;
        let x = |i| lerp(self.bounds[0][0], self.bounds[0][1], i, nu);
        let y = |i| lerp(self.bounds[1][0], self.bounds[1][1], i, nv);
        let mut uv = if local % 2 == 0 { [[x(u), y(v)], [x(u+1), y(v)], [x(u+1), y(v+1)]] }
            else { [[x(u), y(v)], [x(u+1), y(v+1)], [x(u), y(v+1)]] };
        if self.flipped { uv.swap(1, 2); }
        let pos = [self.position(surface, uv[0])?, self.position(surface, uv[1])?, self.position(surface, uv[2])?];
        let [a,b,c] = pos.map(|xyz| Pnt3::from_array(xyz.map(f64::from)));
        let Some(normal) = (b-a).cross(c-a).normalized() else { return Ok(false); };
        let base = (self.mesh.positions.len() / 3) as u32;
        for ([u,v], xyz) in uv.into_iter().zip(pos) {
            let oriented = sample(surface, u, v)?.1
                .map(|n| if self.flipped { -n } else { n }).unwrap_or(normal);
            self.mesh.positions.extend(xyz);
            self.mesh.normals.extend(oriented.to_array().map(|x| x as f32));
            let pick = self.vertex_id([u,v]);
            self.mesh.vertex_ids.push(pick);
        }
        self.mesh.indices.extend([base, base+1, base+2]);
        self.mesh.face_ids.push(0);
        Ok(true)
    }

    /// ⏱️ Advances one funded event against the unchanged original topology.
    pub fn step(&mut self, body: &Body, face: FaceId, revision: u64, grant: Grant) -> Result<(AxialFacePreviewStep, Progress), ValueError> {
        let demand = self.demand(body, face, revision)?;
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) {
            return Ok((AxialFacePreviewStep::Working, Default::default()));
        }
        let mut progress = Progress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match self.turn {
            Turn::Begin => if !self.begin(body)? { return Ok((AxialFacePreviewStep::Unsupported, progress)); },
            Turn::Trim => if !self.read_trim(body)? { return Ok((AxialFacePreviewStep::Unsupported, progress)); },
            Turn::Reserve(slot) => progress.retained_capacity_bytes = self.allocate(slot)?,
            Turn::Label { domain, index } => {
                let key = self.labels(domain)[index];
                let value = label(PersistentLabel(key).decimal(&mut [0;20]))?;
                progress.retained_capacity_bytes = value.capacity();
                self.references[domain].1.push(value);
                self.turn = if index + 1 < self.labels(domain).len() { Turn::Label { domain, index: index + 1 } }
                    else if domain < 2 { Turn::Label { domain: domain + 1, index: 0 } }
                    else { Turn::Triangle(0) };
            }
            Turn::Triangle(index) => {
                if !self.triangle(self.surface(body)?, index)? { progress.copied_bytes = 0; }
                self.turn = if index + 1 == self.triangle_count() { Turn::Edge { trim: 0, segment: 0 } }
                    else { Turn::Triangle(index + 1) };
            }
            Turn::Edge { trim, segment } => {
                if trim == self.count {
                    if self.mesh.indices.is_empty() { return Err(invalid()); }
                    self.mesh.component_references = ComponentReferenceTable::from_entries(take(&mut self.references));
                    progress.copied_bytes = 0;
                    return Ok((AxialFacePreviewStep::Ready(take(&mut self.mesh)), progress));
                }
                let row = self.trims[trim];
                if row.samples == 0 {
                    self.turn = Turn::Edge { trim: trim + 1, segment: 0 };
                    progress.copied_bytes = 0;
                } else {
                    let point = |i| self.position(self.surface(body)?, std::array::from_fn(|axis| lerp(row.uv[0][axis], row.uv[1][axis], i, row.samples)));
                    let (a,b) = (point(segment)?, point(segment + 1)?);
                    let edge_id = self.labels(1).iter().position(|&label| label == row.edge).ok_or_else(invalid)? as u32;
                    self.mesh.edge_positions.extend(a);
                    self.mesh.edge_positions.extend(b);
                    self.mesh.edge_ids.push(edge_id);
                    self.turn = if segment + 1 == row.samples { Turn::Edge { trim: trim + 1, segment: 0 } }
                        else { Turn::Edge { trim, segment: segment + 1 } };
                }
            }
        }
        if !progress.fits(grant) {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "axial face preview exceeded its grant").with_retained_progress(progress));
        }
        Ok((AxialFacePreviewStep::Working, progress))
    }
}
