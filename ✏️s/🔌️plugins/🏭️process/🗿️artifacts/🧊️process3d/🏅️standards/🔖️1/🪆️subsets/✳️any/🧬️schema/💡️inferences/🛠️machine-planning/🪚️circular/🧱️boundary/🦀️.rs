//! 📏️ Exact square and beveled remainder construction for a certified portable saw pass.

use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};

use process3d_cut_plans::circular::CircularPlan;

/// 🪵️ Extrudes each certified XZ section without converting either remainder into a bounding box.
pub fn circular_crosscut_remainders(
    kernel: &mut Brep, plan: &CircularPlan, feed_limits: [f64; 2],
) -> Result<[GeometryHandle; 2], BrepError> {
    let [near, far] = feed_limits;
    let build = |kernel: &mut Brep, section: [[f64; 2]; 4]| {
        let points = [section[0], section[3], section[2], section[1]].map(|[x, z]| [x, near, z]);
        let face = kernel.planar_face_from_points_sync(&points)?;
        let result = kernel.extrude_sync(&face, [0.0, 1.0, 0.0], far - near);
        kernel.dispose_sync(&face);
        let solid = result?;
        if let Err(issues) = kernel.validate_gate_sync(&solid) {
            kernel.dispose_sync(&solid);
            return Err(BrepError::Operation(format!("circular crosscut boundary failed validation: {issues:?}")));
        }
        Ok(solid)
    };
    let left = build(kernel, plan.sections[0])?;
    match build(kernel, plan.sections[1]) {
        Ok(right) => Ok([left, right]),
        Err(error) => {
            kernel.dispose_sync(&left);
            Err(error)
        }
    }
}

