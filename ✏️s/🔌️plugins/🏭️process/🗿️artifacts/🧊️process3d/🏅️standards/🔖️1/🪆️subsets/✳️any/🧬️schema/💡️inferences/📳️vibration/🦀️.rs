//! 📳️ Immersion of a vertical compaction needle and its affected region in fresh concrete.

use semio_s_artifact_process_process3d_records::document_records::Pose;

/// 🪛️ Measured needle, insertion, and dwell used for one immersion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VibrationNeedle {
    pub radius: f64,
    pub length: f64,
    pub immersion_depth: f64,
    pub action_radius: f64,
    pub duration_seconds: f64,
}

/// 🧱️ The cylinder of influence clipped to the certified fresh stock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VibrationRegion {
    top: [f64; 3],
    depth: f64,
    radius: f64,
    stock: [[f64; 3]; 2],
    pub duration_seconds: f64,
}

/// 📈️ Applied insertions and recorded dwell on the current certified stock lineage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VibrationProgress {
    pub passes: u64,
    pub dwell_seconds: f64,
    latest: VibrationRegion,
}

/// ➕️ Records an insertion whose influence overlaps the previous insertion.
pub fn advance_vibration(previous: Option<VibrationProgress>, region: VibrationRegion) -> Option<VibrationProgress> {
    let (passes, dwell_seconds) = if let Some(previous) = previous {
        let latest = previous.latest;
        let horizontal_gap = (region.top[0] - latest.top[0]).hypot(region.top[1] - latest.top[1]);
        if horizontal_gap >= region.radius + latest.radius { return None; }
        (previous.passes.checked_add(1)?, previous.dwell_seconds + region.duration_seconds)
    } else {
        (1, region.duration_seconds)
    };
    dwell_seconds.is_finite().then_some(VibrationProgress { passes, dwell_seconds, latest: region })
}

impl VibrationRegion {
    /// 📍️ Tests whether the stock point lies inside the influenced cylinder.
    pub fn contains(&self, point: [f64; 3]) -> bool {
        (0..3).all(|axis| self.stock[0][axis] <= point[axis] && point[axis] <= self.stock[1][axis])
            && point[2] >= self.top[2] - self.depth && point[2] <= self.top[2]
            && (point[0] - self.top[0]).hypot(point[1] - self.top[1]) <= self.radius
    }

    /// 📐️ A tight axis-aligned envelope for visualizing the region on the stock.
    pub fn bounds(&self) -> [[f64; 3]; 2] {
        let min = [self.top[0] - self.radius, self.top[1] - self.radius, self.top[2] - self.depth];
        let max = [self.top[0] + self.radius, self.top[1] + self.radius, self.top[2]];
        [
            std::array::from_fn(|axis| min[axis].max(self.stock[0][axis])),
            std::array::from_fn(|axis| max[axis].min(self.stock[1][axis])),
        ]
    }
}

/// 📏️ Resolves immersion only when the needle stays inside aligned certified fresh stock.
pub fn resolve_vibration(needle: VibrationNeedle, pose: &Pose, stock: [[f64; 3]; 2], fresh: bool) -> Option<VibrationRegion> {
    if !fresh || pose.angle != 0.0 || !pose.position.iter().chain(&pose.axis).all(|value| value.is_finite())
        || ![needle.radius, needle.length, needle.immersion_depth, needle.action_radius, needle.duration_seconds]
            .into_iter().all(|value| value.is_finite() && value > 0.0)
        || needle.radius > needle.action_radius || needle.immersion_depth > needle.length {
        return None;
    }
    let [min, max] = stock;
    let extent: [f64; 3] = std::array::from_fn(|axis| max[axis] - min[axis]);
    if !extent.into_iter().all(|length| length.is_finite() && length > 0.0) {
        return None;
    }
    let [x, y, z] = pose.position;
    let scale = max[2].abs().max(extent[2]);
    let tolerance = 16.0 * f64::EPSILON * scale;
    if (z - max[2]).abs() > tolerance || needle.immersion_depth > extent[2]
        || x - needle.radius < min[0] || x + needle.radius > max[0]
        || y - needle.radius < min[1] || y + needle.radius > max[1] {
        return None;
    }
    Some(VibrationRegion { top: [x, y, max[2]], depth: needle.immersion_depth, radius: needle.action_radius, stock, duration_seconds: needle.duration_seconds })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 🧪️ Uses an independently meshed fixture for immersion, clipping, and refusal.
    #[test]
    fn immersion_matches_the_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️cases/concrete-vibration.json")).unwrap();
        let stock: [[f64; 3]; 2] = [
            serde_json::from_value(fixture["stock"]["min"].clone()).unwrap(),
            serde_json::from_value(fixture["stock"]["max"].clone()).unwrap(),
        ];
        let op = &fixture["operation"];
        let mut progress = None;
        for case in fixture["sequence"].as_array().unwrap() {
            let needle = VibrationNeedle {
                radius: op["needleRadius"].as_f64().unwrap(),
                length: op["needleLength"].as_f64().unwrap(),
                immersion_depth: op["immersionDepth"].as_f64().unwrap(),
                action_radius: op["actionRadius"].as_f64().unwrap(),
                duration_seconds: op["durationSeconds"].as_f64().unwrap(),
            };
            let pose = Pose { position: serde_json::from_value(case["position"].clone()).unwrap(), ..Pose::default() };
            let region = resolve_vibration(needle, &pose, stock, true).unwrap();
            let next = advance_vibration(progress, region);
            assert_eq!(next.is_some(), case["admitted"].as_bool().unwrap());
            progress = next.or(progress);
            assert_eq!(progress.unwrap().passes, case["passes"].as_u64().unwrap());
            assert_eq!(progress.unwrap().dwell_seconds, case["dwellSeconds"].as_f64().unwrap());
        }
        for case in fixture["cases"].as_array().unwrap() {
            let field = |key: &str| case[key].as_f64().or_else(|| op[key].as_f64()).unwrap();
            let needle = VibrationNeedle {
                radius: field("needleRadius"),
                length: field("needleLength"),
                immersion_depth: field("immersionDepth"),
                action_radius: field("actionRadius"),
                duration_seconds: field("durationSeconds"),
            };
            let pose = Pose {
                position: serde_json::from_value(case.get("position").unwrap_or(&op["pose"]["position"]).clone()).unwrap(),
                angle: case["angle"].as_f64().unwrap_or(0.0),
                ..Pose::default()
            };
            let region = resolve_vibration(needle, &pose, stock, case["fresh"].as_bool().unwrap());
            assert_eq!(region.is_some(), case["valid"].as_bool().unwrap(), "{}", case["id"]);
            let Some(region) = region else { continue; };
            assert_eq!(region.duration_seconds, field("durationSeconds"));
            assert!(region.contains([pose.position[0], pose.position[1], pose.position[2] - 0.2]));
            assert!(!region.contains([pose.position[0], pose.position[1], 0.05]));
            if case["id"] == "fresh-center" {
                let expected: [[f64; 3]; 2] = serde_json::from_value(fixture["expected"]["influenceBounds"].clone()).unwrap();
                for (value, wanted) in region.bounds().into_iter().flatten().zip(expected.into_iter().flatten()) {
                    assert!((value - wanted).abs() < 1e-12);
                }
                assert!(!region.contains([0.3, 0.3, 0.25]));
            } else {
                assert_eq!(region.bounds()[1][0], stock[1][0]);
                assert!(!region.contains([0.61, 0.0, 0.25]));
            }
        }
    }
}
