//! 🧊️ Reads the parameters of a primitive back from its mesh: a mesh is an editable primitive exactly while it is the surface
//! some parameters build, so nothing is remembered beside the document and a mesh edit is never discarded by a rebuild.

use semio_framework_3d::mesh::operations::{self, PrimitiveKind, PrimitiveParams};
use semio_framework_3d::mesh::{FaceId, HalfedgeMesh, VertexId};
use std::f32::consts::TAU;

/// 📏️ Largest mesh compared with a primitive.
pub const RECOGNISED_FACES: usize = 16_384;

/// 🧭️ The surface of a mesh independent of its element numbering: every face as its corner loop, started at its least corner.
fn surface(mesh: &HalfedgeMesh) -> Option<Vec<Vec<[i64; 3]>>> {
    let mut faces = Vec::with_capacity(mesh.face_count());
    for face in 0..mesh.face_count() as u32 {
        let corners = mesh.face_vertex_ids(FaceId(face)).ok()?;
        let mut points = corners.into_iter().map(|vertex: VertexId| mesh.vertex_position(vertex).ok().map(|position| position.0.map(|value| (f64::from(value) * 10_000.0).round() as i64))).collect::<Option<Vec<_>>>()?;
        let least = points.iter().enumerate().min_by_key(|(_, point)| **point).map_or(0, |(index, _)| index);
        points.rotate_left(least);
        faces.push(points);
    }
    faces.sort_unstable();
    Some(faces)
}

fn root(value: usize) -> usize {
    (value as f64).sqrt().round() as usize
}

fn tidy(value: f32) -> f32 {
    ((f64::from(value) * 1e6).round() / 1e6) as f32
}

/// 🔢️ Segments and rings a kind needs for this many vertices and faces; `around` is the number of vertices on the +X half plane.
fn resolution(kind: PrimitiveKind, vertices: usize, faces: usize, around: usize) -> Option<(usize, usize)> {
    let (segments, rings, expected) = match kind {
        PrimitiveKind::Box => {
            let segments = root(faces / 6);
            (segments, 1, (6 * segments * segments + 2, 6 * segments * segments))
        }
        PrimitiveKind::Plane => {
            let segments = root(faces);
            (segments, 1, ((segments + 1) * (segments + 1), segments * segments))
        }
        PrimitiveKind::Cylinder => (vertices / 2, 1, (2 * (vertices / 2), vertices / 2 + 2)),
        PrimitiveKind::Cone | PrimitiveKind::Pyramid => {
            let segments = vertices.checked_sub(1)?;
            ((kind == PrimitiveKind::Pyramid) == (segments == 4)).then_some(())?;
            (segments, 1, (segments + 1, segments + 1))
        }
        PrimitiveKind::Sphere => {
            let segments = (faces + 2).checked_sub(vertices).filter(|&segments| segments > 0)?;
            let rings = faces / segments;
            (segments, rings, (segments * rings.checked_sub(1)? + 2, segments * rings))
        }
        PrimitiveKind::IcoSphere => {
            let level = (0..=5).find(|level| 20 << (2 * level) == faces)?;
            (level, 1, ((10 << (2 * level)) + 2, faces))
        }
        PrimitiveKind::Torus => {
            let segments = faces.checked_div(around)?;
            (segments, around, (segments * around, segments * around))
        }
        PrimitiveKind::Tube => (faces / 4, 1, (4 * (faces / 4), 4 * (faces / 4))),
        PrimitiveKind::Wedge => (12, 1, (6, 5)),
        PrimitiveKind::Stairs => {
            let segments = faces.checked_sub(4)? / 2;
            (segments, 1, (4 * segments + 4, 2 * segments + 4))
        }
    };
    (expected == (vertices, faces)).then_some((segments, rings))
}

/// 🎚️ The parameters whose primitive is exactly the surface of `mesh`.
pub fn recognised(mesh: &HalfedgeMesh) -> Option<PrimitiveParams> {
    let (vertices, faces) = (mesh.vertex_count(), mesh.face_count());
    if vertices == 0 || faces > RECOGNISED_FACES {
        return None;
    }
    let points = (0..vertices as u32).map(|vertex| mesh.vertex_position(VertexId(vertex)).ok().map(|position| position.0)).collect::<Option<Vec<[f32; 3]>>>()?;
    let extreme = |axis: usize, pick: fn(f32, f32) -> f32| points.iter().map(|point| point[axis]).reduce(pick).unwrap_or_default();
    let size: [f32; 3] = std::array::from_fn(|axis| extreme(axis, f32::max) - extreme(axis, f32::min));
    let reach = extreme(0, f32::max);
    let half_plane = || points.iter().filter(move |point| point[0] > 0.0 && point[2].abs() <= reach * 1e-6);
    let around = half_plane().count();
    let mut held = None;
    PrimitiveKind::ALL.into_iter().find_map(|kind| {
        let (segments, rings) = resolution(kind, vertices, faces, around)?;
        let mut params = PrimitiveParams { segments: u32::try_from(segments).ok()?, rings: u32::try_from(rings).ok()?, ..PrimitiveParams::of(kind) };
        match kind {
            PrimitiveKind::Box | PrimitiveKind::Wedge | PrimitiveKind::Stairs => [params.width, params.height, params.depth] = size,
            PrimitiveKind::Plane => [params.width, params.depth] = [size[0], size[2]],
            PrimitiveKind::Cylinder | PrimitiveKind::Cone | PrimitiveKind::Pyramid => [params.radius, params.height] = [reach, size[1]],
            PrimitiveKind::Tube => [params.radius, params.inner_radius, params.height] = [reach, half_plane().map(|point| point[0]).reduce(f32::min)?, size[1]],
            PrimitiveKind::Sphere => params.radius = extreme(1, f32::max),
            PrimitiveKind::IcoSphere => params.radius = tidy(points[0].iter().map(|value| value * value).sum::<f32>().sqrt()),
            PrimitiveKind::Torus => {
                let steepest = (0..rings).map(|ring| (TAU * ring as f32 / rings as f32).sin()).reduce(f32::max).filter(|&steepest| steepest > 0.0)?;
                params.inner_radius = tidy(extreme(1, f32::max) / steepest);
                params.radius = tidy(reach - params.inner_radius);
            }
        }
        let built = surface(&operations::primitive(&params).ok()?)?;
        if held.is_none() {
            held = Some(surface(mesh)?);
        }
        (held.as_ref() == Some(&built)).then_some(params)
    })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
