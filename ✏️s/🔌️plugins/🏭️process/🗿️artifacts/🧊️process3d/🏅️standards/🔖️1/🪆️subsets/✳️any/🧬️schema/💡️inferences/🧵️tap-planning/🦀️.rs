//! 🧵️ Bounded geometric planning for a tap entering a certified through-pilot.

use p3d_slot_boundaries::kernel_shapes::annular_drill_tolerance;
use semio_framework_3d_brep_engine::{Brep};
use p3d_slot_boundaries::kernel_shapes::OpenBoreCertificate;
use semio_s_artifact_process_process3d_model::snapshot::{Pose, StockMaterial};

/// 🪛️ Explicit radial and axial dimensions of one tap stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TapSettings {
    pub minor_radius: f64,
    pub major_radius: f64,
    pub pitch: f64,
    pub stroke_depth: f64,
    pub lead_length: f64,
}

/// 📐️ Proven full-profile engagement interval; no thread boundary is claimed.
#[derive(Clone, Copy, Debug)]
pub struct TapPlan {
    pub pilot: OpenBoreCertificate,
    pub center: [f64; 2],
    pub minor_radius: f64,
    pub major_radius: f64,
    pub pitch: f64,
    pub engagement_top: f64,
    pub engagement_bottom: f64,
    pub full_thread_depth: f64,
    pub engaged_turns: f64,
}

/// 🎯️ Requires the selected live through-pilot, mild steel, matching axis and a full engaged turn.
pub fn resolve_tap(settings: TapSettings, pose: &Pose, pilot: Option<&OpenBoreCertificate>, material: Option<StockMaterial>) -> Option<TapPlan> {
    let bore = pilot?;
    let TapSettings { minor_radius, major_radius, pitch, stroke_depth, lead_length } = settings;
    let tolerance = annular_drill_tolerance();
    if material != Some(StockMaterial::MildSteel) || pose.angle != 0.0
        || !pose.position.iter().chain(&pose.axis).all(|value| value.is_finite())
        || !bore.origin.into_iter().chain(bore.dimensions).chain(bore.center).chain([bore.radius, minor_radius, major_radius, pitch, stroke_depth, lead_length]).all(f64::is_finite)
        || !bore.dimensions.into_iter().all(|value| value > tolerance) || bore.radius <= tolerance || minor_radius <= tolerance
        || major_radius - minor_radius <= tolerance || pitch <= tolerance || lead_length <= tolerance || stroke_depth <= lead_length
        || stroke_depth > bore.dimensions[2] || (minor_radius - bore.radius).abs() > tolerance { return None; }
    let maximum: [f64; 3] = std::array::from_fn(|i| bore.origin[i] + bore.dimensions[i]);
    if !(0..3).all(|i| maximum[i].is_finite() && maximum[i] > bore.origin[i]) { return None; }
    let [x, y, z] = pose.position;
    let [bx, by] = bore.center;
    let top = maximum[2];
    if !top.is_finite() || (x - bx).abs() > tolerance || (y - by).abs() > tolerance || (z - top).abs() > tolerance
        || bx - major_radius <= bore.origin[0] + tolerance || bx + major_radius >= maximum[0] - tolerance
        || by - major_radius <= bore.origin[1] + tolerance || by + major_radius >= maximum[1] - tolerance { return None; }
    let full_thread_depth = stroke_depth - lead_length;
    let engaged_turns = full_thread_depth / pitch;
    let engagement_top = top - lead_length;
    let engagement_bottom = top - stroke_depth;
    if ![full_thread_depth, engaged_turns, engagement_top, engagement_bottom].into_iter().all(f64::is_finite) || full_thread_depth < pitch { return None; }
    Some(TapPlan { pilot: *bore, center: bore.center, minor_radius, major_radius, pitch, engagement_top, engagement_bottom, full_thread_depth, engaged_turns })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 🧪️ Matches the neutral engagement fixture and rejects unproved or unreachable pilots.
    #[test]
    fn tap_matches_certified_pilot_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️cases/tap-engagement.json")).unwrap();
        let n = |part: &str, key: &str| fixture[part][key].as_f64().unwrap();
        let stock = &fixture["stock"];
        let pilot = OpenBoreCertificate { origin: serde_json::from_value(stock["origin"].clone()).unwrap(), dimensions: serde_json::from_value(stock["dimensions"].clone()).unwrap(), center: serde_json::from_value(fixture["pilot"]["center"].clone()).unwrap(), radius: n("pilot", "radius") };
        let pose = Pose { position: serde_json::from_value(fixture["tap"]["entry"].clone()).unwrap(), ..Pose::default() };
        let tap = TapSettings { minor_radius: n("tap", "minorRadius"), major_radius: n("tap", "majorRadius"), pitch: n("tap", "pitch"), stroke_depth: n("tap", "strokeDepth"), lead_length: n("tap", "leadLength") };
        let result = resolve_tap(tap, &pose, Some(&pilot), Some(StockMaterial::MildSteel)).unwrap();
        assert_eq!(result.pilot.center, pilot.center);
        assert_eq!(result.pilot.radius, pilot.radius);
        for (actual, key) in [(result.full_thread_depth, "fullThreadDepth"), (result.engaged_turns, "fullTurns"), (result.engagement_top, "engagementTop"), (result.engagement_bottom, "engagementBottom")] { assert!((actual - n("expected", key)).abs() < 1e-12); }
        assert!(resolve_tap(tap, &pose, None, Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_tap(tap, &pose, Some(&pilot), Some(StockMaterial::Concrete)).is_none());
        assert!(resolve_tap(tap, &pose, Some(&pilot), Some(StockMaterial::Timber)).is_none());
        assert!(resolve_tap(tap, &pose, Some(&pilot), None).is_none());
        assert!(resolve_tap(TapSettings { minor_radius: tap.minor_radius + 0.001, ..tap }, &pose, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_tap(TapSettings { major_radius: tap.minor_radius, ..tap }, &pose, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_tap(TapSettings { pitch: 0.0, ..tap }, &pose, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_tap(TapSettings { pitch: f64::NAN, ..tap }, &pose, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_tap(TapSettings { lead_length: 0.0, ..tap }, &pose, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_tap(TapSettings { lead_length: -0.001, ..tap }, &pose, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_tap(TapSettings { lead_length: tap.stroke_depth - tap.pitch / 2.0, ..tap }, &pose, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_tap(TapSettings { stroke_depth: pilot.dimensions[2] + 0.001, ..tap }, &pose, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_tap(TapSettings { major_radius: 0.06, ..tap }, &pose, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
        let shifted = Pose { position: [pose.position[0] + 0.001, pose.position[1], pose.position[2]], ..pose.clone() };
        assert!(resolve_tap(tap, &shifted, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
        let off_top = Pose { position: [pose.position[0], pose.position[1], pose.position[2] - 0.001], ..pose.clone() };
        assert!(resolve_tap(tap, &off_top, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
        let tilted = Pose { angle: 0.1, ..pose };
        assert!(resolve_tap(tap, &tilted, Some(&pilot), Some(StockMaterial::MildSteel)).is_none());
    }
}
