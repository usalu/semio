//! 📐️ Surface geometry: area, orientation, zone volume, and coordinate transforms.

extern crate semio_s_plugin_energy_engine_units as units;

use crate::units::rad_to_deg;
use geometry::Vec3;

// #region 🔖️Types
/// 📐️ Surface tilt [° from horizontal] and azimuth [° clockwise from north].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TiltAzimuth {
    pub tilt_deg: f64,
    pub azimuth_deg: f64,
}

/// ✅️ Planarity validation outcome.
#[derive(Clone, Debug, PartialEq)]
pub enum PlanarValidation {
    Ok,
    TooFewVertices,
    DegenerateArea,
    NonPlanar { max_deviation_m: f64 },
}
// #endregion 🔖️Types

// #region 🔖️VecHelpers
fn to_vec3(v: [f64; 3]) -> Vec3 {
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

fn from_vec3(v: Vec3) -> [f64; 3] {
    [v.x as f64, v.y as f64, v.z as f64]
}

fn normalize(v: [f64; 3]) -> [f64; 3] {
    if !v.iter().all(|coordinate| coordinate.is_finite()) {
        return [f64::NAN; 3];
    }
    let largest = v[0].abs().max(v[1].abs()).max(v[2].abs());
    if largest == 0.0 {
        return [0.0; 3];
    }
    let scaled = v.map(|coordinate| coordinate / largest);
    let length = scaled[0].hypot(scaled[1]).hypot(scaled[2]);
    if largest < f64::from(1e-8_f32) / length {
        return [0.0; 3];
    }
    scaled.map(|coordinate| coordinate / length)
}
// #endregion 🔖️VecHelpers

// #region 🔖️AreaNormal
/// 📏️ Sum of unsigned triangle-fan areas [m²], evaluated in f64 after translating to the first vertex.
/// For concave or nonplanar rings this can differ from the magnitude of the polygon's cross-sum.
pub fn surface_area_m2(vertices_m: &[[f64; 3]]) -> f64 {
    if vertices_m.len() < 3 {
        return 0.0;
    }
    let origin = vertices_m[0];
    let mut area = 0.0_f64;
    for i in 1..vertices_m.len() - 1 {
        let a = [vertices_m[i][0] - origin[0], vertices_m[i][1] - origin[1], vertices_m[i][2] - origin[2]];
        let b = [vertices_m[i + 1][0] - origin[0], vertices_m[i + 1][1] - origin[1], vertices_m[i + 1][2] - origin[2]];
        let cross = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        area += cross[0].hypot(cross[1]).hypot(cross[2]) * 0.5;
    }
    area
}

/// 🧭️ Outward unit normal from polygon winding (Newell's method).
pub fn polygon_normal(vertices_m: &[[f64; 3]]) -> [f64; 3] {
    if vertices_m.len() < 3 {
        return [0.0, 0.0, 1.0];
    }
    let mut n = [0.0_f64; 3];
    let len = vertices_m.len();
    for i in 0..len {
        accumulate_polygon_normal(&mut n,vertices_m[i],vertices_m[(i + 1) % len]);
    }
    normalize_polygon_normal(n)
}
/// 📐️ One original polygon edge contributes the defining Newell normal sum.
pub fn accumulate_polygon_normal(n:&mut[f64;3],a:[f64;3],b:[f64;3]){n[0]+=(a[1]-b[1])*(a[2]+b[2]);n[1]+=(a[2]-b[2])*(a[0]+b[0]);n[2]+=(a[0]-b[0])*(a[1]+b[1]);}
/// 📐️ A completed Newell sum is normalized in f64.
pub fn normalize_polygon_normal(n:[f64;3])->[f64;3]{normalize(n)}
// #endregion 🔖️AreaNormal

// #region 🔖️Orientation
/// 🧭️ Tilt from horizontal and azimuth clockwise from north (+Y) with optional north-axis offset.
pub fn surface_tilt_azimuth(normal: [f64; 3], north_axis_deg: f64) -> TiltAzimuth {
    let n = normalize(normal);
    let tilt_deg = rad_to_deg(n[2].clamp(-1.0, 1.0).acos());
    let mut azimuth_deg = rad_to_deg(n[0].atan2(n[1]));
    if azimuth_deg < 0.0 {
        azimuth_deg += 360.0;
    }
    azimuth_deg = (azimuth_deg + north_axis_deg).rem_euclid(360.0);
    TiltAzimuth { tilt_deg, azimuth_deg }
}
// #endregion 🔖️Orientation

// #region 🔖️Volume
/// 📦️ Zone volume [m³] from closed watertight surface set (pyramid sum to interior reference point).
pub fn zone_volume_from_surfaces(surfaces: &[&[[f64; 3]]]) -> f64 {
    let mut ref_pt = [0.0_f64; 3];
    let mut count = 0usize;
    for vertices in surfaces {
        for v in *vertices {
            ref_pt[0] += v[0];
            ref_pt[1] += v[1];
            ref_pt[2] += v[2];
            count += 1;
        }
    }
    if count == 0 {
        return 0.0;
    }
    ref_pt[0] /= count as f64;
    ref_pt[1] /= count as f64;
    ref_pt[2] /= count as f64;
    surfaces.iter().map(|face| face_pyramid_volume_m3(face, ref_pt)).sum::<f64>().abs()
}

fn face_pyramid_volume_m3(vertices: &[[f64; 3]], ref_pt: [f64; 3]) -> f64 {
    if vertices.len() < 3 {
        return 0.0;
    }
    let mut ax = 0.0_f64;
    let mut ay = 0.0_f64;
    let mut az = 0.0_f64;
    let len = vertices.len();
    for i in 0..len {
        let v0 = vertices[i];
        let v1 = vertices[(i + 1) % len];
        ax += (v0[1] - v1[1]) * (v0[2] + v1[2]);
        ay += (v0[2] - v1[2]) * (v0[0] + v1[0]);
        az += (v0[0] - v1[0]) * (v0[1] + v1[1]);
    }
    let inv = 1.0 / len as f64;
    let cx = vertices.iter().map(|v| v[0]).sum::<f64>() * inv;
    let cy = vertices.iter().map(|v| v[1]).sum::<f64>() * inv;
    let cz = vertices.iter().map(|v| v[2]).sum::<f64>() * inv;
    let dx = cx - ref_pt[0];
    let dy = cy - ref_pt[1];
    let dz = cz - ref_pt[2];
    (ax * dx + ay * dy + az * dz) / 6.0
}
// #endregion 🔖️Volume

// #region 🔖️Validation
/// ✅️ Check polygon planarity within tolerance [m].
pub fn validate_polygon_planar(vertices_m: &[[f64; 3]], tolerance_m: f64) -> PlanarValidation {
    if vertices_m.len() < 3 {
        return PlanarValidation::TooFewVertices;
    }
    if surface_area_m2(vertices_m) < 1e-9 {
        return PlanarValidation::DegenerateArea;
    }
    let n = polygon_normal(vertices_m);
    let anchor = vertices_m[0];
    let mut max_dev = 0.0_f64;
    for v in &vertices_m[1..] {
        let d = (v[0] - anchor[0]) * n[0] + (v[1] - anchor[1]) * n[1] + (v[2] - anchor[2]) * n[2];
        max_dev = max_dev.max(d.abs());
    }
    if max_dev > tolerance_m {
        PlanarValidation::NonPlanar { max_deviation_m: max_dev }
    } else {
        PlanarValidation::Ok
    }
}

/// ✅️ Check every vertex of `polygon_m` sits within `tolerance_m` of the plane `host_m` spans —
/// the test a fenestration's own polygon owes its host surface. A host with fewer than three
/// vertices spans no plane, so nothing can be off it and the answer is `true`.
pub fn polygon_lies_on_plane(polygon_m: &[[f64; 3]], host_m: &[[f64; 3]], tolerance_m: f64) -> bool {
    if host_m.len() < 3 {
        return true;
    }
    let n = polygon_normal(host_m);
    if n[0].abs() + n[1].abs() + n[2].abs() < 1e-12 {
        return true;
    }
    let anchor = host_m[0];
    polygon_m.iter().all(|v| ((v[0] - anchor[0]) * n[0] + (v[1] - anchor[1]) * n[1] + (v[2] - anchor[2]) * n[2]).abs() <= tolerance_m)
}
// #endregion 🔖️Validation

// #region 🔖️Transform
/// 🔄️ Apply 4×4 transform to polygon vertices (building ↔ world).
pub fn transform_vertices(vertices_m: &[[f64; 3]], transform: geometry::Mat4) -> Vec<[f64; 3]> {
    vertices_m.iter().map(|v| from_vec3(transform.transform_point(to_vec3(*v)))).collect()
}

/// 🔄️ Rotate direction vector (no translation).
pub fn transform_direction(direction: [f64; 3], transform: geometry::Mat4) -> [f64; 3] {
    from_vec3(transform.transform_direction(to_vec3(direction)))
}
// #endregion 🔖️Transform

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
