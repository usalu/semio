//! ✂️ Straight opposed-blade stroke through a certified aligned metal sheet.

use semio_s_artifact_process_process3d_records::document_records::Pose;

/// 🗜️ Blade settings that govern the sheet and the stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShearSettings {
    pub gap: f64,
    pub length: f64,
    pub max_thickness: f64,
    pub rake: f64,
}

/// 📐️ Start positions of both blade edges and the two pieces after the moving blade completes its stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShearPlan {
    pub pieces: [[[f64; 3]; 2]; 2],
    pub fixed_edge: [[f64; 3]; 2],
    pub moving_edge: [[f64; 3]; 2],
    pub stroke: f64,
}

/// 🔪️ Resolves a full-width straight stroke and partitions the occupied sheet without a removal allowance.
pub fn resolve_shear(settings: ShearSettings, pose: &Pose, stock: [[f64; 3]; 2], mild_steel: bool) -> Option<ShearPlan> {
    let ShearSettings { gap, length, max_thickness, rake } = settings;
    if !mild_steel || pose.angle != 0.0 || !pose.position.iter().chain(&pose.axis).all(|value| value.is_finite())
        || ![gap, length, max_thickness].into_iter().all(|value| value.is_finite() && value > 0.0)
        || !(0.0..std::f64::consts::FRAC_PI_2).contains(&rake) {
        return None;
    }

    let [min, max] = stock;
    let extent: [f64; 3] = std::array::from_fn(|axis| max[axis] - min[axis]);
    if !extent.into_iter().all(|value| value.is_finite() && value > 0.0) || extent[2] > max_thickness || gap >= extent[2] {
        return None;
    }

    let [x, y, z] = pose.position;
    let x0 = x - length / 2.0;
    let x1 = x + length / 2.0;
    let fixed_y = y - gap / 2.0;
    let moving_y = y + gap / 2.0;
    let level_tolerance = 16.0 * f64::EPSILON * max[2].abs().max(extent[2]);
    let rise = length * rake.tan();
    let stroke = rise + extent[2];
    if ![x0, x1, fixed_y, moving_y, max[2] + rise, stroke].into_iter().all(f64::is_finite)
        || x0 > min[0] || x1 < max[0] || fixed_y <= min[1] || moving_y >= max[1]
        || (z - max[2]).abs() > level_tolerance {
        return None;
    }

    Some(ShearPlan {
        pieces: [[min, [max[0], y, max[2]]], [[min[0], y, min[2]], max]],
        fixed_edge: [[x0, fixed_y, min[2]], [x1, fixed_y, min[2]]],
        moving_edge: [[x0, moving_y, max[2]], [x1, moving_y, max[2] + rise]],
        stroke,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 🧪️ Matches the independent sheet partition, front clearance, and moving blade stroke.
    #[test]
    fn shear_matches_the_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️cases/sheet-shear.json")).unwrap();
        let sheet = &fixture["sheet"];
        let op = &fixture["operation"];
        let min: [f64; 3] = serde_json::from_value(sheet["min"].clone()).unwrap();
        let max: [f64; 3] = serde_json::from_value(sheet["max"].clone()).unwrap();
        let near = |actual: f64, expected: f64| assert!((actual - expected).abs() < 1e-12, "{actual} differs from {expected}");
        for case in fixture["cases"].as_array().unwrap() {
            let numeric = |key: &str| case[key].as_f64().or_else(|| op[key].as_f64()).unwrap();
            let settings = ShearSettings { gap: numeric("gap"), length: numeric("length"), max_thickness: numeric("maxThickness"), rake: numeric("rake") };
            let pose = Pose {
                position: serde_json::from_value(case.get("position").unwrap_or(&op["pose"]["position"]).clone()).unwrap(),
                ..Pose::default()
            };
            let certified = case.get("material").unwrap_or(&sheet["material"]) == "mildSteel" && case["stockAngle"].as_f64().unwrap_or(0.0) == 0.0;
            let plan = resolve_shear(settings, &pose, [min, max], certified);
            assert_eq!(plan.is_some(), case["valid"].as_bool().unwrap(), "{}", case["id"]);
            let Some(plan) = plan else { continue; };
            let volumes = plan.pieces.map(|[low, high]| (0..3).map(|axis| high[axis] - low[axis]).product::<f64>());
            let expected = &fixture["expected"];
            near(volumes[0], expected["volumes"][0].as_f64().unwrap());
            near(volumes[1], expected["volumes"][1].as_f64().unwrap());
            near(volumes.iter().sum(), expected["unchangedVolume"].as_f64().unwrap());
            assert_eq!(plan.pieces[0][1][1], plan.pieces[1][0][1]);
            near(plan.pieces[0][1][1], expected["sharesCutPlaneAt"].as_f64().unwrap());
            near(plan.moving_edge[0][1] - plan.fixed_edge[0][1], settings.gap);
            near(plan.moving_edge[1][2] - plan.stroke, min[2]);
            near((plan.moving_edge[1][2] - plan.moving_edge[0][2]).atan2(settings.length), settings.rake);
        }
    }
}
