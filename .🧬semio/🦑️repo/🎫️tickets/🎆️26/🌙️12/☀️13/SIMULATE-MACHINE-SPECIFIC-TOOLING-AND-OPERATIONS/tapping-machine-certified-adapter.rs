//! 🧵️ Prospective adapter: only the selected replay leaf may supply this evidence.

use semio_framework_3d_brep_engine::OpenBoreCertificate;
use semio_s_artifact_process_process3d_model::snapshot::{Pose, StockMaterial};
use super::{plan_tapping, TapMotionPlan, TapPilot, TapTool};

/// 🔐️ Plans against the selected leaf's current bore certificate and material provenance.
pub(crate) fn plan_certified_tap(
    revision: &str,
    certificate: Option<&OpenBoreCertificate>,
    material: Option<StockMaterial>,
    pose: &Pose,
    tool: TapTool,
    occupied: &[[[f64; 3]; 2]],
    tolerance: f64,
) -> Option<TapMotionPlan> {
    let bore = certificate?;
    if material != Some(StockMaterial::MildSteel) || pose.angle != 0.0 || !pose.axis.iter().all(|v| v.is_finite()) {
        return None;
    }
    let max = std::array::from_fn(|i| bore.origin[i] + bore.dimensions[i]);
    let pilot = TapPilot {
        revision, bounds: [bore.origin, max], center: bore.center, radius: bore.radius,
        axis: [0.0, 0.0, 1.0], through: true, mild_steel: true,
    };
    plan_tapping(Some(pilot), tool, pose.position, occupied, tolerance)
}
