//! 📈️ Bounded neighboring segments of a guarded contour draft.

use semio_s_artifact_nest_2d_diff::diff::{contour_anchor::ContourAnchorProjection, ContourAnchorEdit};
use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::{Nest2dContour, Nest2dSegment};
use semio_s_plugin_nest_engine::planar::{self, Contour, Edge};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Neighbor { Segment(usize), ClosingLine }

fn edge(segment: &Nest2dSegment) -> Edge {
    match segment {
        Nest2dSegment::Line(line) => Edge::Line { to: line.to },
        Nest2dSegment::Arc(arc) => Edge::Arc { to: arc.to, bulge: arc.bulge },
        Nest2dSegment::Cubic(cubic) => Edge::Cubic { first: cubic.control1, second: cubic.control2, to: cubic.to },
    }
}

fn path(contour: &Nest2dContour, projected: &ContourAnchorProjection, neighbor: Neighbor, offset: [f64; 2]) -> Option<Vec<[f64; 2]>> {
    let (from, edge) = match neighbor {
        Neighbor::Segment(index) => {
            let from = if index == 0 { projected.start(contour) } else { projected.segment(contour, index - 1)?.to() };
            (from, edge(&projected.segment(contour, index)?))
        }
        Neighbor::ClosingLine => {
            let from = projected.segment(contour, contour.segments.len().checked_sub(1)?)?.to();
            (from, Edge::Line { to: projected.start(contour) })
        }
    };
    let end = edge.to();
    let mut points = planar::shape::flatten(&Contour { start: from, edges: vec![edge] }, super::super::DISPLAY_TOLERANCE).0;
    if points.last().copied() != Some(end) { points.push(end); }
    for point in &mut points {
        point[0] += offset[0]; point[1] += offset[1];
        if !point.into_iter().all(|coordinate| coordinate.is_finite()) { return None; }
    }
    Some(points)
}

/// 🪡️ Samples at most two changed neighboring edges in layout coordinates.
pub fn draft_neighbors(contour: &Nest2dContour, edit: &ContourAnchorEdit, offset: [f64; 2]) -> Option<Vec<Vec<[f64; 2]>>> {
    if !offset.into_iter().all(f64::is_finite) { return None; }
    let projected = edit.projection(contour)?;
    let count = contour.segments.len();
    let anchor = usize::try_from(edit.anchor).ok()?;
    let explicit = contour.segments.last()?.to() == contour.start;
    let incoming = if anchor == 0 { if explicit { Neighbor::Segment(count - 1) } else { Neighbor::ClosingLine } } else { Neighbor::Segment(anchor - 1) };
    let outgoing = if anchor < count { Neighbor::Segment(anchor) } else { Neighbor::ClosingLine };
    let mut paths = Vec::with_capacity(2);
    paths.push(path(contour, &projected, incoming, offset)?);
    if outgoing != incoming { paths.push(path(contour, &projected, outgoing, offset)?); }
    Some(paths)
}
