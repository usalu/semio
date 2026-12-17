//! 🛷️ Axis-aligned motion of a bounded assembly member through the occupied scene.

use p3d_slot_boundaries::kernel_shapes::annular_drill_tolerance;
use semio_framework_3d_brep_engine::Brep;

/// 📦️ Resolves the final bounds and rejects intersections at every point of the straight move.
pub fn translated_member_bounds(
    source: [[f64; 3]; 2],
    offset: [f64; 3],
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Option<[[f64; 3]; 2]> {
    let tolerance = annular_drill_tolerance();
    let destination = source.map(|point| std::array::from_fn(|axis| point[axis] + offset[axis]));
    if !valid_bounds(source, tolerance) || !valid_bounds(destination, tolerance)
        || offset.iter().any(|distance| !distance.is_finite())
        || offset.iter().all(|distance| distance.abs() <= tolerance)
        || source == destination {
        return None;
    }
    for obstacle in occupied {
        if !valid_bounds(obstacle, tolerance) || intersects_during_move(source, offset, obstacle, tolerance)? {
            return None;
        }
    }
    Some(destination)
}

fn valid_bounds([min, max]: [[f64; 3]; 2], tolerance: f64) -> bool {
    min.into_iter().chain(max).all(f64::is_finite)
        && min.into_iter().zip(max).all(|(min, max)| (max - min).is_finite() && max - min > tolerance)
}

fn intersects_during_move(
    [min, max]: [[f64; 3]; 2],
    offset: [f64; 3],
    [obstacle_min, obstacle_max]: [[f64; 3]; 2],
    tolerance: f64,
) -> Option<bool> {
    let (mut enter, mut exit) = (0.0_f64, 1.0_f64);
    for axis in 0..3 {
        let start = obstacle_min[axis] - max[axis] + tolerance;
        let end = obstacle_max[axis] - min[axis] - tolerance;
        let speed = offset[axis];
        if !start.is_finite() || !end.is_finite() { return None; }
        if speed == 0.0 {
            if start >= 0.0 || end <= 0.0 { return Some(false); }
        } else {
            let a = start / speed;
            let b = end / speed;
            enter = enter.max(a.min(b));
            exit = exit.min(a.max(b));
            if enter >= exit { return Some(false); }
        }
    }
    Some(enter < exit)
}
