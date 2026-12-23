//! 🧭️ Turns a profile whose plane holds the path's start tangent, where sweeping it in place encloses nothing.

use semio_framework_3d_brep_representation::arena::FaceId;
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_representation::topology::{Body, Wire};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_vector::matrix::{Affine3, Frame3};
use semio_framework_3d_brep_vector::Pnt3;

use super::sweep_machinery::frame_to_affine;

/// 🧭️ Samples per boundary edge for the area centroid: exact for lines and for whole circles and ellipses.
const CENTROID_SAMPLES: usize = 64;

/// 🧭️ The area centroid of planar `face` in the plane of `frame`, holes subtracted; `None` without area.
fn area_centroid(body: &Body, face: FaceId, frame: &Frame3) -> Option<Pnt3> {
    let record = body.faces.get(face)?;
    let (mut area, mut moment_x, mut moment_y) = (0.0, 0.0, 0.0);
    for ring in record.outer.into_iter().chain(record.inners.iter().copied()) {
        let first_coedge = body.loops.get(ring)?.first;
        let (mut doubled, mut x, mut y) = (0.0, 0.0, 0.0);
        let mut side = |(ax, ay): (f64, f64), (bx, by): (f64, f64)| {
            let cross = ax * by - bx * ay;
            doubled += cross;
            x += (ax + bx) * cross;
            y += (ay + by) * cross;
        };
        let (mut first, mut previous) = (None, None);
        let mut current = first_coedge;
        for _ in 0..body.coedges.slot_count() {
            let coedge = body.coedges.get(current)?;
            let edge = body.edges.get(coedge.edge)?;
            let curve = body.curves3.get(edge.curve)?;
            let (from, to) = if coedge.forward { edge.range } else { (edge.range.1, edge.range.0) };
            for index in 0..CENTROID_SAMPLES {
                let offset = curve.eval(from + (to - from) * index as f64 / CENTROID_SAMPLES as f64) - frame.origin;
                let point = (offset.dot(frame.x), offset.dot(frame.y));
                match previous.replace(point) {
                    Some(last) => side(last, point),
                    None => first = Some(point),
                }
            }
            current = coedge.next;
            if current == first_coedge {
                break;
            }
        }
        if let Some((last, start)) = previous.zip(first) {
            side(last, start);
        }
        if doubled == 0.0 {
            continue;
        }
        let weight = if record.outer == Some(ring) { doubled.abs() } else { -doubled.abs() };
        area += weight;
        moment_x += weight * x / (3.0 * doubled);
        moment_y += weight * y / (3.0 * doubled);
    }
    (area > 0.0).then(|| frame.origin + frame.x * (moment_x / area) + frame.y * (moment_y / area))
}

/// 🧭️ The rigid motion that stands `profile` perpendicular on `path` if the path starts inside the profile plane,
/// otherwise `None` (also for input the sweep itself refuses).
pub fn turn_to_path(body: &Body, profile: FaceId, path: &Wire) -> Result<Option<Affine3>, KernelError> {
    let Some(&(edge, forward)) = path.members.first() else { return Ok(None) };
    let edge = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity("path edge".into()))?;
    let curve = body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity("path curve".into()))?;
    let parameter = if forward { edge.range.0 } else { edge.range.1 };
    let Some(tangent) = curve.d1(parameter).normalized() else { return Ok(None) };
    let tangent = if forward { tangent } else { -tangent };
    let Some(Surface::Plane { frame }) = body.faces.get(profile).and_then(|face| body.surfaces.get(face.surface)) else { return Ok(None) };
    let Some(normal) = frame.z.normalized() else { return Ok(None) };
    if tangent.dot(normal).abs() > 1e-9 {
        return Ok(None);
    }
    let Some(centroid) = area_centroid(body, profile, frame) else { return Ok(None) };
    let start = curve.eval(parameter);
    let x = tangent.any_orthogonal();
    let target = Frame3 { origin: centroid - tangent * (centroid - start).dot(tangent), x, y: tangent.cross(x), z: tangent };
    let source = Frame3 { origin: centroid, ..*frame };
    let inverse = frame_to_affine(&source).inverse().ok_or_else(|| KernelError::Operation("sweep: singular profile placement".into()))?;
    Ok(Some(frame_to_affine(&target).compose(&inverse)))
}
