//! ⚡️ Bounded resistance spot-weld admission over two certified contacting sheets.

use p3d_slot_boundaries::kernel_shapes::annular_drill_tolerance;
use semio_framework_3d_brep_engine::Brep;
use semio_s_artifact_process_process3d_records::document_records::{Pose, StockMaterial};

/// 🧱️ One selected live axis-aligned rectangular sheet with material evidence.
#[derive(Clone, Copy, Debug)]
pub struct SheetWitness<'a> {
    pub id: &'a str,
    pub bounds: [[f64; 3]; 2],
    pub material: StockMaterial,
}

/// 🤝️ A separately verified common face of the ordered selected sheets.
#[derive(Clone, Copy, Debug)]
pub struct ContactWitness<'a> {
    pub lower_id: &'a str,
    pub upper_id: &'a str,
    pub height: f64,
}

/// 🧭️ A supported throat approach in the aligned sheet frame.
#[derive(Clone, Copy, Debug)]
pub enum ThroatApproach { NegativeX }

/// 🗜️ Electrode capacity and intended bounded nugget support.
#[derive(Clone, Copy, Debug)]
pub struct SpotWeldSettings {
    pub electrode_radius: f64,
    pub nugget_radius: f64,
    pub lower_penetration: f64,
    pub upper_penetration: f64,
    pub stroke: f64,
    pub max_stack: f64,
    pub throat_reach: f64,
    pub approach: ThroatApproach,
}

/// ⚡️ A joint support retaining both input identities and their unchanged member bounds.
#[derive(Clone, Copy, Debug)]
pub struct SpotWeldPlan<'a> {
    pub lower_id: &'a str,
    pub upper_id: &'a str,
    pub lower_bounds: [[f64; 3]; 2],
    pub upper_bounds: [[f64; 3]; 2],
    pub overlap: [[f64; 2]; 2],
    pub axis: [f64; 2],
    pub interface_height: f64,
    pub nugget_radius: f64,
    pub nugget_span: [f64; 2],
    pub support_area: f64,
    pub stack: f64,
    pub throat: f64,
    pub electrode_centers: [[f64; 3]; 2],
}

/// 🎯️ Requires exact certified face contact and an accessible electrode and nugget footprint.
pub fn resolve_spot_weld<'a>(lower: Option<SheetWitness<'a>>, upper: Option<SheetWitness<'a>>, contact: Option<ContactWitness<'a>>, settings: SpotWeldSettings, pose: &Pose) -> Option<SpotWeldPlan<'a>> {
    let (lower, upper, contact) = (lower?, upper?, contact?);
    let SpotWeldSettings { electrode_radius, nugget_radius, lower_penetration, upper_penetration, stroke, max_stack, throat_reach, approach } = settings;
    let tolerance = annular_drill_tolerance();
    if lower.id.is_empty() || upper.id.is_empty() || lower.id == upper.id || contact.lower_id != lower.id || contact.upper_id != upper.id
        || lower.material != StockMaterial::MildSteel || upper.material != StockMaterial::MildSteel || pose.angle != 0.0
        || !pose.position.iter().chain(&pose.axis).all(|value| value.is_finite())
        || ![electrode_radius, nugget_radius, lower_penetration, upper_penetration, stroke, max_stack, throat_reach].into_iter().all(|value| value.is_finite() && value > tolerance)
        || nugget_radius > electrode_radius || !contact.height.is_finite() { return None; }
    let [low_min, low_max] = lower.bounds;
    let [high_min, high_max] = upper.bounds;
    if !low_min.into_iter().chain(low_max).chain(high_min).chain(high_max).all(f64::is_finite)
        || !(0..3).all(|i| { let low = low_max[i] - low_min[i]; let high = high_max[i] - high_min[i]; low.is_finite() && high.is_finite() && low > tolerance && high > tolerance })
        || low_max[2] != contact.height || high_min[2] != contact.height { return None; }
    let lower_thickness = low_max[2] - low_min[2];
    let upper_thickness = high_max[2] - high_min[2];
    if ![lower_thickness, upper_thickness].into_iter().all(|thickness| (0.0005..=0.003).contains(&thickness))
        || nugget_radius < 0.75 * lower_thickness.max(upper_thickness) { return None; }
    let stack = high_max[2] - low_min[2];
    let [x, y, z] = pose.position;
    let overlap = [[low_min[0].max(high_min[0]), low_min[1].max(high_min[1])], [low_max[0].min(high_max[0]), low_max[1].min(high_max[1])]];
    let throat = match approach { ThroatApproach::NegativeX => x - low_min[0].min(high_min[0]) };
    let support_area = std::f64::consts::PI * nugget_radius * nugget_radius;
    let nugget_span = [contact.height - lower_penetration, contact.height + upper_penetration];
    if ![lower_thickness, upper_thickness, stack, throat, support_area, nugget_span[0], nugget_span[1]].into_iter().all(f64::is_finite)
        || lower_penetration >= lower_thickness - tolerance || upper_penetration >= upper_thickness - tolerance || stroke < stack || max_stack < stack || throat > throat_reach
        || (z - high_max[2]).abs() > tolerance || x - electrode_radius <= overlap[0][0] + tolerance || x + electrode_radius >= overlap[1][0] - tolerance
        || y - electrode_radius <= overlap[0][1] + tolerance || y + electrode_radius >= overlap[1][1] - tolerance { return None; }
    Some(SpotWeldPlan { lower_id: lower.id, upper_id: upper.id, lower_bounds: lower.bounds, upper_bounds: upper.bounds, overlap, axis: [x, y], interface_height: contact.height, nugget_radius, nugget_span, support_area, stack, throat, electrode_centers: [[x, y, low_min[2]], [x, y, high_max[2]]] })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 🧪️ Matches the neutral contact fixture and fails closed on unsupported assemblies.
    #[test]
    fn spot_weld_matches_contact_fixture() {
        let f: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️cases/spot-weld-contact.json")).unwrap();
        let sheet = |key| SheetWitness { id: f[key]["id"].as_str().unwrap(), bounds: [serde_json::from_value(f[key]["min"].clone()).unwrap(), serde_json::from_value(f[key]["max"].clone()).unwrap()], material: StockMaterial::MildSteel };
        let (lower, upper) = (sheet("lower"), sheet("upper"));
        let contact = ContactWitness { lower_id: lower.id, upper_id: upper.id, height: f["contact"]["height"].as_f64().unwrap() };
        let n = |part: &str, key: &str| f[part][key].as_f64().unwrap();
        assert_eq!(f["tool"]["throatApproach"], "negativeX");
        let settings = SpotWeldSettings { electrode_radius: n("tool", "electrodeRadius"), nugget_radius: n("tool", "nuggetRadius"), lower_penetration: n("tool", "lowerPenetration"), upper_penetration: n("tool", "upperPenetration"), stroke: n("tool", "stroke"), max_stack: n("tool", "maxStack"), throat_reach: n("tool", "throatReach"), approach: ThroatApproach::NegativeX };
        let pose = Pose { position: serde_json::from_value(f["tool"]["entry"].clone()).unwrap(), ..Pose::default() };
        let run = |l, u, c, t, p: &Pose| resolve_spot_weld(l, u, c, t, p);
        let plan = run(Some(lower), Some(upper), Some(contact), settings, &pose).unwrap();
        assert_eq!([plan.lower_id, plan.upper_id], [lower.id, upper.id]);
        assert_eq!([plan.lower_bounds, plan.upper_bounds], [lower.bounds, upper.bounds]);
        let near = |a: f64, b: f64| assert!((a-b).abs() < 1e-12, "{a} vs {b}");
        for (actual, key) in [(plan.stack, "stack"), (plan.throat, "throat"), (plan.nugget_span[0], "nuggetBottom"), (plan.nugget_span[1], "nuggetTop"), (plan.support_area, "supportArea")] { near(actual, n("expected", key)); }
        assert_eq!(plan.overlap[0], serde_json::from_value::<[f64; 2]>(f["expected"]["overlapMin"].clone()).unwrap());
        assert_eq!(plan.overlap[1], serde_json::from_value::<[f64; 2]>(f["expected"]["overlapMax"].clone()).unwrap());
        assert!(run(None, Some(upper), Some(contact), settings, &pose).is_none());
        assert!(run(Some(lower), Some(lower), Some(contact), settings, &pose).is_none());
        assert!(run(Some(lower), Some(upper), None, settings, &pose).is_none());
        assert!(run(Some(lower), Some(upper), Some(ContactWitness { upper_id: "other", ..contact }), settings, &pose).is_none());
        let mut gap = upper; gap.bounds[0][2] += 1e-6;
        assert!(run(Some(lower), Some(gap), Some(contact), settings, &pose).is_none());
        let mut overlapping = upper; overlapping.bounds[0][2] -= 1e-6;
        assert!(run(Some(lower), Some(overlapping), Some(contact), settings, &pose).is_none());
        assert!(run(Some(lower), Some(SheetWitness { material: StockMaterial::Timber, ..upper }), Some(contact), settings, &pose).is_none());
        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { nugget_radius: 0.007, ..settings }, &pose).is_none());
        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { lower_penetration: 0.002, ..settings }, &pose).is_none());
        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { lower_penetration: 0.001, ..settings }, &pose).is_none());
        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { nugget_radius: 0.001, ..settings }, &pose).is_none());
        let mut thick = lower;
        thick.bounds[0][2] = -0.0035;
        assert!(run(Some(thick), Some(upper), Some(contact), SpotWeldSettings { max_stack: 0.006, ..settings }, &pose).is_none());
        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { stroke: 0.002, ..settings }, &pose).is_none());
        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { stroke: f64::NAN, ..settings }, &pose).is_none());
        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { max_stack: 0.002, ..settings }, &pose).is_none());
        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { throat_reach: 0.05, ..settings }, &pose).is_none());
        let edge = Pose { position: [0.039, 0.0, pose.position[2]], ..pose.clone() };
        assert!(run(Some(lower), Some(upper), Some(contact), settings, &edge).is_none());
        let wrong_height = Pose { position: [0.0, 0.0, 0.0], ..pose.clone() };
        assert!(run(Some(lower), Some(upper), Some(contact), settings, &wrong_height).is_none());
        let tilted = Pose { angle: 0.1, ..pose };
        assert!(run(Some(lower), Some(upper), Some(contact), settings, &tilted).is_none());
    }
}
