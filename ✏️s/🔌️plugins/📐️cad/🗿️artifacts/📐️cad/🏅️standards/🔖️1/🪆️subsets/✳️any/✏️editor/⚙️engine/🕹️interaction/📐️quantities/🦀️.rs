//! 📐️ The exact measures of one object, as a selection record carries them: the same kernel and closed forms the
//! measure tools commit with. A measure that cannot be computed exactly is left out.
//! @see [`super::measures`]

use super::scene::{add, cross, norm, operand_kind, sub, unit, CommitScene, OperandKind, Point};
use super::wires::{run_length, sampled};
use semio_framework_3d_brep_engine::{enclosed_area, Brep, BrepKernel};

/// 🧭️ The unit normal of a closed flat curve, right-handed with its drawing direction, or of a plane, out of its face.
pub fn outline_normal(scene: &CommitScene, id: &str) -> Option<Point> {
    match operand_kind(scene.object(id)?) {
        OperandKind::Curve => {
            let run = scene.curve_run(id)?;
            enclosed_area(&run)?;
            let points = sampled(&run);
            unit(points.windows(2).fold([0.0; 3], |sum, pair| add(sum, cross(sub(pair[0], points[0]), sub(pair[1], points[0])))))
        }
        OperandKind::Surface => scene.plane_corners(id).and_then(|[a, b, _, d]| unit(cross(sub(b, a), sub(d, a)))),
        OperandKind::Solid => None,
    }
}

/// 📐️ `length` of a curve, `area` of a closed planar curve or a plane, `volume` of a solid as the kernel
/// measures it. Mesh-only objects and sheets the kernel holds no exact face for have none.
pub fn exact_measures(scene: &CommitScene, id: &str) -> Vec<(&'static str, f64)> {
    let Some(object) = scene.object(id) else { return Vec::new() };
    let mut measures = Vec::new();
    match operand_kind(object) {
        OperandKind::Curve => {
            if let Some(run) = scene.curve_run(id) {
                measures.push(("length", run_length(&run)));
                measures.extend(enclosed_area(&run).map(|area| ("area", area)));
            }
        }
        OperandKind::Surface => measures.extend(scene.plane_corners(id).map(|[a, b, _, d]| ("area", norm(cross(sub(b, a), sub(d, a)))))),
        OperandKind::Solid => {
            if object.mesh_url.is_none() {
                let mut kernel = Brep::new();
                let solid = scene.solid_operands(&mut kernel, &[id.to_string()]).ok().and_then(|operands| operands.into_iter().next());
                measures.extend(solid.and_then(|solid| kernel.volume(&solid).ok()).map(|volume| ("volume", volume)));
            }
        }
    }
    measures
}

/// 🟫️ The surface area of a solid as the kernel measures it; mesh-only objects have none.
pub fn surface_area(scene: &CommitScene, id: &str) -> Option<f64> {
    let object = scene.object(id).filter(|object| operand_kind(object) == OperandKind::Solid && object.mesh_url.is_none())?;
    let mut kernel = Brep::new();
    let solid = scene.solid_operands(&mut kernel, std::slice::from_ref(&object.id)).ok()?.into_iter().next()?;
    kernel.area(&solid).ok()
}
