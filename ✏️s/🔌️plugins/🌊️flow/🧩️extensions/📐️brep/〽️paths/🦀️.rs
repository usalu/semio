//! 〽️ Curves, edges, wires and face outlines read as one directed path of exact curve pieces, and the operators that
//! divide, frame, offset, trim, join and project such paths.

use crate::planes::frame_value;
use crate::staged::{deferred, each, listed, number, object, once, triple, Ledger, Stages};
use flow::authoring::{read_integer, read_number};
use neural_engine::{Dictionary, EvalError};
use semio_framework_3d_brep_curve::curve_ops::{arc_length, interpolate_curve, param_at_length, reverse_nurbs, split_nurbs, ParamMethod};
use semio_framework_3d_brep_curve::{Curve3, NurbsCurve3};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle, ShapeRoot, ShapeValue, ShapeWire};
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_representation::topology::history::PersistentLabel;
use semio_framework_3d_brep_representation::topology::{Body, Edge, Vertex};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_vector::matrix::Frame3;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};
use semio_framework_value::DslValue;
use semio_s_spatial_kernel_semio_session::{map_kernel_error, read_geometry, read_geometry_list, read_xyz};

const LENGTH_TOLERANCE: f64 = 1e-10;
/// 🤏️ Distance below which two curve ends count as the same point.
pub const JOIN_TOLERANCE: f64 = 1e-6;
const SAMPLES: usize = 64;
/// 🔢️ The largest number of divisions, grid lines or copies one operator accepts.
pub const COUNT_LIMIT: i64 = 4096;

fn invalid(message: impl Into<String>) -> EvalError {
    EvalError::InvalidInput(message.into())
}

/// 🔢️ Reads a whole number between a lower bound and the common limit.
pub fn read_count(input: &Dictionary, key: &str, least: i64) -> Result<usize, EvalError> {
    let count = read_integer(input, key)?;
    if (least..=COUNT_LIMIT).contains(&count) {
        Ok(count as usize)
    } else {
        Err(invalid(format!("{key} must be between {least} and {COUNT_LIMIT}")))
    }
}

/// 🧵️ One curve traversed from parameter `from` to parameter `to`.
#[derive(Clone)]
pub struct Piece {
    pub curve: Curve3,
    pub from: f64,
    pub to: f64,
}

impl Piece {
    fn range(&self) -> (f64, f64) {
        (self.from.min(self.to), self.from.max(self.to))
    }

    pub fn start(&self) -> Pnt3 {
        self.curve.eval(self.from)
    }

    pub fn end(&self) -> Pnt3 {
        self.curve.eval(self.to)
    }

    pub fn length(&self) -> f64 {
        let (low, high) = self.range();
        arc_length(&self.curve, low, high, LENGTH_TOLERANCE)
    }

    fn parameter(&self, length: f64) -> f64 {
        let (low, high) = self.range();
        if self.from <= self.to {
            param_at_length(&self.curve, low, high, length, LENGTH_TOLERANCE)
        } else {
            param_at_length(&self.curve, low, high, self.length() - length, LENGTH_TOLERANCE)
        }
    }

    fn direction(&self, parameter: f64) -> Result<Vec3, EvalError> {
        let tangent = self.curve.tangent(parameter).ok_or_else(|| invalid("the curve has a point without a tangent"))?;
        Ok(if self.from <= self.to { tangent } else { -tangent })
    }

    fn reversed(&self) -> Piece {
        Piece { curve: self.curve.clone(), from: self.to, to: self.from }
    }

    fn samples(&self, count: usize) -> impl Iterator<Item = f64> + '_ {
        (0..=count).map(move |index| self.from + (self.to - self.from) * index as f64 / count as f64)
    }

    fn is_straight(&self) -> bool {
        let (start, end) = (self.start(), self.end());
        let Some(direction) = (end - start).normalized() else { return false };
        self.samples(8).all(|parameter| (self.curve.eval(parameter) - start).cross(direction).norm() <= JOIN_TOLERANCE)
    }

    /// ⭕️ The centre, axis and radius when the piece is a circular arc.
    fn circle(&self) -> Option<(Pnt3, Vec3, f64)> {
        let quarter = |share: f64| self.curve.eval(self.from + (self.to - self.from) * share);
        let (a, b, c) = (quarter(0.0), quarter(0.25), quarter(0.5));
        let (u, v) = (b - a, c - a);
        let normal = u.cross(v);
        let denominator = 2.0 * normal.dot(normal);
        if denominator <= f64::EPSILON {
            return None;
        }
        let center = a + (normal.cross(u) * v.dot(v) + v.cross(normal) * u.dot(u)) * (1.0 / denominator);
        let radius = a.distance(center);
        let axis = normal.normalized()?;
        let round = self.samples(16).all(|parameter| {
            let spoke = self.curve.eval(parameter) - center;
            (spoke.norm() - radius).abs() <= JOIN_TOLERANCE && spoke.dot(axis).abs() <= JOIN_TOLERANCE
        });
        round.then_some((center, axis, radius))
    }

    /// 🧮️ The piece as one curve whose whole domain it is, oriented from start to end.
    fn curve_alone(&self) -> Result<Curve3, EvalError> {
        let (low, high) = self.range();
        let reversed = self.from > self.to;
        Ok(match &self.curve {
            Curve3::Line { .. } => Curve3::Line { origin: self.start(), dir: self.end() - self.start() },
            Curve3::Circle { .. } | Curve3::Ellipse { .. } if !reversed && (high - low - std::f64::consts::TAU).abs() <= 1e-12 && low.abs() <= 1e-12 => self.curve.clone(),
            curve => {
                let mut nurbs = match curve {
                    Curve3::Nurbs { knots, controls, weights } => {
                        let mut whole = NurbsCurve3 { knots: knots.clone(), controls: controls.clone(), weights: weights.clone() };
                        let (first, last) = curve.domain();
                        if low > first + 1e-12 {
                            whole = split_nurbs(&whole, low).1;
                        }
                        if high < last - 1e-12 {
                            whole = split_nurbs(&whole, high).0;
                        }
                        whole
                    }
                    curve => curve.to_nurbs((low, high)),
                };
                if reversed {
                    nurbs = reverse_nurbs(&nurbs);
                }
                Curve3::Nurbs { knots: nurbs.knots, controls: nurbs.controls, weights: nurbs.weights }
            }
        })
    }
}

/// 〽️ A connected chain of pieces.
#[derive(Clone)]
pub struct Path {
    pub pieces: Vec<Piece>,
    pub closed: bool,
}

impl Path {
    fn start(&self) -> Pnt3 {
        self.pieces[0].start()
    }

    fn end(&self) -> Pnt3 {
        self.pieces[self.pieces.len() - 1].end()
    }

    pub fn length(&self) -> f64 {
        self.pieces.iter().map(Piece::length).sum()
    }

    fn reversed(&self) -> Path {
        Path { pieces: self.pieces.iter().rev().map(Piece::reversed).collect(), closed: self.closed }
    }

    /// 📍️ The piece index and parameter at an arc length from the start.
    fn locate(&self, lengths: &[f64], at: f64) -> (usize, f64) {
        let mut rest = at.max(0.0);
        for (index, length) in lengths.iter().enumerate() {
            if rest <= *length || index + 1 == lengths.len() {
                return (index, self.pieces[index].parameter(rest.min(*length)));
            }
            rest -= length;
        }
        (0, self.pieces[0].from)
    }

    fn at(&self, lengths: &[f64], length: f64) -> Result<(Pnt3, Vec3), EvalError> {
        let (index, parameter) = self.locate(lengths, length);
        let piece = &self.pieces[index];
        Ok((piece.curve.eval(parameter), piece.direction(parameter)?))
    }

    fn lengths(&self) -> Vec<f64> {
        self.pieces.iter().map(Piece::length).collect()
    }

    /// ✂️ The part between two arc lengths.
    fn between(&self, start: f64, end: f64) -> Path {
        let lengths = self.lengths();
        let mut pieces = Vec::new();
        let mut before = 0.0;
        for (piece, length) in self.pieces.iter().zip(&lengths) {
            let (low, high) = ((start - before).max(0.0), (end - before).min(*length));
            if high - low > JOIN_TOLERANCE {
                pieces.push(Piece { curve: piece.curve.clone(), from: piece.parameter(low), to: piece.parameter(high) });
            }
            before += length;
        }
        Path { pieces, closed: false }
    }

    fn sampled(&self) -> Vec<Pnt3> {
        self.pieces.iter().flat_map(|piece| piece.samples(16).map(|parameter| piece.curve.eval(parameter)).collect::<Vec<_>>()).collect()
    }
}

/// 📥️ Reads a curve, edge, wire or face outline as a path.
pub fn read_path(kernel: &Brep, handle: &GeometryHandle) -> Result<Path, EvalError> {
    let shape = kernel.export_shape(handle).map_err(|error| map_kernel_error(&error))?;
    let body = &shape.body;
    let broken = || invalid("the curve topology is incomplete");
    let along = |edge, forward: bool| -> Result<Piece, EvalError> {
        let edge: &Edge = body.edges.get(edge).ok_or_else(broken)?;
        let curve = body.curves3.get(edge.curve).ok_or_else(broken)?.clone();
        let (from, to) = if forward { edge.range } else { (edge.range.1, edge.range.0) };
        Ok(Piece { curve, from, to })
    };
    let (mut pieces, closed) = match &shape.root {
        ShapeRoot::Curve { curve, .. } => {
            let (low, high) = curve.domain();
            let (from, to) = if low.is_finite() && high.is_finite() { (low, high) } else { (0.0, 1.0) };
            let closed = curve.eval(from).distance(curve.eval(to)) <= JOIN_TOLERANCE;
            (vec![Piece { curve: curve.clone(), from, to }], closed)
        }
        ShapeRoot::Edge(edge) => {
            let piece = along(*edge, true)?;
            let closed = piece.start().distance(piece.end()) <= JOIN_TOLERANCE;
            (vec![piece], closed)
        }
        ShapeRoot::Wire(wire) => (wire.members.iter().map(|&(edge, forward)| along(edge, forward)).collect::<Result<_, _>>()?, wire.closed),
        ShapeRoot::Face(face) => {
            let outer = body.faces.get(*face).and_then(|face| face.outer).ok_or_else(broken)?;
            let ring = body.loop_coedges(outer).into_iter().map(|coedge| body.coedges.get(coedge).ok_or_else(broken).and_then(|coedge| along(coedge.edge, coedge.forward))).collect::<Result<_, _>>()?;
            (ring, true)
        }
        _ => return Err(invalid("the input must be a curve, edge, wire or face")),
    };
    pieces.retain(|piece| piece.length() > JOIN_TOLERANCE);
    if pieces.is_empty() {
        return Err(invalid("the curve has no length"));
    }
    Ok(Path { pieces, closed })
}

fn import(kernel: &mut Brep, shape: ShapeValue) -> Result<GeometryHandle, EvalError> {
    kernel.import_shape(&shape).map_err(|error| map_kernel_error(&error))
}

/// ➰️ Registers one curve in the kernel.
pub fn create_curve(kernel: &mut Brep, curve: Curve3) -> Result<GeometryHandle, EvalError> {
    import(kernel, ShapeValue { root: ShapeRoot::Curve { curve, label: PersistentLabel(0) }, body: Body::default() })
}

/// 🧵️ Registers a path in the kernel: a single piece as a curve, a chain as a wire.
pub fn create_path(kernel: &mut Brep, path: &Path) -> Result<GeometryHandle, EvalError> {
    if let [piece] = path.pieces.as_slice() {
        return create_curve(kernel, piece.curve_alone()?);
    }
    let mut body = Body::default();
    let mut corners: Vec<(Pnt3, _)> = Vec::new();
    let mut vertex = |body: &mut Body, position: Pnt3| match corners.iter().find(|(known, _)| known.distance(position) <= JOIN_TOLERANCE) {
        Some((_, id)) => *id,
        None => {
            let label = body.new_label();
            let id = body.vertices.insert(Vertex { position, tol: Tol::DEFAULT, label });
            corners.push((position, id));
            id
        }
    };
    let (mut members, mut vertices) = (Vec::new(), Vec::new());
    for piece in &path.pieces {
        let (low, high) = piece.range();
        let forward = piece.from <= piece.to;
        let (first, last) = (vertex(&mut body, piece.curve.eval(low)), vertex(&mut body, piece.curve.eval(high)));
        if vertices.is_empty() {
            vertices.push(if forward { first } else { last });
        }
        vertices.push(if forward { last } else { first });
        let curve = body.curves3.insert(piece.curve.clone());
        let label = body.new_label();
        members.push((body.edges.insert(Edge { curve, range: (low, high), v0: first, v1: last, tol: Tol::DEFAULT, label }), forward));
    }
    if path.closed {
        vertices.pop();
    }
    let label = body.new_label();
    import(kernel, ShapeValue { root: ShapeRoot::Wire(ShapeWire { members, vertices, closed: path.closed, label }), body })
}

/// 👣️ The arc lengths that divide a path into `count` equal parts.
pub fn stations(path: &Path, count: usize) -> Vec<f64> {
    let length = path.length();
    let points = if path.closed { count } else { count + 1 };
    (0..points).map(|index| length * index as f64 / count as f64).collect()
}

struct Division {
    path: Option<Path>,
    lengths: Vec<f64>,
    points: Vec<DslValue>,
    tangents: Vec<DslValue>,
    parameters: Vec<DslValue>,
}

/// ➗️ Points, tangents and length fractions that divide a curve into equal parts.
pub fn divide(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let curve = read_geometry(input, "curve")?;
    let count = read_count(input, "count", 1)?;
    Ok(deferred(move |kernel, _| {
        let path = read_path(kernel, &curve)?;
        let (lengths, total, at) = (path.lengths(), path.length(), stations(&path, count));
        let state = Division { path: Some(path), lengths, points: Vec::new(), tangents: Vec::new(), parameters: Vec::new() };
        Ok(each(
            at.len(),
            state,
            move |state, index, _, _| {
                let path = state.path.as_ref().ok_or_else(|| invalid("the curve is absent"))?;
                let (point, tangent) = path.at(&state.lengths, at[index])?;
                state.points.push(triple("point", point.to_array())?);
                state.tangents.push(triple("vector", tangent.to_array())?);
                state.parameters.push(number(at[index] / total)?);
                Ok(())
            },
            |state, _, _| Ok(object([("points", listed(state.points)), ("tangents", listed(state.tangents)), ("parameters", listed(state.parameters))])),
        ))
    }))
}

struct Framing {
    path: Path,
    lengths: Vec<f64>,
    last: Option<(Pnt3, Vec3, Vec3)>,
    planes: Vec<DslValue>,
}

fn carried(last: (Pnt3, Vec3, Vec3), point: Pnt3, tangent: Vec3) -> Vec3 {
    let (previous, previous_tangent, reference) = last;
    let chord = point - previous;
    let squared = chord.dot(chord);
    if squared <= f64::EPSILON {
        return reference;
    }
    let mirrored = reference - chord * (2.0 * chord.dot(reference) / squared);
    let mirrored_tangent = previous_tangent - chord * (2.0 * chord.dot(previous_tangent) / squared);
    let turn = tangent - mirrored_tangent;
    let turned = turn.dot(turn);
    if turned <= f64::EPSILON {
        mirrored
    } else {
        mirrored - turn * (2.0 * turn.dot(mirrored) / turned)
    }
}

/// 🚂️ The rotation-minimising frames of a path at the given stations.
fn frame_at(state: &mut Framing, length: f64) -> Result<Frame3, EvalError> {
    let (point, tangent) = state.path.at(&state.lengths, length)?;
    let reference = match state.last {
        Some(last) => carried(last, point, tangent),
        None => {
            let up = if tangent.dot(Vec3::Z).abs() < 0.9 { Vec3::Z } else { Vec3::X };
            up - tangent * up.dot(tangent)
        }
    };
    let frame = Frame3::from_x_z(point, reference, tangent).ok_or_else(|| invalid("the curve frame is undefined"))?;
    state.last = Some((point, tangent, frame.x));
    Ok(frame)
}

/// 🖼️ Planes perpendicular to a curve at equal distances, turned as little as possible from one to the next.
pub fn frames(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let curve = read_geometry(input, "curve")?;
    let count = read_count(input, "count", 1)?;
    Ok(deferred(move |kernel, _| {
        let path = read_path(kernel, &curve)?;
        let at = stations(&path, count);
        let state = Framing { lengths: path.lengths(), path, last: None, planes: Vec::new() };
        Ok(each(
            at.len(),
            state,
            move |state, index, _, _| {
                let frame = frame_at(state, at[index])?;
                state.planes.push(frame_value(&frame)?);
                Ok(())
            },
            |state, _, _| Ok(object([("planes", listed(state.planes))])),
        ))
    }))
}

/// 🚂️ `count` frames spread evenly along a path, the first at its start and on an open path the last at its end.
pub fn frames_along(path: Path, count: usize) -> Result<Vec<Frame3>, EvalError> {
    let segments = if path.closed { count } else { count.saturating_sub(1).max(1) };
    let mut at = stations(&path, segments);
    at.truncate(count);
    let mut state = Framing { lengths: path.lengths(), path, last: None, planes: Vec::new() };
    at.into_iter().map(|length| frame_at(&mut state, length)).collect()
}

/// 🪓️ The part of a curve between two fractions of its length.
pub fn trim(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let curve = read_geometry(input, "curve")?;
    let (start, end) = (read_number(input, "start")?, read_number(input, "end")?);
    if !(0.0..=1.0).contains(&start) || !(0.0..=1.0).contains(&end) || start >= end {
        return Err(invalid("start and end must be fractions with 0 <= start < end <= 1"));
    }
    Ok(once(move |kernel, ledger| {
        let path = read_path(kernel, &curve)?;
        let length = path.length();
        let part = path.between(start * length, end * length);
        if part.pieces.is_empty() {
            return Err(invalid("the trimmed part is shorter than the tolerance"));
        }
        let handle = create_path(kernel, &part)?;
        Ok(object([("result", ledger.publish(kernel, handle)?)]))
    }))
}

/// 🔗️ Appends paths end to end in the given order, reversing where an end meets an end.
pub fn chain(paths: Vec<Path>) -> Result<Path, EvalError> {
    let mut paths = paths.into_iter();
    let mut chain = paths.next().ok_or_else(|| invalid("at least one curve is needed"))?;
    for (index, next) in paths.enumerate() {
        let touches = |end: Pnt3| end.distance(next.start()) <= JOIN_TOLERANCE || end.distance(next.end()) <= JOIN_TOLERANCE;
        if !touches(chain.end()) && index == 0 && touches(chain.start()) {
            chain = chain.reversed();
        }
        let next = if chain.end().distance(next.start()) <= JOIN_TOLERANCE {
            next
        } else if chain.end().distance(next.end()) <= JOIN_TOLERANCE {
            next.reversed()
        } else {
            return Err(invalid(format!("curve {} does not meet the end of the chain before it", index + 1)));
        };
        chain.pieces.extend(next.pieces);
    }
    chain.closed = chain.start().distance(chain.end()) <= JOIN_TOLERANCE;
    Ok(chain)
}

/// 🔗️ One wire from curves that meet end to end.
pub fn join(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let curves = read_geometry_list(input, "curves")?;
    if curves.is_empty() {
        return Err(invalid("at least one curve is needed"));
    }
    let count = curves.len();
    Ok(each(
        count,
        Vec::new(),
        move |paths: &mut Vec<Path>, index, kernel, _| {
            paths.push(read_path(kernel, &curves[index])?);
            Ok(())
        },
        |paths, kernel, ledger| {
            let handle = create_path(kernel, &chain(paths)?)?;
            Ok(object([("wire", ledger.publish(kernel, handle)?)]))
        },
    ))
}

/// 🧭️ The unit normal of the plane a path lies in, turning counterclockwise around it.
fn path_normal(path: &Path, given: Vec3) -> Result<Vec3, EvalError> {
    let points = path.sampled();
    let origin = points[0];
    let normal = match given.normalized() {
        Some(normal) => normal,
        None => {
            let area = points.iter().zip(points.iter().cycle().skip(1)).fold(Vec3::ZERO, |sum, (a, b)| sum + (*a - origin).cross(*b - origin));
            match area.normalized().filter(|_| area.norm() > JOIN_TOLERANCE) {
                Some(normal) => normal,
                None => {
                    let along = (path.end() - origin).normalized().ok_or_else(|| invalid("give the normal of the offset plane"))?;
                    let flat = Vec3::Z - along * Vec3::Z.dot(along);
                    flat.normalized().ok_or_else(|| invalid("give the normal of the offset plane for a line along z"))?
                }
            }
        }
    };
    if points.iter().any(|point| (*point - origin).dot(normal).abs() > JOIN_TOLERANCE * (1.0 + point.distance(origin))) {
        return Err(invalid("the curve does not lie in one plane with this normal"));
    }
    Ok(normal)
}

fn offset_piece(piece: &Piece, normal: Vec3, distance: f64) -> Result<Option<Piece>, EvalError> {
    let outward = piece.direction(piece.from)?.cross(normal);
    if piece.is_straight() {
        let shift = outward * distance;
        return Ok(Some(Piece { curve: Curve3::Line { origin: piece.start() + shift, dir: piece.end() - piece.start() }, from: 0.0, to: 1.0 }));
    }
    let Some((center, _, radius)) = piece.circle() else { return Ok(None) };
    let side = if (piece.start() - center).dot(outward) >= 0.0 { 1.0 } else { -1.0 };
    let scaled = radius + side * distance;
    if scaled <= JOIN_TOLERANCE {
        return Err(invalid("the offset distance reaches the centre of an arc"));
    }
    let factor = scaled / radius;
    let curve = match &piece.curve {
        Curve3::Circle { frame, .. } => Curve3::Circle { frame: *frame, radius: scaled },
        curve => {
            let nurbs = match curve {
                Curve3::Nurbs { knots, controls, weights } => NurbsCurve3 { knots: knots.clone(), controls: controls.clone(), weights: weights.clone() },
                curve => curve.to_nurbs(piece.range()),
            };
            Curve3::Nurbs { knots: nurbs.knots, controls: nurbs.controls.iter().map(|control| center + (*control - center) * factor).collect(), weights: nurbs.weights }
        }
    };
    Ok(Some(Piece { curve, from: piece.from, to: piece.to }))
}

fn miter(first: &mut Piece, second: &mut Piece) -> Result<(), EvalError> {
    if first.end().distance(second.start()) <= JOIN_TOLERANCE {
        return Ok(());
    }
    let corner = || invalid("corners between arcs and other curves must be tangent to be offset");
    let (Curve3::Line { origin: a, dir: u }, Curve3::Line { origin: c, dir: v }) = (first.curve.clone(), second.curve.clone()) else { return Err(corner()) };
    let across = u.cross(v);
    let squared = across.dot(across);
    if squared <= f64::EPSILON * u.dot(u) * v.dot(v) {
        return Err(invalid("the curve folds back on itself and cannot be offset"));
    }
    let along_first = (c - a).cross(v).dot(across) / squared;
    let along_second = (c - a).cross(u).dot(across) / squared;
    first.to = along_first;
    second.from = along_second;
    Ok(())
}

fn offset_path(path: &Path, normal: Vec3, distance: f64) -> Result<Option<Path>, EvalError> {
    let mut pieces = Vec::new();
    for piece in &path.pieces {
        match offset_piece(piece, normal, distance)? {
            Some(moved) => pieces.push(moved),
            None => return Ok(None),
        }
    }
    let count = pieces.len();
    for index in 0..count.saturating_sub(usize::from(!path.closed)) {
        let next = (index + 1) % count;
        if next == index {
            continue;
        }
        let (mut first, mut second) = (pieces[index].clone(), pieces[next].clone());
        miter(&mut first, &mut second)?;
        (pieces[index], pieces[next]) = (first, second);
    }
    if pieces.iter().any(|piece| matches!(piece.curve, Curve3::Line { .. }) && piece.to <= piece.from) {
        return Err(invalid("the offset distance collapses a segment of the curve"));
    }
    Ok(Some(Path { pieces, closed: path.closed }))
}

fn fitted(points: &[Pnt3]) -> Result<Curve3, EvalError> {
    let nurbs = interpolate_curve(points, 3.min(points.len() - 1), ParamMethod::Centripetal, None, false).ok_or_else(|| invalid("the curve could not be fitted through the computed points"))?;
    Ok(Curve3::Nurbs { knots: nurbs.knots, controls: nurbs.controls, weights: nurbs.weights })
}

/// ↔️ A parallel curve in the curve plane; positive distances go outward of a counterclockwise loop.
///
/// Lines and arcs are offset exactly. Any other single curve is fitted through offset points.
pub fn offset(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let curve = read_geometry(input, "curve")?;
    let distance = read_number(input, "distance")?;
    let normal = Vec3::from_array(read_xyz(input, "normal")?);
    Ok(once(move |kernel, ledger| {
        let path = read_path(kernel, &curve)?;
        let normal = path_normal(&path, normal)?;
        let handle = match offset_path(&path, normal, distance)? {
            Some(moved) => create_path(kernel, &moved)?,
            None => {
                let [piece] = path.pieces.as_slice() else { return Err(invalid("a chain can only be offset when it consists of lines and arcs")) };
                let mut points = Vec::with_capacity(SAMPLES * 2 + 1);
                for parameter in piece.samples(SAMPLES * 2) {
                    let tangent = piece.direction(parameter)?;
                    let bend = piece.curve.curvature(parameter);
                    let toward = piece.curve.d2(parameter).dot(tangent.cross(normal));
                    if toward < 0.0 && distance < 0.0 && -distance * bend >= 1.0 || toward > 0.0 && distance > 0.0 && distance * bend >= 1.0 {
                        return Err(invalid("the offset distance exceeds the radius of curvature"));
                    }
                    points.push(piece.curve.eval(parameter) + tangent.cross(normal) * distance);
                }
                create_curve(kernel, fitted(&points)?)?
            }
        };
        Ok(object([("result", ledger.publish(kernel, handle)?)]))
    }))
}

fn surface_of(kernel: &Brep, handle: &GeometryHandle) -> Result<Surface, EvalError> {
    let shape = kernel.export_shape(handle).map_err(|error| map_kernel_error(&error))?;
    match &shape.root {
        ShapeRoot::Surface { surface, .. } => Ok(surface.clone()),
        ShapeRoot::Face(face) => shape.body.faces.get(*face).and_then(|face| shape.body.surfaces.get(face.surface)).cloned().ok_or_else(|| invalid("the face has no surface")),
        _ => Err(invalid("the target must be a surface or a face")),
    }
}

/// 🪄️ Registers the surface under a face, or the surface itself, as an intermediate handle.
pub fn surface_handle(kernel: &mut Brep, ledger: &mut Ledger, target: &GeometryHandle) -> Result<GeometryHandle, EvalError> {
    let surface = surface_of(kernel, target)?;
    let handle = import(kernel, ShapeValue { root: ShapeRoot::Surface { surface, label: PersistentLabel(0) }, body: Body::default() })?;
    Ok(ledger.scratch(handle))
}

fn flattened(path: &Path, frame: &Frame3) -> Path {
    let drop = |point: Pnt3| point + frame.z * -(point - frame.origin).dot(frame.z);
    let pieces = path
        .pieces
        .iter()
        .map(|piece| {
            if piece.is_straight() {
                let (start, end) = (drop(piece.start()), drop(piece.end()));
                return Piece { curve: Curve3::Line { origin: start, dir: end - start }, from: 0.0, to: 1.0 };
            }
            let nurbs = match &piece.curve {
                Curve3::Nurbs { knots, controls, weights } => NurbsCurve3 { knots: knots.clone(), controls: controls.clone(), weights: weights.clone() },
                curve => curve.to_nurbs(piece.range()),
            };
            let curve = Curve3::Nurbs { knots: nurbs.knots, controls: nurbs.controls.iter().map(|control| drop(*control)).collect(), weights: nurbs.weights };
            match &piece.curve {
                Curve3::Nurbs { .. } => Piece { curve, from: piece.from, to: piece.to },
                _ if piece.from <= piece.to => Piece { from: curve.domain().0, to: curve.domain().1, curve },
                _ => Piece { from: curve.domain().1, to: curve.domain().0, curve },
            }
        })
        .collect();
    Path { pieces, closed: path.closed }
}

struct Projection {
    path: Path,
    lengths: Vec<f64>,
    target: GeometryHandle,
    points: Vec<Pnt3>,
}

/// 🔦️ A curve dropped onto the surface under a face, along the surface normals.
///
/// Projection onto a plane is exact. On curved surfaces the result is fitted through projected points.
pub fn project(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let curve = read_geometry(input, "curve")?;
    let surface = read_geometry(input, "surface")?;
    Ok(deferred(move |kernel, ledger| {
        let path = read_path(kernel, &curve)?;
        if let Surface::Plane { frame } = surface_of(kernel, &surface)? {
            let flat = flattened(&path, &frame);
            if flat.pieces.iter().any(|piece| piece.length() <= JOIN_TOLERANCE) {
                return Err(invalid("the curve is perpendicular to the plane and projects to a point"));
            }
            return Ok(once(move |kernel, ledger| {
                let handle = create_path(kernel, &flat)?;
                Ok(object([("result", ledger.publish(kernel, handle)?)]))
            }));
        }
        let target = surface_handle(kernel, ledger, &surface)?;
        let lengths = path.lengths();
        let total = path.length();
        let count = SAMPLES;
        let state = Projection { path, lengths, target, points: Vec::new() };
        Ok(each(
            count + 1,
            state,
            move |state, index, kernel, _| {
                let (point, _) = state.path.at(&state.lengths, total * index as f64 / count as f64)?;
                let (_, _, foot, _) = kernel.surface_closest_uv(&state.target, point.to_array()).map_err(|error| map_kernel_error(&error))?;
                let foot = Pnt3::from_array(foot);
                if state.points.last().is_none_or(|last| last.distance(foot) > JOIN_TOLERANCE) {
                    state.points.push(foot);
                }
                Ok(())
            },
            |state, kernel, ledger| {
                if state.points.len() < 2 {
                    return Err(invalid("the curve projects to a point"));
                }
                let handle = create_curve(kernel, fitted(&state.points)?)?;
                Ok(object([("result", ledger.publish(kernel, handle)?)]))
            },
        ))
    }))
}
