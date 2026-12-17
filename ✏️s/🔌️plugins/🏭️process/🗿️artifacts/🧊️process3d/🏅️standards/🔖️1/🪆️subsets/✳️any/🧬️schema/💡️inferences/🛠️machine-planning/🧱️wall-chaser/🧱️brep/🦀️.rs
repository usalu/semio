//! 🌫️ Exact twin-disc subtraction for the admitted wall-chaser sweep.

use p3d_slot_boundaries::kernel_shapes::ProcessKernel;
use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};

use super::{ChaserCut, ChaserPlan, ChaserTool};

/// 🛤️ Cuts both stopped kerfs and checks that one closed panel with the retained rib remains.
pub fn cut_wall_chaser(
    kernel: &mut Brep,
    panel: &GeometryHandle,
    plan: &ChaserPlan,
    cut: ChaserCut,
    tool: ChaserTool,
) -> Result<(GeometryHandle, f64), BrepError> {
    let [first, second] = plan.wheel_centers;
    let origin = [first[0], first[1] + (second[1] - first[1]) * 0.5, first[2]];
    let mut temporary = Vec::new();
    let result = (|| {
        let local = kernel.translate_sync(panel, origin.map(|value| -value))?;
        temporary.push(local.clone());
        let before = kernel.precise_volume_sync(&local)?;
        let capsule = kernel.capsule_prism_sync(cut.length, tool.radius, tool.kerf)?;
        temporary.push(capsule.clone());
        let upright = kernel.rotate_sync(&capsule, [1.0, 0.0, 0.0], std::f64::consts::FRAC_PI_2)?;
        temporary.push(upright.clone());
        let mut cutters = Vec::with_capacity(2);
        for center in [first, second] {
            let placement = [center[0] - origin[0], center[1] - origin[1] + tool.kerf * 0.5, center[2] - origin[2]];
            let cutter = kernel.translate_sync(&upright, placement)?;
            temporary.push(cutter.clone());
            cutters.push(cutter);
        }
        let remaining = kernel.compound_cut_sync(&local, &cutters)?;
        temporary.push(remaining.clone());
        kernel.validate_gate_sync(&remaining).map_err(|issues| {
            BrepError::Operation(format!("Wall chaser produced an invalid boundary: {issues:?}"))
        })?;
        let pieces = kernel.lumps_sync(&remaining)?;
        let count = pieces.len();
        for piece in pieces {
            if piece != remaining {
                kernel.dispose_sync(&piece);
            }
        }
        if count != 1 {
            return Err(BrepError::Operation("Wall chaser must leave one connected concrete panel".into()));
        }
        let volume = kernel.precise_volume_sync(&remaining)?;
        let removed = before - volume;
        if !removed.is_finite() || (removed - plan.removed_volume).abs() > 1e-12_f64.max(plan.removed_volume * 1e-5) {
            return Err(BrepError::Operation(format!(
                "Wall chaser removed {removed:.17e}, expected {:.17e}", plan.removed_volume
            )));
        }
        Ok((kernel.translate_sync(&remaining, origin)?, volume))
    })();
    for handle in temporary {
        kernel.dispose_sync(&handle);
    }
    result
}
