//! 🔥 A bounded straight through-profile pass across certified aligned plate.

use semio_s_artifact_process_process3d_records::document_records::Pose;

pub use semio_s_artifact_process_process3d_records::document_records::ProfileProcess;

/// ⚙️ Installed cutting parameters and certified process limits, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProfileSettings {
    pub process: ProfileProcess,
    pub edge_start: bool,
    pub kerf: f64,
    pub nozzle_diameter: f64,
    pub standoff: f64,
    pub max_standoff: f64,
    pub max_thickness: f64,
    pub max_length: f64,
}

/// 📐 Two counterclockwise retained profiles extruded between the stock levels.
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileLinePlan {
    pub process: ProfileProcess,
    pub pieces: [Vec<[f64; 2]>; 2],
    pub levels: [f64; 2],
    pub line: [[f64; 3]; 2],
    pub kerf: f64,
    pub nozzle_diameter: f64,
}

/// ✂️ Admits a straight edge-to-edge through pass over certified aligned stock and supported material.
pub fn resolve_profile_line(settings: ProfileSettings, pose: &Pose, end: [f64; 3], stock: [[f64; 3]; 2], certified_stock: bool, supported_material: bool) -> Option<ProfileLinePlan> {
    let ProfileSettings { process, edge_start, kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length } = settings;
    let [min, max] = stock;
    let extent: [f64; 3] = std::array::from_fn(|axis| max[axis] - min[axis]);
    if !certified_stock || !supported_material || !edge_start || pose.angle != 0.0
        || !pose.position.iter().chain(&pose.axis).chain(&end).chain(&min).chain(&max).all(|value| value.is_finite())
        || ![kerf, nozzle_diameter, max_standoff, max_thickness, max_length].into_iter().chain(extent).all(|value| value.is_finite() && value > 0.0)
        || !standoff.is_finite() || standoff < 0.0 || standoff > max_standoff || extent[2] > max_thickness {
        return None;
    }
    let start = pose.position;
    let height = max[2] + standoff;
    let tolerance: [f64; 3] = std::array::from_fn(|axis| 32.0 * f64::EPSILON * min[axis].abs().max(max[axis].abs()).max(extent[axis]));
    let edge = |p: [f64; 3]| (0..2).all(|i| p[i] >= min[i] - tolerance[i] && p[i] <= max[i] + tolerance[i])
        && (0..2).any(|i| (p[i] - min[i]).abs() <= tolerance[i] || (p[i] - max[i]).abs() <= tolerance[i]);
    let [dx, dy] = [end[0] - start[0], end[1] - start[1]];
    let length = dx.hypot(dy);
    let middle = [(start[0] + end[0]) * 0.5, (start[1] + end[1]) * 0.5];
    if !height.is_finite() || (start[2] - height).abs() > tolerance[2] || (end[2] - height).abs() > tolerance[2]
        || !edge(start) || !edge(end) || !length.is_finite() || length <= 0.0
        || !(0..2).all(|i| middle[i] > min[i] && middle[i] < max[i]) { return None; }
    let [ux, uy] = [dx / length, dy / length];
    let offset = |[x, y]: [f64; 2]| -(x - start[0]) * uy + (y - start[1]) * ux;
    let corners = [[min[0], min[1]], [max[0], min[1]], [max[0], max[1]], [min[0], max[1]]];
    let clip = |sign: f64| -> Option<Vec<[f64; 2]>> {
        let distance = |p: [f64; 2]| sign * offset(p) - kerf / 2.0;
        let mut result = Vec::new();
        for (a, b) in corners.into_iter().zip(corners.into_iter().cycle().skip(1)) {
            let (da, db) = (distance(a), distance(b));
            if da >= 0.0 { result.push(a); }
            if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
                let t = da / (da - db);
                result.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
            }
        }
        let area: f64 = result.iter().zip(result.iter().cycle().skip(1)).map(|(a,b)| (a[0]-min[0])*(b[1]-min[1])-(a[1]-min[1])*(b[0]-min[0])).sum();
        (result.len() >= 3 && area.is_finite() && area > 0.0 && result.iter().flatten().all(|v| v.is_finite())).then_some(result)
    };
    let pieces = [clip(-1.0)?, clip(1.0)?];
    let boundary_tolerance = tolerance[0].max(tolerance[1]);
    let mut travel = [0.0, length];
    for (profile, sign) in pieces.iter().zip([-1.0, 1.0]) {
        for &point in profile {
            if (sign * offset(point) - kerf * 0.5).abs() <= boundary_tolerance {
                let along = (point[0] - start[0]) * ux + (point[1] - start[1]) * uy;
                travel = [travel[0].min(along), travel[1].max(along)];
            }
        }
    }
    if travel[1] - travel[0] > max_length { return None; }
    let line = travel.map(|along| [start[0] + ux * along, start[1] + uy * along, height]);
    Some(ProfileLinePlan { process, pieces, levels: [min[2], max[2]], line, kerf, nozzle_diameter })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 🧪️ Tests the process limits and exact retained volumes against the neutral cases.
    #[test]
    fn through_profile_line_matches_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️cases/through-profile-line.json")).unwrap();
        let op = &fixture["operation"];

        for case in fixture["cases"].as_array().unwrap() {
            let bounds = if case["stock"].is_null() { &fixture["stock"] } else { &case["stock"] };
            let stock = [serde_json::from_value(bounds["min"].clone()).unwrap(), serde_json::from_value(bounds["max"].clone()).unwrap()];
            let number = |name| case[name].as_f64().unwrap_or_else(|| op[name].as_f64().unwrap());
            let process = match case["family"].as_str().unwrap_or("plasma") {
                "plasma" => ProfileProcess::Plasma, "fiberLaser" => ProfileProcess::FiberLaser,
                "oxyFuel" => ProfileProcess::OxyFuel, "abrasiveWaterjet" => ProfileProcess::AbrasiveWaterjet, _ => panic!("unknown process"),
            };
            let settings = ProfileSettings { process, edge_start: case["edgeStart"].as_bool().unwrap_or(true), kerf: number("kerf"), nozzle_diameter: number("nozzleDiameter"), standoff: number("standoff"), max_standoff: number("maxStandoff"), max_thickness: number("maxThickness"), max_length: number("maxLength") };
            let value = |name| if case[name].is_null() { op[name].clone() } else { case[name].clone() };
            let pose = Pose { position: serde_json::from_value(value("start")).unwrap(), angle: case["angle"].as_f64().unwrap_or(0.0), ..Pose::default() };
            let result = resolve_profile_line(settings, &pose, serde_json::from_value(value("end")).unwrap(), stock,
                case["certified"].as_bool().unwrap_or(true), case["materialSupported"].as_bool().unwrap_or(true));
            assert_eq!(result.is_some(), case["valid"].as_bool().unwrap(), "{}", case["id"]);
            if let Some(plan) = result {
                assert_eq!(plan.process, process);
                if let Some(expected) = case["travelLength"].as_f64() {
                    let [start, end] = plan.line;
                    assert!(((end[0] - start[0]).hypot(end[1] - start[1]) - expected).abs() < 1e-12);
                }
                let volumes: Vec<f64> = plan.pieces.iter().map(|piece| {
                    let area: f64 = piece.iter().zip(piece.iter().cycle().skip(1)).map(|(a,b)| a[0]*b[1]-a[1]*b[0]).sum();
                    area * (plan.levels[1] - plan.levels[0]) * 0.5
                }).collect();
                let expected = case.get("volumes").unwrap_or(&fixture["expected"]["volumes"]);
                for (actual, expected) in volumes.iter().zip(expected.as_array().unwrap()) {
                    assert!((actual - expected.as_f64().unwrap()).abs() < 1e-12, "{}", case["id"]);
                }
            }
        }
    }
}
