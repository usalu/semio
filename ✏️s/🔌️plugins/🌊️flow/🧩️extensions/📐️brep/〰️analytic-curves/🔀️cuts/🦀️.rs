//! 🔀️ Booleans, compound cut, section and split in the retained job. A certified construction is only the faster road:
//! whatever its planner refuses runs the direct operator's kernel operation, which alone may refuse.

use neural_engine::{Dictionary, EvalError, Value};
use semio_framework_3d_brep_engine::{Brep, BrepOperation, CertifiedBooleanResult, GeometryHandle};
use semio_s_spatial_kernel_semio_session::{geometry_list, read_geometry, read_geometry_list, read_xyz};

use super::*;

/// 🧭️ The plan of one operator of this family.
pub(super) fn plan(kind: GeometryOperation, session: &Session, input: &Dictionary) -> GeometryOutput {
    certified(kind, session, input).unwrap_or_else(|_| GeometryOutput::Kernel(Default::default()))
}

fn certified(kind: GeometryOperation, session: &Session, input: &Dictionary) -> Result<GeometryOutput, ValueError> {
    let plane = || Ok::<_, ValueError>((geometry_handle(input, "solid")?, point(input, "planeOrigin")?, point(input, "planeNormal")?));
    Ok(match kind {
        GeometryOperation::CompoundCut => GeometryOutput::CompoundCut(CompoundCutDraft::new(session, input)?),
        GeometryOperation::Split => {
            let (source, origin, normal) = plane()?;
            GeometryOutput::SolidPair(Box::new(session.plan_plane_split(source, origin, normal)?))
        }
        GeometryOperation::Section => {
            let (source, origin, normal) = plane()?;
            if session.with_original_geometry_query(|kernel| kernel.original_section_is_empty(source, origin, normal))? {
                return Ok(GeometryOutput::Empty("faces"));
            }
            match session.plan_section(source, origin, normal)? {
                SectionPlan::Box(draft) => GeometryOutput::Section(draft),
                SectionPlan::Conic(face) => GeometryOutput::Face(face, ConicFaceOutput::Section),
                SectionPlan::Polygon(face, polygon) => GeometryOutput::PolygonFace(face, FaceOutput::Section(polygon)),
                SectionPlan::Regions(faces) => GeometryOutput::SectionFaces(Box::new(faces)),
            }
        }
        _ => {
            let operation = match kind {
                GeometryOperation::Fuse => BooleanOperation::Unite,
                GeometryOperation::Cut => BooleanOperation::Cut,
                _ => BooleanOperation::Intersect,
            };
            if !["a", "b"].into_iter().all(|channel| single_solid(input, channel)) {
                return Ok(GeometryOutput::Kernel(Default::default()));
            }
            GeometryOutput::Boolean { first: session.capture_boolean_operand(geometry_handle(input, "a")?)?, operation }
        }
    })
}

/// 🔀️ The certified boolean of two captured operands, else the kernel run.
pub(super) fn boolean(session: &Session, a: &str, b: &str, first: &BooleanOperand, operation: BooleanOperation) -> GeometryOutput {
    match session.plan_certified_boolean(a, b, first, operation) {
        Ok(CertifiedBooleanResult::Solid(solid)) => GeometryOutput::Solid(solid, "solid"),
        Ok(CertifiedBooleanResult::Group(shapes)) => GeometryOutput::SolidPattern(shapes),
        Err(_) => GeometryOutput::Kernel(Default::default()),
    }
}

/// 🍃️ Whether the operand of `channel` is one solid, the only shape the certified boolean reads.
fn single_solid(input: &Dictionary, channel: &str) -> bool {
    input.get(channel).and_then(Value::as_dictionary).and_then(|value| value.get("kind")).and_then(Value::as_atom).and_then(Atom::as_str).is_none_or(|kind| kind == "solid")
}

/// 🧭️ The request the direct operator of this family makes; `None` for every other operator.
pub(super) fn operation(kind: GeometryOperation, input: &Dictionary) -> Result<Option<BrepOperation>, EvalError> {
    let operands = || Ok::<_, EvalError>((read_geometry(input, "a")?, read_geometry(input, "b")?));
    let plane = || Ok::<_, EvalError>((read_geometry(input, "solid")?, read_xyz(input, "planeOrigin")?, read_xyz(input, "planeNormal")?));
    Ok(Some(match kind {
        GeometryOperation::Fuse => operands().map(|(a, b)| BrepOperation::Fuse { a, b })?,
        GeometryOperation::Cut => operands().map(|(a, b)| BrepOperation::Cut { a, b })?,
        GeometryOperation::Intersect => operands().map(|(a, b)| BrepOperation::Intersect { a, b })?,
        GeometryOperation::CompoundCut => BrepOperation::CompoundCut { target: read_geometry(input, "target")?, tools: read_geometry_list(input, "tools")? },
        GeometryOperation::Split => plane().map(|(solid, plane_origin, plane_normal)| BrepOperation::Split { solid, plane_origin, plane_normal })?,
        GeometryOperation::Section => plane().map(|(solid, plane_origin, plane_normal)| BrepOperation::Section { solid, plane_origin, plane_normal })?,
        _ => return Ok(None),
    }))
}

/// 📤️ The direct section operator's output: every face of the plane, none when it misses.
pub(super) fn section_output(kernel: &Brep, handles: &[GeometryHandle]) -> Result<Dictionary, EvalError> {
    Ok(Dictionary::new().insert("faces", Value::Dictionary(geometry_list(kernel, handles.to_vec())?)))
}
