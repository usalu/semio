//! 🧵️ Curve objects: one object per curve, whose owned topology is the exact wire of its lines, arcs and B-splines.
//! A run is such a curve's pieces in walking order, in world space.
//! @see [`super::commit_session`]

use super::results::{topology_of, CreatedObject};
use super::scene::{add, distance_between, operand_kind, sub, CommitScene, OperandKind, Point, Wire};
use super::{target_id, CommitRefusal, RefusalReason};
use semio_framework_3d_brep_engine::{Brep, CurvePiece};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::{CadObject, CadObjectName};

pub const LINE_TYPOLOGY: &str = "spatial.shape.curve.line";
pub const POLYLINE_TYPOLOGY: &str = "spatial.shape.curve.polyline";
pub const ARC_TYPOLOGY: &str = "spatial.shape.curve.arc";
pub const CIRCLE_TYPOLOGY: &str = "spatial.shape.curve.circle";
pub const CONTROL_TYPOLOGY: &str = "spatial.shape.curve.control-point-curve";
pub const INTERPOLATE_TYPOLOGY: &str = "spatial.shape.curve.interpolate-curve";
pub const JOINT: f64 = 1e-6;

pub type Run = Vec<CurvePiece>;

/// 📐️ One exact edge of a curve object in world space, `samples` following it for display and picking.
#[derive(Clone, Debug, PartialEq)]
pub struct ExactEdge {
    pub start: Point,
    pub end: Point,
    pub mid: Point,
    pub center: Option<Point>,
    pub radius: Option<f64>,
    /// 🧭️ The normal and the sweep of an arc, counterclockwise from its start.
    pub turn: Option<(Point, f64)>,
    pub length: f64,
    pub samples: Vec<Point>,
}

/// 🖊️ The points along a run, joints once; a line or polyline yields exactly its vertices.
pub fn sampled(run: &[CurvePiece]) -> Vec<Point> {
    run.iter().enumerate().flat_map(|(index, piece)| piece.samples().into_iter().skip(usize::from(index > 0))).collect()
}

pub fn run_length(run: &[CurvePiece]) -> f64 {
    run.iter().map(CurvePiece::length).sum()
}

pub fn run_closed(run: &[CurvePiece]) -> bool {
    run.first().zip(run.last()).is_some_and(|(first, last)| distance_between(first.start(), last.end()) <= JOINT)
}

pub fn run_reversed(run: &[CurvePiece]) -> Run {
    run.iter().rev().map(CurvePiece::reversed).collect()
}

/// 〰️ The straight pieces through `points`, `closed` back to the first; coinciding neighbours make no piece.
pub fn line_run(points: &[Point], closed: bool) -> Run {
    let closing = (closed && points.len() > 2).then(|| (points[points.len() - 1], points[0]));
    points.windows(2).map(|pair| (pair[0], pair[1])).chain(closing).filter(|(from, to)| distance_between(*from, *to) > JOINT).map(|(from, to)| CurvePiece::Line { from, to }).collect()
}

/// 🏷️ What the geometry of a run is.
pub fn typology_of_run(run: &[CurvePiece]) -> &'static str {
    match run {
        [CurvePiece::Line { .. }] => LINE_TYPOLOGY,
        [CurvePiece::Arc { sweep, .. }] if (sweep - std::f64::consts::TAU).abs() <= JOINT => CIRCLE_TYPOLOGY,
        [CurvePiece::Arc { .. }] => ARC_TYPOLOGY,
        [CurvePiece::Spline { .. }] => CONTROL_TYPOLOGY,
        _ => POLYLINE_TYPOLOGY,
    }
}

fn translated(piece: &CurvePiece, by: Point) -> CurvePiece {
    let moved = |point: &Point| add(*point, by);
    match piece {
        CurvePiece::Line { from, to } => CurvePiece::Line { from: moved(from), to: moved(to) },
        CurvePiece::Arc { center, normal, from, sweep } => CurvePiece::Arc { center: moved(center), normal: *normal, from: moved(from), sweep: *sweep },
        CurvePiece::Spline { degree, knots, controls, weights } => CurvePiece::Spline { degree: *degree, knots: knots.clone(), controls: controls.iter().map(moved).collect(), weights: weights.clone() },
    }
}

/// 🆕️ The object of one curve given in the world: it stands at the low corner of the curve's box, its topology about that
/// corner, its extent the box.
pub fn curve_object(typology: &str, label: CadObjectName, run: &[CurvePiece], next_id: &impl Fn(&str) -> String) -> Result<CreatedObject, CommitRefusal> {
    let points = sampled(run);
    let first = *points.first().ok_or(RefusalReason::NoCurveLeft)?;
    let (low, high) = points.iter().fold((first, first), |(low, high), point| (std::array::from_fn(|axis| f64::min(low[axis], point[axis])), std::array::from_fn(|axis| f64::max(high[axis], point[axis]))));
    let local: Run = run.iter().map(|piece| translated(piece, low.map(|side| -side))).collect();
    let mut kernel = Brep::new();
    let wire = kernel.curve_wire_sync(&local)?;
    let geometry = topology_of(&mut kernel, &[wire]);
    let object = CadObject { id: next_id("object"), label, typology: typology.into(), visible: true, locked: false, origin: low, orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None, mesh_url: None, extent: Some(sub(high, low)), solid_handle: None, primitives: Vec::new(), styling: Default::default() };
    Ok(CreatedObject { object, geometry: Some(geometry), attributes: Vec::new() })
}

fn linked(a: &[CurvePiece], b: &[CurvePiece]) -> Option<Run> {
    let near = |p: Point, q: Point| distance_between(p, q) <= JOINT;
    let ((a_first, a_last), (b_first, b_last)) = ((a.first()?.start(), a.last()?.end()), (b.first()?.start(), b.last()?.end()));
    let (head, tail) = if near(a_last, b_first) {
        (a.to_vec(), b.to_vec())
    } else if near(a_last, b_last) {
        (a.to_vec(), run_reversed(b))
    } else if near(a_first, b_last) {
        (b.to_vec(), a.to_vec())
    } else if near(a_first, b_first) {
        (run_reversed(b), a.to_vec())
    } else {
        return None;
    };
    Some(head.into_iter().chain(tail).collect())
}

/// 🔗️ The open runs joined end to end into as few as their ends allow; a closed run stays as it is.
pub fn chain(mut runs: Vec<Run>) -> Vec<Run> {
    loop {
        let joint = (0..runs.len()).flat_map(|i| (i + 1..runs.len()).map(move |j| (i, j))).find_map(|(i, j)| (!run_closed(&runs[i]) && !run_closed(&runs[j])).then(|| linked(&runs[i], &runs[j])).flatten().map(|run| (i, j, run)));
        let Some((i, j, run)) = joint else { return runs };
        runs[i] = run;
        runs.remove(j);
    }
}

/// 🧵️ The snapping and selection view of a curve object's run.
pub fn wire_from(id: &str, run: &[CurvePiece]) -> Option<Wire> {
    (!run.is_empty()).then(|| Wire { ids: vec![id.to_string()], points: sampled(run), length: run_length(run) })
}

pub fn exact_edge(piece: &CurvePiece) -> ExactEdge {
    ExactEdge { start: piece.start(), end: piece.end(), mid: piece.middle(), center: piece.center(), radius: piece.radius(), turn: match piece { CurvePiece::Arc { normal, sweep, .. } => Some((*normal, *sweep)), _ => None }, length: piece.length(), samples: piece.samples() }
}

impl CommitScene {
    /// 🧵️ The exact world-space pieces of a curve object; empty for every other object.
    pub fn curve_pieces(&self, object: &CadObject) -> Run {
        if operand_kind(object) != OperandKind::Curve {
            return Vec::new();
        }
        let mut kernel = Brep::new();
        let placed = CadObject { visible: true, ..object.clone() };
        let shapes = semio_s_artifact_cad_cad_inferences::pane_world_solids(&mut kernel, std::slice::from_ref(&placed), self.geometry.as_ref());
        shapes.iter().filter_map(|shape| kernel.wire_pieces_sync(shape).ok()).flatten().collect()
    }

    pub fn curve_edges(&self, object: &CadObject) -> Vec<ExactEdge> {
        self.curve_pieces(object).iter().map(exact_edge).collect()
    }

    pub fn curve_run(&self, id: &str) -> Option<Run> {
        self.object(id).map(|object| self.curve_pieces(object)).or_else(|| self.picked_edge_run(id)).filter(|run| !run.is_empty())
    }

    /// 🧵️ The distinct curve objects among `ids` with their runs, in selection order.
    pub fn runs(&self, ids: &[String]) -> Vec<(String, Run)> {
        let mut runs: Vec<(String, Run)> = Vec::new();
        for id in ids {
            let id = self.component(id).filter(|component| operand_kind(component.object) == OperandKind::Curve).map_or_else(|| id.clone(), |component| component.object.id.clone());
            if !runs.iter().any(|(known, _)| *known == id) {
                runs.extend(self.curve_run(&id).map(|run| (id.clone(), run)));
            }
        }
        runs
    }

    /// 🧾️ The one connected curve a wire record names by its `edges`.
    pub fn record_run(&self, record: &DslValue) -> Result<Run, CommitRefusal> {
        let mut ids: Vec<String> = Vec::new();
        for id in record_edges(record)? {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        let distinct = ids.iter().map(|id| self.curve_run(id).ok_or_else(|| RefusalReason::NotInDocument.of(id))).collect::<Result<Vec<_>, _>>()?;
        let mut chains = chain(distinct);
        if chains.len() != 1 {
            return Err(RefusalReason::BrokenCurve.into());
        }
        Ok(chains.remove(0))
    }
}

/// 🧾️ The curve ids of a wire record `{ id, edges, … }`; anything else is refused.
pub fn record_edges(record: &DslValue) -> Result<Vec<String>, CommitRefusal> {
    let ids: Vec<String> = record.get("edges").and_then(DslValue::as_array).map(|edges| edges.iter().filter_map(target_id).collect()).unwrap_or_default();
    if ids.is_empty() {
        return Err(RefusalReason::NotAWireRecord.into());
    }
    Ok(ids)
}
