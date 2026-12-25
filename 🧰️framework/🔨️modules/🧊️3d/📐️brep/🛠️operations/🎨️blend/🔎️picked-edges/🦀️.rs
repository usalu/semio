//! 🔎️ Edges picked on a drawn solid: which exact edge a drawn line stands for, which edges border a drawn face, and what a
//! blend of picked edges allows, named by their place in the request. See [`super::analyse_blend`].

use super::*;
use semio_framework_3d_brep_curve::curve_ops::closest_parameter;

/// 📏️ The farthest a drawn point may lie from the exact edge it was drawn from, metres.
const DRAWN: f64 = 1e-3;

/// 📏️ [`DRAWN`] for the drawn points `points`: a thousandth of their size, at most `DRAWN`, never below what the single
/// precision of a drawn mesh resolves that far from the origin.
fn drawn_reach(points: &[Pnt3]) -> f64 {
    let size = points.iter().map(|point| point.distance(points[0])).fold(0.0, f64::max);
    let far = points.iter().flat_map(|point| point.to_array()).fold(0.0_f64, |far, side| far.max(side.abs()));
    (size * 1e-3).min(DRAWN).max(far * 2.5e-7).max(1e-7)
}

/// 🧭️ One point of a blend, at `at + rate · size`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeBlendPoint {
    pub at: [f64; 3],
    pub rate: [f64; 3],
}

impl From<BlendPoint> for EdgeBlendPoint {
    fn from(point: BlendPoint) -> Self {
        Self { at: point.at.to_array(), rate: point.rate.to_array() }
    }
}

/// 🧭️ What a set of edges allows: the largest size, their total length, how many turn outward, for every requested edge, in
/// the order of the request, the middle of its two new borders, and the new edges of the result as lines of points that move with the size.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeBlendAnalysis {
    pub largest: f64,
    pub length: f64,
    pub outward: usize,
    pub grips: Vec<[EdgeBlendPoint; 2]>,
    pub lines: Vec<Vec<EdgeBlendPoint>>,
}

/// 🚫️ Why a set of edges cannot be blended; `edge` is the position of the edge to blame in the request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeBlendRefusal {
    pub reason: BlendReason,
    pub edge: Option<usize>,
}

/// 📏️ How far `edge` is from the drawn polyline `line`: its ends and its middle lie on the edge, and the edge ends where the
/// line does. None beyond the drawing precision.
pub fn drawn_distance(body: &Body, edge: EdgeId, line: &[Pnt3]) -> Option<f64> {
    let (first, middle, last) = (*line.first()?, *line.get(line.len() / 2)?, *line.last()?);
    let edge = body.edges.get(edge)?;
    let curve = body.curves3.get(edge.curve)?;
    let range = (edge.range.0.min(edge.range.1), edge.range.0.max(edge.range.1));
    let ends = [curve.eval(edge.range.0), curve.eval(edge.range.1)];
    let along = (first.distance(ends[0]) + last.distance(ends[1])).min(first.distance(ends[1]) + last.distance(ends[0]));
    let apart = along + if line.len() > 2 { closest_parameter(curve, range, middle, 1e-9).distance } else { 0.0 };
    (apart <= drawn_reach(line)).then_some(apart)
}

/// 🔲️ Whether `edge` borders the flat face drawn with the closed outline `corners`, which lie on the exact edges: a straight
/// edge ends on the outline, a curved one runs through three of its corners or more.
pub fn borders_outline(body: &Body, edge: EdgeId, corners: &[Pnt3]) -> bool {
    let Some(edge) = body.edges.get(edge) else { return false };
    let Some(curve) = body.curves3.get(edge.curve) else { return false };
    let range = (edge.range.0.min(edge.range.1), edge.range.0.max(edge.range.1));
    if corners.is_empty() {
        return false;
    }
    let reach = drawn_reach(corners);
    let on_outline = |point: Pnt3| {
        corners.iter().zip(corners.iter().cycle().skip(1)).any(|(from, to)| {
            let span = *to - *from;
            let share = if span.norm_sq() > 0.0 { ((point - *from).dot(span) / span.norm_sq()).clamp(0.0, 1.0) } else { 0.0 };
            (*from + span * share).distance(point) <= reach
        })
    };
    match curve {
        Curve3::Line { .. } => on_outline(curve.eval(range.0)) && on_outline(curve.eval(range.1)),
        _ => corners.iter().filter(|corner| closest_parameter(curve, range, **corner, 1e-9).distance <= reach).count() >= 3,
    }
}

/// 🧭️ What a blend of `edges` of `solid` allows, or why they cannot be blended. Nothing is built.
pub fn blend_allowance(body: &Body, solid: SolidId, edges: &[EdgeId], shape: BlendShape) -> Result<EdgeBlendAnalysis, EdgeBlendRefusal> {
    let analysis = analyse_blend(body, solid, edges, shape).map_err(|block| EdgeBlendRefusal { reason: block.reason, edge: block.edge.and_then(|edge| edges.iter().position(|held| *held == edge)) })?;
    Ok(EdgeBlendAnalysis {
        largest: analysis.largest,
        length: analysis.edges.iter().map(|edge| edge.length).sum(),
        outward: analysis.edges.iter().filter(|edge| edge.convex).count(),
        grips: edges.iter().filter_map(|id| analysis.edges.iter().find(|edge| edge.edge == *id)).map(|edge| edge.grips.map(EdgeBlendPoint::from)).collect(),
        lines: analysis.lines.into_iter().map(|line| line.into_iter().map(EdgeBlendPoint::from).collect()).collect(),
    })
}
