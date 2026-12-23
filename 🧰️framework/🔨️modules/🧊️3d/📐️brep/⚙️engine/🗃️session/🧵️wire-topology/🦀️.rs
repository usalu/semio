//! 🧵️ Exact curves as wire topology: analytic and B-spline pieces that build a wire of real edges, read back from one,
//! and are measured, sampled, split and reversed without ever becoming polylines.
//! See [`super`].

use super::*;
use semio_framework_3d_brep_construction::euler::make_edge;
use semio_framework_3d_brep_curve::bspline::KnotVector;
use semio_framework_3d_brep_curve::curve_ops::{arc_length, param_at_length, reverse_nurbs, split_nurbs};
use semio_framework_3d_brep_curve::NurbsCurve3;

const JOINT: f64 = 1e-6;
const ARC_SAMPLES_PER_TURN: f64 = 64.0;
const SPAN_SAMPLES: usize = 16;
const RATIONAL_SLICES: usize = 4;
/// 📏️ 8-point Gauss-Legendre nodes (mirrored about 0) and weights on `[-1, 1]`, exact through degree 15.
const GAUSS: [(f64, f64); 4] = [(0.183_434_642_495_649_8, 0.362_683_783_378_362), (0.525_532_409_916_329, 0.313_706_645_877_887_3), (0.796_666_477_413_626_7, 0.222_381_034_453_374_5), (0.960_289_856_497_536_3, 0.101_228_536_290_376_3)];

/// ➰️ One exact piece of a curve, traversed from its start to its end.
#[derive(Clone, Debug, PartialEq)]
pub enum CurvePiece {
    Line { from: EVec3, to: EVec3 },
    /// 🌙️ The circular arc from `from` around `center`, counterclockwise about `normal` by `sweep` (`0 < sweep <= 2π`).
    Arc { center: EVec3, normal: EVec3, from: EVec3, sweep: f64 },
    /// 🎛️ A B-spline over its own whole domain.
    Spline { degree: usize, knots: Vec<f64>, controls: Vec<EVec3>, weights: Vec<f64> },
}

fn point(position: Pnt3) -> EVec3 {
    [position.x, position.y, position.z]
}

fn near(a: EVec3, b: EVec3) -> bool {
    pnt(a).distance(pnt(b)) <= JOINT
}

fn spline(curve: NurbsCurve3) -> CurvePiece {
    CurvePiece::Spline { degree: curve.knots.degree, knots: curve.knots.knots, controls: curve.controls.into_iter().map(point).collect(), weights: curve.weights }
}

impl CurvePiece {
    fn nurbs(&self) -> Option<NurbsCurve3> {
        match self {
            Self::Spline { degree, knots, controls, weights } => Some(NurbsCurve3 { knots: KnotVector { knots: knots.clone(), degree: *degree }, controls: controls.iter().copied().map(pnt).collect(), weights: weights.clone() }),
            _ => None,
        }
    }

    /// 📈️ The supporting curve and the parameter range this piece covers, `None` for a degenerate piece.
    fn curve(&self) -> Option<(Curve3, (f64, f64))> {
        match self {
            Self::Line { from, to } => (!near(*from, *to)).then(|| (Curve3::Line { origin: pnt(*from), dir: pnt(*to) - pnt(*from) }, (0.0, 1.0))),
            Self::Arc { center, normal, from, sweep } => {
                let frame = Frame3::from_normal(pnt(*center), vec3(*normal))?;
                let arm = pnt(*from) - pnt(*center);
                let radius = pnt(*from).distance(pnt(*center));
                let start = arm.dot(frame.y).atan2(arm.dot(frame.x));
                (radius > JOINT && *sweep > 0.0).then_some((Curve3::Circle { frame, radius }, (start, start + sweep)))
            }
            Self::Spline { .. } => {
                let curve = self.nurbs()?;
                let domain = curve.knots.domain();
                Some((Curve3::Nurbs { knots: curve.knots, controls: curve.controls, weights: curve.weights }, domain))
            }
        }
    }

    fn at(&self, parameter: f64) -> EVec3 {
        self.curve().map_or([0.0; 3], |(curve, _)| point(curve.eval(parameter)))
    }

    /// 📍️ The point at the fraction `u` of the parameter range.
    pub fn point(&self, u: f64) -> EVec3 {
        self.curve().map_or([0.0; 3], |(curve, (from, to))| point(curve.eval(from + (to - from) * u)))
    }

    pub fn start(&self) -> EVec3 {
        self.point(0.0)
    }

    pub fn end(&self) -> EVec3 {
        self.point(1.0)
    }

    pub fn length(&self) -> f64 {
        self.curve().map_or(0.0, |(curve, (from, to))| arc_length(&curve, from, to, 1e-9))
    }

    /// 🎯️ The point halfway along the length.
    pub fn middle(&self) -> EVec3 {
        self.curve().map_or([0.0; 3], |(curve, (from, to))| point(curve.eval(param_at_length(&curve, from, to, self.length() * 0.5, 1e-9))))
    }

    pub fn center(&self) -> Option<EVec3> {
        match self {
            Self::Arc { center, .. } => Some(*center),
            _ => None,
        }
    }

    pub fn radius(&self) -> Option<f64> {
        match self {
            Self::Arc { center, from, .. } => Some(pnt(*center).distance(pnt(*from))),
            _ => None,
        }
    }

    /// 🖊️ Points along the piece for display and search: a line's ends, an arc per 1/64 turn, a spline per knot span.
    pub fn samples(&self) -> Vec<EVec3> {
        let steps = match self {
            Self::Line { .. } => 1,
            Self::Arc { sweep, .. } => ((sweep / std::f64::consts::TAU) * ARC_SAMPLES_PER_TURN).ceil().max(2.0) as usize,
            Self::Spline { degree, knots, .. } => (knots.len().saturating_sub(2 * degree + 1)).max(1) * SPAN_SAMPLES,
        };
        (0..=steps).map(|step| self.point(step as f64 / steps as f64)).collect()
    }

    /// ✂️ The two exact halves cut at the parameter fraction `u` in `(0, 1)`.
    pub fn split(&self, u: f64) -> (CurvePiece, CurvePiece) {
        let cut = self.point(u);
        match self {
            Self::Line { from, to } => (Self::Line { from: *from, to: cut }, Self::Line { from: cut, to: *to }),
            Self::Arc { center, normal, from, sweep } => (Self::Arc { center: *center, normal: *normal, from: *from, sweep: sweep * u }, Self::Arc { center: *center, normal: *normal, from: cut, sweep: sweep * (1.0 - u) }),
            Self::Spline { .. } => {
                let curve = self.nurbs().expect("a spline piece");
                let (from, to) = curve.knots.domain();
                let (head, tail) = split_nurbs(&curve, from + (to - from) * u);
                (spline(head), spline(tail))
            }
        }
    }

    /// 🎛️ The same curve as one rational B-spline, `None` for a degenerate piece.
    pub fn as_spline(&self) -> Option<CurvePiece> {
        self.curve().map(|(curve, range)| spline(curve.to_nurbs(range)))
    }

    pub fn reversed(&self) -> CurvePiece {
        match self {
            Self::Line { from, to } => Self::Line { from: *to, to: *from },
            Self::Arc { center, normal, sweep, .. } => Self::Arc { center: *center, normal: [-normal[0], -normal[1], -normal[2]], from: self.end(), sweep: *sweep },
            Self::Spline { .. } => spline(reverse_nurbs(&self.nurbs().expect("a spline piece"))),
        }
    }

    fn of(curve: &Curve3, (from, to): (f64, f64)) -> CurvePiece {
        let line = || CurvePiece::Line { from: point(curve.eval(from)), to: point(curve.eval(to)) };
        match curve {
            Curve3::Line { .. } => line(),
            Curve3::Circle { frame, .. } => {
                let normal = frame.x.cross(frame.y);
                CurvePiece::Arc { center: point(frame.origin), normal: [normal.x, normal.y, normal.z], from: point(curve.eval(from)), sweep: to - from }
            }
            Curve3::Ellipse { .. } => spline(curve.to_nurbs((from, to))),
            Curve3::Nurbs { knots, controls, weights } => {
                let whole = NurbsCurve3 { knots: knots.clone(), controls: controls.clone(), weights: weights.clone() };
                let (low, high) = knots.domain();
                let head = if to < high - 1e-12 { split_nurbs(&whole, to).0 } else { whole };
                spline(if from > low + 1e-12 { split_nurbs(&head, from).1 } else { head })
            }
        }
    }
}

/// 🌿️ `∮ (r - origin) × dr` along one piece: closed form for a line and an arc, Gauss quadrature per knot span for a
/// B-spline, which is exact for a polynomial one.
fn swept(piece: &CurvePiece, origin: NativeVec3) -> NativeVec3 {
    let arm = |position: EVec3| vec3(position) - origin;
    match piece {
        CurvePiece::Line { from, to } => arm(*from).cross(pnt(*to) - pnt(*from)),
        CurvePiece::Arc { center, normal, from, sweep } => {
            let radius = pnt(*from).distance(pnt(*center));
            let axis = vec3(*normal).normalized().unwrap_or(NativeVec3::ZERO);
            arm(*center).cross(pnt(piece.end()) - pnt(*from)) + axis * (radius * radius * sweep)
        }
        CurvePiece::Spline { knots, weights, .. } => {
            let Some((curve, (low, high))) = piece.curve() else { return NativeVec3::ZERO };
            let slices = if weights.windows(2).all(|pair| (pair[0] - pair[1]).abs() <= 1e-12) { 1 } else { RATIONAL_SLICES };
            let mut total = NativeVec3::ZERO;
            for span in knots.windows(2) {
                let (from, to) = (span[0].max(low), span[1].min(high));
                if to - from <= 1e-12 {
                    continue;
                }
                let half = (to - from) / (2.0 * slices as f64);
                for slice in 0..slices {
                    let middle = from + half * (2 * slice + 1) as f64;
                    for (node, weight) in GAUSS {
                        for at in [middle - half * node, middle + half * node] {
                            total = total + (curve.eval(at).to_vec() - origin).cross(curve.d1(at)) * (weight * half);
                        }
                    }
                }
            }
            total
        }
    }
}

/// ⭕️ The area a closed planar curve encloses, by Green's theorem over its exact pieces; `None` for a curve that is open,
/// leaves its plane or encloses nothing.
pub fn enclosed_area(pieces: &[CurvePiece]) -> Option<f64> {
    let (first, last) = (pieces.first()?, pieces.last()?);
    if !near(last.end(), first.start()) || pieces.windows(2).any(|pair| !near(pair[0].end(), pair[1].start())) {
        return None;
    }
    let base = first.start();
    let origin = vec3(base);
    let doubled = pieces.iter().fold(NativeVec3::ZERO, |sum, piece| sum + swept(piece, origin));
    let normal = doubled.normalized()?;
    let level = |position: EVec3| (pnt(position) - pnt(base)).dot(normal).abs() <= JOINT;
    let flat = pieces.iter().all(|piece| match piece {
        CurvePiece::Line { from, to } => level(*from) && level(*to),
        CurvePiece::Arc { center, normal: axis, from, .. } => level(*center) && level(*from) && vec3(*axis).normalized().is_some_and(|axis| axis.cross(normal).norm() <= JOINT),
        CurvePiece::Spline { controls, .. } => controls.iter().all(|control| level(*control)),
    });
    let area = doubled.norm() * 0.5;
    (flat && area > JOINT * JOINT).then_some(area)
}

impl BrepSession {
    /// 🎛️ The registered B-spline `curve` as a piece.
    pub fn spline_piece_sync(&self, curve: &GeometryHandle) -> Result<CurvePiece, BrepError> {
        match self.native.curve_ref(curve)? {
            Curve3::Nurbs { knots, controls, weights } => Ok(spline(NurbsCurve3 { knots: knots.clone(), controls: controls.clone(), weights: weights.clone() })),
            _ => Err(BrepError::InvalidInput(format!("{} is not a B-spline", curve.as_str()))),
        }
    }

    /// 🧵️ The wire of one edge per piece, each starting where the one before ends; closed when the last returns to the
    /// first start. A single piece that ends where it starts is one edge on one vertex.
    pub fn curve_wire_sync(&mut self, pieces: &[CurvePiece]) -> Result<GeometryHandle, BrepError> {
        let supports = pieces.iter().map(CurvePiece::curve).collect::<Option<Vec<_>>>().filter(|supports| !supports.is_empty()).ok_or_else(|| BrepError::InvalidInput("a curve needs at least one piece of non-zero length".into()))?;
        if pieces.windows(2).any(|pair| !near(pair[0].end(), pair[1].start())) {
            return Err(BrepError::InvalidInput("every curve piece must start where the one before ends".into()));
        }
        let closed = near(pieces[pieces.len() - 1].end(), pieces[0].start());
        let mut rec = OpRecorder::new();
        let tol = Tol::DEFAULT;
        let mut vertices = vec![make_vertex(&mut self.native.body, pnt(pieces[0].start()), tol, &mut rec)];
        let mut members = Vec::with_capacity(pieces.len());
        for (index, (piece, (curve, range))) in pieces.iter().zip(supports).enumerate() {
            let start = vertices[index];
            let end = if closed && index + 1 == pieces.len() {
                vertices[0]
            } else {
                let end = make_vertex(&mut self.native.body, pnt(piece.end()), tol, &mut rec);
                vertices.push(end);
                end
            };
            let curve = self.native.body.curves3.insert(curve);
            members.push((make_edge(&mut self.native.body, curve, range, start, end, tol, &mut rec), true));
        }
        Ok(self.native.register_wire(Wire { members, vertices, closed }))
    }

    /// 🧵️ The exact pieces of a wire, in walking order.
    pub fn wire_pieces_sync(&self, wire: &GeometryHandle) -> Result<Vec<CurvePiece>, BrepError> {
        let body = &self.native.body;
        self.native
            .wire_ref(wire)?
            .members
            .iter()
            .map(|(id, forward)| {
                let edge = body.edges.get(*id).ok_or_else(|| BrepError::MissingHandle(wire.as_str().to_string()))?;
                let curve = body.curves3.get(edge.curve).ok_or_else(|| BrepError::MissingHandle(wire.as_str().to_string()))?;
                let piece = CurvePiece::of(curve, edge.range);
                Ok(if *forward { piece } else { piece.reversed() })
            })
            .collect()
    }

    /// 🧵️ The exact open shell a wire sweeps along `vector`; a closed wire gives a tube without caps.
    pub fn extrude_wire_sheet_sync(&mut self, wire: &GeometryHandle, vector: EVec3) -> Result<GeometryHandle, BrepError> {
        let wire = self.native.wire_ref(wire)?.clone();
        let shell = semio_framework_3d_brep_sweep::extrude_wire_sheet(&mut self.native.body, &wire, vec3(vector), &mut OpRecorder::new()).map_err(|error| map_err(&error))?;
        Ok(self.native.register_shell(shell))
    }

    /// 🧵️ The edge ids of a wire, for exchange codecs that write wireframes.
    pub fn wire_edge_ids(&self, wire: &GeometryHandle) -> Result<Vec<EdgeId>, BrepError> {
        Ok(self.native.wire_ref(wire)?.members.iter().map(|(id, _)| *id).collect())
    }
}
