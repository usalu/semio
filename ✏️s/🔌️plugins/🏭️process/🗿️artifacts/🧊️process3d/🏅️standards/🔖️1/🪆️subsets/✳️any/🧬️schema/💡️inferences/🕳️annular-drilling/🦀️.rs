//! 🕳️ Admits a vertical through-cut by a hollow annular cutter.

use p3d_slot_boundaries::kernel_shapes::annular_drill_tolerance;
use semio_framework_3d_brep_engine::Brep;
use semio_s_artifact_process_process3d_records::document_records::{Pose, StockMaterial};

/// 🪚️ Dimensions of the hollow cutting wall and available stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnularDrillSettings {
    pub outer_radius: f64,
    pub wall_thickness: f64,
    pub stroke_depth: f64,
    pub material: StockMaterial,
}

/// 📐️ A bounded cut into an outer stock piece and a separate retained core.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnularDrillPlan {
    pub stock: [[f64; 3]; 2],
    pub center: [f64; 2],
    pub outer_radius: f64,
    pub inner_radius: f64,
    pub height: f64,
    pub core_volume: f64,
    pub removed_volume: f64,
    pub outer_volume: f64,
}

/// 🎯️ Requires an aligned, fully crossed rectangular stock of the declared supported material.
pub fn resolve_annular_drill(settings: AnnularDrillSettings, pose: &Pose, stock: Option<[[f64; 3]; 2]>, material: Option<StockMaterial>) -> Option<AnnularDrillPlan> {
    let AnnularDrillSettings { outer_radius, wall_thickness, stroke_depth, material: required } = settings;
    if !matches!(required, StockMaterial::MildSteel | StockMaterial::Concrete) || material != Some(required) || pose.angle != 0.0
        || !pose.position.iter().chain(&pose.axis).all(|v| v.is_finite())
        || ![outer_radius, wall_thickness, stroke_depth].into_iter().all(|v| v.is_finite() && v > 0.0)
        || wall_thickness >= outer_radius { return None; }
    let stock = stock?;
    let [min, max] = stock;
    if !min.into_iter().chain(max).all(f64::is_finite) { return None; }
    let extent: [f64; 3] = std::array::from_fn(|i| max[i] - min[i]);
    if !extent.into_iter().all(|v| v.is_finite() && v > 0.0) || stroke_depth < extent[2]
        || (required == StockMaterial::MildSteel && extent[2] < 0.006) { return None; }
    let [x, y, z] = pose.position;
    let tolerance = annular_drill_tolerance();
    let inner_radius = outer_radius - wall_thickness;
    if inner_radius <= tolerance || outer_radius - inner_radius <= tolerance || (z - max[2]).abs() > tolerance
        || x - outer_radius <= min[0] + tolerance || x + outer_radius >= max[0] - tolerance
        || y - outer_radius <= min[1] + tolerance || y + outer_radius >= max[1] - tolerance { return None; }
    let core_volume = std::f64::consts::PI * inner_radius * inner_radius * extent[2];
    let outer_cut = std::f64::consts::PI * outer_radius * outer_radius * extent[2];
    let removed_volume = outer_cut - core_volume;
    let outer_volume = extent.into_iter().product::<f64>() - outer_cut;
    if ![inner_radius, core_volume, removed_volume, outer_volume].into_iter().all(|v| v.is_finite() && v > 0.0) { return None; }
    Some(AnnularDrillPlan { stock, center: [x, y], outer_radius, inner_radius, height: extent[2], core_volume, removed_volume, outer_volume })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 🧪️ Matches the neutral fixture and rejects unsupported cuts.
    #[test]
    fn annular_drill_matches_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️cases/annular-drilling.json")).unwrap();
        let stock = &fixture["stock"];
        let tool = &fixture["tool"];
        let number = |value: &serde_json::Value, key: &str| value[key].as_f64().unwrap();
        let [w, d, h] = [number(stock, "width"), number(stock, "depth"), number(stock, "height")];
        let bounds = [[-w/2.0, -d/2.0, -h/2.0], [w/2.0, d/2.0, h/2.0]];
        let pose = Pose { position: serde_json::from_value(tool["entry"].clone()).unwrap(), ..Pose::default() };
        let settings = AnnularDrillSettings { outer_radius: number(tool, "outerRadius"), wall_thickness: number(tool, "wallThickness"), stroke_depth: number(tool, "strokeDepth"), material: StockMaterial::MildSteel };
        let plan = resolve_annular_drill(settings, &pose, Some(bounds), Some(StockMaterial::MildSteel)).unwrap();
        for (actual, key) in [(plan.inner_radius, "innerRadius"), (plan.core_volume, "coreVolume"), (plan.removed_volume, "removedVolume"), (plan.outer_volume, "outerVolume")] {
            assert!((actual - number(&fixture["expected"], key)).abs() < 1e-12);
        }
        let too_thin = [[-w/2.0, -d/2.0, -0.002], [w/2.0, d/2.0, 0.002]];
        let thin_pose = Pose { position: [0.0, 0.0, 0.002], ..pose.clone() };
        assert!(resolve_annular_drill(settings, &thin_pose, Some(too_thin), Some(StockMaterial::MildSteel)).is_none());
        let concrete = AnnularDrillSettings { material: StockMaterial::Concrete, ..settings };
        assert!(resolve_annular_drill(concrete, &thin_pose, Some(too_thin), Some(StockMaterial::Concrete)).is_some());
        assert!(resolve_annular_drill(concrete, &pose, Some(bounds), Some(StockMaterial::Concrete)).is_some());
        assert!(resolve_annular_drill(settings, &pose, Some(bounds), Some(StockMaterial::Concrete)).is_none());
        assert!(resolve_annular_drill(settings, &pose, Some(bounds), None).is_none());
        assert!(resolve_annular_drill(settings, &pose, None, Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_annular_drill(AnnularDrillSettings { stroke_depth: h / 2.0, ..settings }, &pose, Some(bounds), Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_annular_drill(AnnularDrillSettings { wall_thickness: 0.0, ..settings }, &pose, Some(bounds), Some(StockMaterial::MildSteel)).is_none());
        assert!(resolve_annular_drill(AnnularDrillSettings { wall_thickness: settings.outer_radius, ..settings }, &pose, Some(bounds), Some(StockMaterial::MildSteel)).is_none());
        let tol = annular_drill_tolerance();
        assert!(resolve_annular_drill(AnnularDrillSettings { wall_thickness: tol / 2.0, ..settings }, &pose, Some(bounds), Some(StockMaterial::MildSteel)).is_none());
        let near_edge = Pose { position: [w/2.0 - settings.outer_radius - tol / 2.0, 0.0, h/2.0], ..pose.clone() };
        assert!(resolve_annular_drill(settings, &near_edge, Some(bounds), Some(StockMaterial::MildSteel)).is_none());
        let off_edge = Pose { position: [w/2.0, 0.0, h/2.0], ..pose.clone() };
        assert!(resolve_annular_drill(settings, &off_edge, Some(bounds), Some(StockMaterial::MildSteel)).is_none());
        let tilted = Pose { angle: 0.1, ..pose };
        assert!(resolve_annular_drill(settings, &tilted, Some(bounds), Some(StockMaterial::MildSteel)).is_none());
    }
}
