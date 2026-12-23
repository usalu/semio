//! 🔺️ Exact triangulation of one planar 3D face with holes. The rings are projected along the dominant axis of the outer normal, so
//! coordinates are only dropped or swapped, never rounded, and the geometry triangulator splits the result; a face it cannot cover
//! exactly is refused with a [`TriangulationRefusal`].

use semio_framework_geometry_solids::triangulation::{ring_defect, triangulate};
use semio_framework_geometry_solids::Point;

pub use semio_framework_geometry_solids::triangulation::TriangulationRefusal;

const COLLINEAR_TOLERANCE: f64 = 1e-6;

fn difference(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn length(a: [f64; 3]) -> f64 {
    a[0].hypot(a[1]).hypot(a[2])
}

/// 📏️ `true` when every point lies on one line (or one point), within a millionth of the ring's size: such a face has no area.
pub fn face_is_collinear(points: &[[f64; 3]]) -> bool {
    let Some(&origin) = points.first() else {
        return true;
    };
    let far = points.iter().fold(origin, |far, &p| if length(difference(p, origin)) > length(difference(far, origin)) { p } else { far });
    let axis = difference(far, origin);
    let size = length(axis);
    size == 0.0 || points.iter().all(|&p| length(cross(axis, difference(p, origin))) <= COLLINEAR_TOLERANCE * size * size)
}

fn projected(outer: &[[f64; 3]], holes: &[Vec<[f64; 3]>]) -> Result<(Vec<Point>, Vec<Vec<Point>>), TriangulationRefusal> {
    if outer.len() < 3 || face_is_collinear(outer) {
        return Err(TriangulationRefusal::Degenerate);
    }
    let origin = outer[0];
    let normal = (1..outer.len() - 1).fold([0.0; 3], |sum, i| {
        let next = cross(difference(outer[i], origin), difference(outer[i + 1], origin));
        [sum[0] + next[0], sum[1] + next[1], sum[2] + next[2]]
    });
    let axis = (0..3).fold(0, |axis, i| if normal[i].abs() > normal[axis].abs() { i } else { axis });
    if normal[axis] == 0.0 {
        return Err(TriangulationRefusal::SelfIntersecting);
    }
    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
    let (u, v) = if normal[axis] > 0.0 { (u, v) } else { (v, u) };
    let flat = |ring: &[[f64; 3]]| ring.iter().map(|p| Point::new(p[u], p[v])).collect::<Vec<_>>();
    Ok((flat(outer), holes.iter().map(|hole| flat(hole)).collect()))
}

/// 🔎️ The defect that keeps the face from being triangulated exactly, `None` for a simple face.
pub fn face_defect(outer: &[[f64; 3]], holes: &[Vec<[f64; 3]>]) -> Option<TriangulationRefusal> {
    match projected(outer, holes) {
        Ok((outer, holes)) => ring_defect(&outer, &holes),
        Err(refusal) => Some(refusal),
    }
}

/// 🗺️ [`face_defect`] of one outline already given in plane coordinates.
pub fn outline_defect(points: &[(f64, f64)]) -> Option<TriangulationRefusal> {
    ring_defect(&points.iter().map(|&(x, y)| Point::new(x, y)).collect::<Vec<_>>(), &[])
}

/// 🔻️ Triangles over the outer ring followed by every hole, in input order, wound like the outer ring; a strictly convex face without
/// holes is fanned from its first corner.
pub fn triangulate_face(outer: &[[f64; 3]], holes: &[Vec<[f64; 3]>]) -> Result<Vec<[u32; 3]>, TriangulationRefusal> {
    let (flat, flat_holes) = projected(outer, holes)?;
    let triangulation = triangulate(&flat, &flat_holes);
    if let Some(refusal) = triangulation.refusal {
        return Err(refusal);
    }
    let n = flat.len();
    let turns_left = |i: usize| {
        let (a, b, c) = (flat[i], flat[(i + 1) % n], flat[(i + 2) % n]);
        (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x) > 0.0
    };
    if holes.is_empty() && (0..n).all(turns_left) {
        return Ok((1..n as u32 - 1).map(|i| [0, i, i + 1]).collect());
    }
    Ok(triangulation.triangles)
}
