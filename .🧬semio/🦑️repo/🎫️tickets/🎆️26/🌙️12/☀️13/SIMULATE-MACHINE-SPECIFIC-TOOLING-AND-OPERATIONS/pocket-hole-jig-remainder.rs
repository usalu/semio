use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};
use semio_s_artifact_process_process3d_machine_planning::pocket_jig::{AxialSegment, PocketJigPlan};

fn cutter(kernel: &mut Brep, segment: AxialSegment, axis: [f64; 3]) -> Result<GeometryHandle, BrepError> {
    let length = (segment.to[1] - segment.from[1]).hypot(segment.to[2] - segment.from[2]);
    let cylinder = kernel.cylinder_prim_sync(segment.radius, length)?;
    let rotation = (-axis[1]).atan2(axis[2]);
    let rotated = kernel.rotate_sync(&cylinder, [1.0, 0.0, 0.0], rotation);
    kernel.dispose_sync(&cylinder);
    let rotated = rotated?;
    let placed = kernel.translate_sync(&rotated, segment.from);
    kernel.dispose_sync(&rotated);
    placed
}

fn cut_segment(kernel: &mut Brep, solid: &GeometryHandle, segment: AxialSegment, axis: [f64; 3]) -> Result<GeometryHandle, BrepError> {
    let tool = cutter(kernel, segment, axis)?;
    let cut = kernel.cut_sync(solid, &tool);
    kernel.dispose_sync(&tool);
    cut
}

/// 🪛 Cuts both concentric steps privately and returns a closed timber remainder.
pub fn pocket_jig_remainder(
    kernel: &mut Brep,
    timber: &GeometryHandle,
    plan: &PocketJigPlan,
) -> Result<(GeometryHandle, f64), BrepError> {
    let pocket = cut_segment(kernel, timber, plan.main, plan.axis)?;
    let remainder = cut_segment(kernel, &pocket, plan.pilot, plan.axis);
    kernel.dispose_sync(&pocket);
    let remainder = remainder?;
    if let Err(fault) = kernel.validate_gate_sync(&remainder) {
        kernel.dispose_sync(&remainder);
        return Err(BrepError::Operation(format!("invalid stepped pocket boundary {fault:?}")));
    }
    let local = kernel.translate_sync(&remainder, plan.timber[0].map(|coordinate| -coordinate));
    let volume = local.and_then(|local| {
        let volume = kernel.volume_sync(&local);
        kernel.dispose_sync(&local);
        volume
    });
    match volume {
        Ok(volume) => Ok((remainder, volume)),
        Err(fault) => {
            kernel.dispose_sync(&remainder);
            Err(fault)
        }
    }
}
