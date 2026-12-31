//! 🧭️ The document edits of aligning a reconstruction and limiting it: placements and regions computed from picked points,
//! the clouds or typed numbers. Points are reconstruction coordinates, typed numbers are world metres and degrees.

use super::alignment::{self, add, compose, cross, dot, rotate, scaled, sub, unit, Similarity, Vec3};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MeshSource;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{Placement, RegionBox, RemodelingSnapshot};

/// 📏️ The distance units a typed length may use, with their size in metres.
pub const ALIGN_UNITS: [(&str, f64); 3] = [("m", 1.0), ("cm", 0.01), ("mm", 0.001)];

/// 👆️ The tools that pick points on the mesh, with the number of points each waits for.
pub const ALIGN_PICK_TOOLS: &[(&str, usize)] = &[("scale", 2), ("ground", 3), ("origin", 1)];

/// 📐️ Least sine of the angle at the first ground point; flatter picks do not fix a plane.
const GROUND_MINIMUM_SINE: f64 = 1e-3;

/// 🌐️ The placement as a similarity transform with an `xyzw` quaternion.
pub fn similarity(placement: &Placement) -> Similarity {
    let [w, x, y, z] = placement.rotation_wxyz;
    Similarity { scale: placement.scale, rotation: [x, y, z, w], translation: placement.translation }
}

/// 📍️ The similarity transform as a placement with a unit `wxyz` quaternion.
pub fn placement(frame: &Similarity) -> Placement {
    let [x, y, z, w] = frame.rotation;
    let length = (w * w + x * x + y * y + z * z).sqrt();
    Placement { scale: frame.scale, rotation_wxyz: [w / length, x / length, y / length, z / length], translation: frame.translation }
}

/// 🔃️ The opposite rotation.
fn conjugate([x, y, z, w]: [f64; 4]) -> [f64; 4] {
    [-x, -y, -z, w]
}

/// 📐️ The `xyzw` quaternion of intrinsic XYZ Euler angles in degrees.
pub fn euler_quaternion(degrees: Vec3) -> [f64; 4] {
    let [(s1, c1), (s2, c2), (s3, c3)] = degrees.map(|angle| (angle.to_radians() / 2.0).sin_cos());
    [s1 * c2 * c3 + c1 * s2 * s3, c1 * s2 * c3 - s1 * c2 * s3, c1 * c2 * s3 + s1 * s2 * c3, c1 * c2 * c3 - s1 * s2 * s3]
}

/// 📐️ The intrinsic XYZ Euler angles in degrees of an `xyzw` quaternion.
pub fn quaternion_euler([x, y, z, w]: [f64; 4]) -> Vec3 {
    let m13 = (2.0 * (x * z + w * y)).clamp(-1.0, 1.0);
    let (first, third) = if m13.abs() < 0.999_999_9 {
        ((-2.0 * (y * z - w * x)).atan2(1.0 - 2.0 * (x * x + y * y)), (-2.0 * (x * y - w * z)).atan2(1.0 - 2.0 * (y * y + z * z)))
    } else {
        ((2.0 * (y * z + w * x)).atan2(1.0 - 2.0 * (x * x + z * z)), 0.0)
    };
    [first.to_degrees(), m13.asin().to_degrees(), third.to_degrees()]
}

/// ⌨️ The placement with one typed value changed: `scale`, the translation `x`, `y`, `z` in metres or the rotation
/// `rx`, `ry`, `rz` in degrees.
pub fn typed_placement(current: &Placement, field: &str, value: f64) -> Option<Placement> {
    if !value.is_finite() {
        return None;
    }
    let mut frame = similarity(current);
    let axis = |name: &str, prefix: &str| name.strip_prefix(prefix).and_then(|rest| ["x", "y", "z"].iter().position(|axis| *axis == rest));
    if field == "scale" {
        frame.scale = (value > 0.0).then_some(value)?;
    } else if let Some(at) = axis(field, "r") {
        let mut angles = quaternion_euler(frame.rotation);
        angles[at] = value;
        frame.rotation = euler_quaternion(angles);
    } else {
        frame.translation[axis(field, "")?] = value;
    }
    Some(placement(&frame))
}

/// 🛰️ One instance drawn at a reconstruction pose (`xyzw`), where `placement` puts it.
pub fn placed_instance(current: &Placement, position: [f32; 3], rotation: [f32; 4], scale: f32) -> ([f32; 3], [f32; 4], f32) {
    let frame = similarity(current);
    (frame.apply(position.map(f64::from)).map(|value| value as f32), compose(frame.rotation, rotation.map(f64::from)).map(|value| value as f32), (f64::from(scale) * frame.scale) as f32)
}

/// 📏️ The placement in which two picked points are `distance` metres apart; the first one keeps its place.
pub fn scaled_placement(current: &Placement, a: Vec3, b: Vec3, distance: f64) -> Option<Placement> {
    similarity(current).with_distance(a, b, distance).map(|frame| placement(&frame))
}

/// 📍️ The placement whose origin is the picked point.
pub fn origin_placement(current: &Placement, point: Vec3) -> Placement {
    placement(&similarity(current).with_origin(point))
}

/// 🟫️ The placement whose ground is the plane through three picked points; up points towards the cameras, without cameras
/// towards the current up.
pub fn ground_placement(current: &Placement, points: [Vec3; 3], cameras: &[Vec3]) -> Option<Placement> {
    let [a, b, c] = points;
    let (along, aside) = (sub(b, a), sub(c, a));
    let normal = cross(along, aside);
    if dot(normal, normal) <= GROUND_MINIMUM_SINE * GROUND_MINIMUM_SINE * dot(along, along) * dot(aside, aside) {
        return None;
    }
    let mut up = unit(normal)?;
    let centre = scaled(add(add(a, b), c), 1.0 / 3.0);
    let frame = similarity(current);
    let side = match cameras.len() {
        0 => rotate(frame.rotation, up)[2],
        count => dot(sub(scaled(cameras.iter().fold([0.0; 3], |sum, camera| add(sum, *camera)), 1.0 / count as f64), centre), up),
    };
    if side < 0.0 {
        up = scaled(up, -1.0);
    }
    frame.with_ground(centre, up).map(|frame| placement(&frame))
}

/// 🪄️ The placement whose ground is the dominant plane of the cloud below the cameras.
pub fn automatic_ground_placement(current: &Placement, cloud: &[Vec3], cameras: &[Vec3]) -> Option<Placement> {
    let (point, up) = alignment::ground_of(cloud, cameras)?;
    similarity(current).with_ground(point, up).map(|frame| placement(&frame))
}

/// 🌍️ Centre, `xyzw` rotation and full edge lengths of a region in the world.
pub fn region_world(current: &Placement, region: &RegionBox) -> (Vec3, [f64; 4], Vec3) {
    let frame = similarity(current);
    let [w, x, y, z] = region.rotation_wxyz;
    (frame.apply(region.center), compose(frame.rotation, [x, y, z, w]), region.half_extents.map(|half| 2.0 * half * frame.scale))
}

/// ⬅️ The region of a box given in the world; `None` for a box without volume.
pub fn region_from_world(current: &Placement, center: Vec3, rotation: [f64; 4], size: Vec3) -> Option<RegionBox> {
    let frame = similarity(current);
    let length = rotation.iter().map(|part| part * part).sum::<f64>().sqrt();
    let finite = center.iter().chain(&size).all(|value| value.is_finite()) && length.is_finite() && length > 1e-9;
    if !finite || size.iter().any(|edge| edge.abs() <= 1e-9) {
        return None;
    }
    let [x, y, z, w] = compose(conjugate(frame.rotation), rotation.map(|part| part / length));
    Some(RegionBox { center: frame.invert(center), rotation_wxyz: [w, x, y, z], half_extents: size.map(|edge| edge.abs() / 2.0 / frame.scale) })
}

/// ✨️ The region proposed from the sparse cloud, upright in the world.
pub fn proposed_region_box(current: &Placement, cloud: &[Vec3]) -> Option<RegionBox> {
    let frame = similarity(current);
    let world: Vec<Vec3> = cloud.iter().map(|point| frame.apply(*point)).collect();
    let (low, high) = alignment::proposed_region(&world)?;
    region_from_world(current, scaled(add(low, high), 0.5), [0.0, 0.0, 0.0, 1.0], sub(high, low))
}

/// ⌨️ The region with one typed world value changed: centre `cx`, `cy`, `cz`, edge length `wx`, `wy`, `wz` or rotation
/// `rx`, `ry`, `rz` in degrees.
pub fn typed_region(current: &Placement, region: &RegionBox, field: &str, value: f64) -> Option<RegionBox> {
    let (mut center, rotation, mut size) = region_world(current, region);
    let mut angles = quaternion_euler(rotation);
    let mut letters = field.chars();
    let (group, axis) = (letters.next()?, letters.next()?);
    let at = ['x', 'y', 'z'].iter().position(|name| *name == axis).filter(|_| letters.next().is_none())?;
    match group {
        'c' => center[at] = value,
        'w' if value > 0.0 => size[at] = value,
        'r' => angles[at] = value,
        _ => return None,
    }
    value.is_finite().then(|| region_from_world(current, center, euler_quaternion(angles), size)).flatten()
}

/// ✂️ Whether a reconstruction point lies inside the region.
pub fn inside_region(region: &RegionBox, point: Vec3) -> bool {
    let [w, x, y, z] = region.rotation_wxyz;
    alignment::inside_box(region.center, [x, y, z, w], region.half_extents, point)
}

/// 🔢️ Packed `x, y, z` floats as points.
fn points_of(values: &[f32]) -> Vec<Vec3> {
    values.as_chunks::<3>().0.iter().map(|point| point.map(f64::from)).collect()
}

/// ☁️ The sparse cloud.
pub fn sparse_points(scene: &RemodelingSnapshot) -> Vec<Vec3> {
    scene.results.sparse.as_ref().map_or_else(Vec::new, |cloud| points_of(&cloud.points.to_f32_vec_from(&scene.durable_artifacts)))
}

/// 📦️ What a proposed region surrounds: the sparse cloud, else the corners of the mesh, so that an imported model can be
/// cropped too.
pub fn region_points(scene: &RemodelingSnapshot) -> Vec<Vec3> {
    let sparse = sparse_points(scene);
    if !sparse.is_empty() {
        return sparse;
    }
    semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_remodeling_result_mesh(scene).filter(|_| scene.results.mesh.source != MeshSource::Placeholder).map_or_else(Vec::new, |mesh| points_of(&mesh.positions))
}

/// ☁️ The dense cloud, else the sparse one.
pub fn ground_points(scene: &RemodelingSnapshot) -> Vec<Vec3> {
    let dense = scene.results.dense.as_ref().map_or_else(Vec::new, |cloud| points_of(&cloud.positions.to_f32_vec_from(&scene.durable_artifacts)));
    if dense.is_empty() { sparse_points(scene) } else { dense }
}

/// 📷️ Where the recovered cameras stood.
pub fn camera_centres(scene: &RemodelingSnapshot) -> Vec<Vec3> {
    scene.results.trajectory.iter().flat_map(|trajectory| &trajectory.poses).map(|pose| pose.translation.map(f64::from)).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
