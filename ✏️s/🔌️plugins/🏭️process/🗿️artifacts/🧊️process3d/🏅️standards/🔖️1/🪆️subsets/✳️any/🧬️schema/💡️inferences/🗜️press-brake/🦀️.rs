//! 🗜️ An ideal symmetric air-bend stroke and the exact constant-thickness resulting section.

use semio_s_artifact_process_process3d_records::document_records::Pose;

/// ⚙️ Installed punch, die, and sheet-capacity settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirBendSettings {
    pub die_opening: f64,
    pub bend_length: f64,
    pub max_stroke: f64,
    pub bend_radius: f64,
    pub bend_angle: f64,
    pub max_thickness: f64,
    pub table_length: f64,
}

/// 📐️ A bent section in world YZ, extruded across the original sheet width in X.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirBendPlan {
    pub span: [f64; 2],
    pub outline: [[f64; 2]; 8],
    pub arc_center: [f64; 2],
    pub inside_radius: f64,
    pub thickness: f64,
    pub angle: f64,
    pub stroke: f64,
}

/// 🪜️ Resolves the press stroke and curved section only if both flanges can reach the ideal V-die shoulders.
pub fn resolve_air_bend(settings: AirBendSettings, pose: &Pose, stock: [[f64; 3]; 2], mild_steel: bool) -> Option<AirBendPlan> {
    let AirBendSettings { die_opening, bend_length, max_stroke, bend_radius, bend_angle, max_thickness, table_length } = settings;
    if !mild_steel || pose.angle != 0.0 || !pose.position.iter().chain(&pose.axis).all(|value| value.is_finite())
        || ![die_opening, bend_length, max_stroke, bend_radius, max_thickness, table_length]
            .into_iter().all(|value| value.is_finite() && value > 0.0)
        || bend_angle <= 0.0 || !bend_angle.is_finite() || bend_angle >= std::f64::consts::PI {
        return None;
    }

    let [min, max] = stock;
    let extent: [f64; 3] = std::array::from_fn(|axis| max[axis] - min[axis]);
    let [x, line, z] = pose.position;
    let half_span = bend_length.min(table_length) * 0.5;
    let thickness = extent[2];
    let tolerance = 16.0 * f64::EPSILON * max[2].abs().max(thickness);
    if !extent.into_iter().all(|value| value.is_finite() && value > 0.0) || thickness > max_thickness
        || x - half_span > min[0] || x + half_span < max[0] || (z - max[2]).abs() > tolerance {
        return None;
    }

    let neutral_radius = bend_radius + thickness * 0.5;
    let outside_radius = bend_radius + thickness;
    let half_angle = bend_angle * 0.5;
    let (half_sin, half_cos) = half_angle.sin_cos();
    let half_die = die_opening * 0.5;
    let shoulder = (half_die - neutral_radius * half_sin) / half_cos;
    let stroke = (half_die * half_sin - neutral_radius * (1.0 - half_cos)) / half_cos;
    let allowance = neutral_radius * half_angle;
    let tangent_y = line - allowance;
    let moving_flange = max[1] - line - allowance;
    if ![shoulder, stroke, tangent_y, moving_flange].into_iter().all(f64::is_finite)
        || shoulder < 0.0 || tangent_y <= min[1] || tangent_y - min[1] < shoulder
        || moving_flange <= 0.0 || moving_flange < shoulder || stroke <= 0.0 || stroke > max_stroke {
        return None;
    }

    let center = [tangent_y, min[2] + outside_radius];
    let (sine, cosine) = bend_angle.sin_cos();
    let end = |radius: f64| [center[0] + radius * sine, center[1] - radius * cosine];
    let tip = |[y, z]: [f64; 2]| [y + moving_flange * cosine, z + moving_flange * sine];
    let outer_end = end(outside_radius);
    let inner_end = end(bend_radius);
    let outline = [[min[1], min[2]], [tangent_y, min[2]], outer_end, tip(outer_end),
        tip(inner_end), inner_end, [tangent_y, max[2]], [min[1], max[2]]];
    if !outline.iter().flatten().all(|value| value.is_finite()) { return None; }
    Some(AirBendPlan { span: [min[0], max[0]], outline, arc_center: center, inside_radius: bend_radius, thickness, angle: bend_angle, stroke })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 🧪️ Matches the independent circular section, die contact, and moving flange.
    #[test]
    fn bend_matches_the_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️cases/press-brake.json")).unwrap();
        let sheet = &fixture["sheet"];
        let op = &fixture["tool"];
        let stock: [[f64; 3]; 2] = [serde_json::from_value(sheet["min"].clone()).unwrap(), serde_json::from_value(sheet["max"].clone()).unwrap()];
        let near = |actual: f64, expected: f64| assert!((actual - expected).abs() < 1e-12, "{actual} differs from {expected}");
        for case in fixture["cases"].as_array().unwrap() {
            let numeric = |key: &str| case[key].as_f64().or_else(|| op[key].as_f64()).unwrap();
            let settings = AirBendSettings {
                die_opening: numeric("dieOpening"), bend_length: numeric("span"), max_stroke: numeric("maxStroke"),
                bend_radius: numeric("insideRadius"), bend_angle: numeric("angle"), max_thickness: numeric("ratedThickness"),
                table_length: numeric("tableLength"),
            };
            let pose = Pose {
                position: serde_json::from_value(case.get("position").unwrap_or(&op["pose"]["position"]).clone()).unwrap(),
                ..Pose::default()
            };
            let certified = case.get("material").unwrap_or(&sheet["material"]) == "mildSteel" && case["stockAngle"].as_f64().unwrap_or(0.0) == 0.0;
            let plan = resolve_air_bend(settings, &pose, stock, certified);
            assert_eq!(plan.is_some(), case["admitted"].as_bool().unwrap(), "{}", case["id"]);
            let Some(plan) = plan else { continue; };
            let expected = &fixture["expected"];
            let [outer_tip, inner_tip] = [plan.outline[3], plan.outline[4]];
            near((outer_tip[0] - inner_tip[0]).hypot(outer_tip[1] - inner_tip[1]), expected["thickness"].as_f64().unwrap());
            if case["id"] == "quarter-turn" {
                near(plan.stroke, expected["stroke"].as_f64().unwrap());
                for axis in 0..2 {
                    near((plan.outline[1][axis] + plan.outline[6][axis]) * 0.5, expected["firstNeutralEnd"][axis].as_f64().unwrap());
                    near((outer_tip[axis] + inner_tip[axis]) * 0.5, expected["movingNeutralTip"][axis].as_f64().unwrap());
                }
            }
        }
    }
}
