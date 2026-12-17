//! 🪚️ Timber bandsaw contour and the two exact retained profiles beside its kerf.

use semio_s_artifact_process_process3d_records::document_records::Pose;
use std::f64::consts::{FRAC_PI_2, TAU};

/// ⚙️ Installed band dimensions and frame capacity in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BandSawSettings {
    pub kerf: f64,
    pub blade_width: f64,
    pub minimum_radius: f64,
    pub throat_depth: f64,
    pub max_cut_height: f64,
}

/// 🧭️ A directed circular centreline traced by the blade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BandSawArc {
    pub center: [f64; 2],
    pub radius: f64,
    pub start_angle: f64,
    pub sweep_angle: f64,
}

/// 🪵️ A counterclockwise retained piece with one exact circular edge.
#[derive(Clone, Debug, PartialEq)]
pub struct BandSawProfile {
    pub outline: Vec<[f64; 2]>,
    pub arc_index: usize,
    pub radius: f64,
    pub sweep_angle: f64,
}

/// 📐️ A full-depth curved cut with distinct inner and outer kerf walls.
#[derive(Clone, Debug, PartialEq)]
pub struct BandSawPlan {
    pub arc: BandSawArc,
    pub pieces: [BandSawProfile; 2],
    pub levels: [f64; 2],
    pub blade_width: f64,
    pub kerf: f64,
}

/// 🧲️ Converts a viewport hit near one top edge to an exact authored stock edge.
pub fn snap_band_saw_edge(position: [f64; 3], stock: [[f64; 3]; 2]) -> Option<[f64; 3]> {
    let [min, max] = stock;
    let width = max[0] - min[0];
    let depth = max[1] - min[1];
    let snap = (width.min(depth) * 0.03).min(0.008);
    if !position.iter().chain(&min).chain(&max).all(|value| value.is_finite())
        || width <= 0.0 || depth <= 0.0 || max[2] <= min[2] || (position[2] - max[2]).abs() > snap
        || !(0..2).all(|axis| position[axis] >= min[axis] - snap && position[axis] <= max[axis] + snap) {
        return None;
    }
    let mut edges = (0..2).flat_map(|axis| [(axis, min[axis]), (axis, max[axis])])
        .filter(|&(axis, boundary)| (position[axis] - boundary).abs() <= snap);
    let (axis, boundary) = edges.next()?;
    let mut result = position;
    result[axis] = boundary;
    result[2] = max[2];
    edges.next().is_none().then_some(result)
}

/// ⭕️ Fits a directed short arc through the three picks in local plan coordinates.
pub fn band_saw_arc(path: &[[f64; 2]; 3], pose: &Pose) -> Option<BandSawArc> {
    let [[ox, oy], [ax, ay], [bx, by]] = *path;
    if [ox, oy] != [0.0; 2] || pose.angle != 0.0 || !pose.position.iter().chain(&pose.axis).all(|value| value.is_finite())
        || !path.iter().flatten().all(|value| value.is_finite()) {
        return None;
    }
    let scale = ax.abs().max(ay.abs()).max(bx.abs()).max(by.abs());
    if scale == 0.0 { return None; }
    let [ax, ay, bx, by] = [ax / scale, ay / scale, bx / scale, by / scale];
    let divisor = 2.0 * (ax * by - ay * bx);
    if divisor.abs() <= 64.0 * f64::EPSILON { return None; }
    let aa = ax * ax + ay * ay;
    let bb = bx * bx + by * by;
    let cx = (aa * by - bb * ay) / divisor;
    let cy = (bb * ax - aa * bx) / divisor;
    let start_angle = (-cy).atan2(-cx);
    let mid_angle = (ay - cy).atan2(ax - cx);
    let end_angle = (by - cy).atan2(bx - cx);
    let ccw = (end_angle - start_angle).rem_euclid(TAU);
    let sweep_angle = if (mid_angle - start_angle).rem_euclid(TAU) < ccw { ccw } else { ccw - TAU };
    let radius = cx.hypot(cy) * scale;
    let center = [pose.position[0] + cx * scale, pose.position[1] + cy * scale];
    (sweep_angle != 0.0 && sweep_angle.abs() < FRAC_PI_2 && radius.is_finite() && center.iter().all(|value| value.is_finite()))
        .then_some(BandSawArc { center, radius, start_angle, sweep_angle })
}

/// 🧱️ Proves edge access, blade clearance, stock capacity, and two closed retained profiles.
pub fn resolve_band_saw(settings: BandSawSettings, path: &[[f64; 2]; 3], pose: &Pose, stock: [[f64; 3]; 2], timber: bool) -> Option<BandSawPlan> {
    let BandSawSettings { kerf, blade_width, minimum_radius, throat_depth, max_cut_height } = settings;
    let [min, max] = stock;
    let extent: [f64; 3] = std::array::from_fn(|axis| max[axis] - min[axis]);
    if !timber || ![kerf, blade_width, minimum_radius, throat_depth, max_cut_height].into_iter().chain(extent)
        .all(|dimension| dimension.is_finite() && dimension > 0.0)
        || blade_width <= kerf || extent[0].hypot(extent[1]) > throat_depth || extent[2] > max_cut_height {
        return None;
    }
    let arc = band_saw_arc(path, pose)?;
    if arc.radius < minimum_radius || arc.radius <= kerf * 0.5 { return None; }
    let tolerance: [f64; 3] = std::array::from_fn(|axis| {
        32.0 * f64::EPSILON * min[axis].abs().max(max[axis].abs()).max(extent[axis])
    });
    if (pose.position[2] - max[2]).abs() > tolerance[2] { return None; }
    let points = path.map(|[x, y]| [pose.position[0] + x, pose.position[1] + y]);
    let edge = |point: [f64; 2]| -> Option<(usize, f64)> {
        if !(0..2).all(|axis| point[axis] >= min[axis] - tolerance[axis] && point[axis] <= max[axis] + tolerance[axis]) {
            return None;
        }
        let mut matches = (0..2).flat_map(|axis| [(axis, -1.0, min[axis]), (axis, 1.0, max[axis])])
            .filter(|&(axis, _, boundary)| (point[axis] - boundary).abs() <= tolerance[axis]);
        let (axis, sign, _) = matches.next()?;
        matches.next().is_none().then_some((axis, sign))
    };
    let (entry_axis, entry_sign) = edge(points[0])?;
    let (exit_axis, exit_sign) = edge(points[2])?;
    if entry_axis == exit_axis || !(0..2).all(|axis| min[axis] < points[1][axis] && points[1][axis] < max[axis]) {
        return None;
    }
    let mut signs = [1.0; 2];
    signs[entry_axis] = entry_sign;
    signs[exit_axis] = exit_sign;
    let transform = |point: [f64; 2]| [point[0] * signs[0], point[1] * signs[1]];
    let low: [f64; 2] = std::array::from_fn(|axis| (min[axis] * signs[axis]).min(max[axis] * signs[axis]));
    let high: [f64; 2] = std::array::from_fn(|axis| (min[axis] * signs[axis]).max(max[axis] * signs[axis]));
    let center = transform(arc.center);
    if !points.into_iter().map(transform).all(|point| point[0] > center[0] && point[1] > center[1]) {
        return None;
    }
    let [dx, dy] = [high[0] - center[0], high[1] - center[1]];
    let profile = |offset: f64| -> Option<BandSawProfile> {
        let radius = arc.radius + offset;
        let y = center[1] + ((radius - dx) * (radius + dx)).sqrt();
        let x = center[0] + ((radius - dy) * (radius + dy)).sqrt();
        if !(low[0] < x && x < high[0] && low[1] < y && y < high[1]) { return None; }
        let sweep = dy.atan2(x - center[0]) - (y - center[1]).atan2(dx);
        if !(sweep > 0.0 && sweep < FRAC_PI_2) { return None; }
        let right = [high[0], y];
        let top = [x, high[1]];
        let (outline, sweep_angle) = if offset < 0.0 {
            (vec![low, [high[0], low[1]], right, top, [low[0], high[1]]], sweep)
        } else {
            (vec![right, high, top], -sweep)
        };
        let mut outline: Vec<_> = outline.into_iter().map(transform).collect();
        let mut arc_index = 2;
        if signs[0] != signs[1] {
            let count = outline.len();
            arc_index = count - 1 - ((arc_index + 1) % count);
            outline.reverse();
        }
        Some(BandSawProfile { outline, arc_index, radius, sweep_angle })
    };
    Some(BandSawPlan {
        arc, pieces: [profile(-kerf * 0.5)?, profile(kerf * 0.5)?],
        levels: [min[2], max[2]], blade_width, kerf,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile_area(profile: &BandSawProfile) -> f64 {
        let [ox, oy] = profile.outline[0];
        let polygon: f64 = profile.outline.iter().zip(profile.outline.iter().cycle().skip(1))
            .map(|(&[ax, ay], &[bx, by])| (ax - ox) * (by - oy) - (ay - oy) * (bx - ox)).sum();
        let sweep = profile.sweep_angle;
        0.5 * (polygon + profile.radius.powi(2) * (sweep - sweep.sin()))
    }

    /// 📍️ Snaps nearby pointer hits while rejecting corners and points far from the top edges.
    #[test]
    fn band_saw_pointer_snaps_to_only_one_top_edge() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️cases/band-saw-curve.json")).unwrap();
        let bounds = [
            serde_json::from_value(fixture["stock"]["min"].clone()).unwrap(),
            serde_json::from_value(fixture["stock"]["max"].clone()).unwrap(),
        ];
        for case in fixture["pickCases"].as_array().unwrap() {
            let position = serde_json::from_value(case["position"].clone()).unwrap();
            let expected: Option<[f64; 3]> = serde_json::from_value(case["snapped"].clone()).unwrap();
            assert_eq!(snap_band_saw_edge(position, bounds), expected, "{}", case["id"]);
        }
    }

    /// 🧪️ Matches the neutral kerf-volume fixture across direction, reflection, fit and capacity.
    #[test]
    fn bandsaw_contour_matches_the_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️cases/band-saw-curve.json")).unwrap();
        let blade = &fixture["blade"];
        for case in fixture["cases"].as_array().unwrap() {
            let id = case["id"].as_str().unwrap();
            let number = |name| case[name].as_f64().unwrap_or_else(|| blade[name].as_f64().unwrap());
            let settings = BandSawSettings { kerf: number("kerf"), blade_width: number("width"), minimum_radius: number("minimumRadius"),
                throat_depth: number("throat"), max_cut_height: number("maxHeight") };
            let mut min: [f64; 3] = serde_json::from_value(fixture["stock"]["min"].clone()).unwrap();
            let mut max: [f64; 3] = serde_json::from_value(fixture["stock"]["max"].clone()).unwrap();
            let mut points: [[f64; 2]; 3] = serde_json::from_value(if case["points"].is_null() { fixture["points"].clone() } else { case["points"].clone() }).unwrap();
            let mut expected_direction = 1.0;
            for (axis, key) in ["reflectX", "reflectY"].into_iter().enumerate() {
                if case[key].as_bool().unwrap_or(false) {
                    (min[axis], max[axis]) = (-max[axis], -min[axis]);
                    points.iter_mut().for_each(|point| point[axis] = -point[axis]);
                    expected_direction *= -1.0;
                }
            }
            if case["reverse"].as_bool().unwrap_or(false) {
                points.reverse();
                expected_direction *= -1.0;
            }
            let [x, y] = points[0];
            let pose = Pose { position: [x, y, case["entryZ"].as_f64().unwrap_or(max[2])], ..Pose::default() };
            let path = points.map(|[px, py]| [px - x, py - y]);
            let plan = resolve_band_saw(settings, &path, &pose, [min, max], case["materialIsTimber"].as_bool().unwrap_or(true));
            assert_eq!(plan.is_some(), case["valid"].as_bool().unwrap(), "{id}");
            if let Some(plan) = plan {
                let area = plan.pieces.iter().map(profile_area).sum::<f64>();
                let volume = area * (plan.levels[1] - plan.levels[0]);
                let expected = fixture["expected"]["remainingVolume"].as_f64().unwrap();
                assert!((volume - expected).abs() < 1e-14, "{id}: {volume} != {expected}");
                assert_eq!(plan.arc.sweep_angle.signum(), expected_direction, "{id}");
                assert!((plan.arc.radius - fixture["circle"]["radius"].as_f64().unwrap()).abs() < 1e-14, "{id}");
            }
        }
    }
}
