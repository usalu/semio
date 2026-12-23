//! 🕳️ The hole operators: simple, counterbored and countersunk holes at points of a face, run as the kernel's resumable
//! operation so that every unit reports progress and can be cancelled.

use crate::staged::{noticed, object, Ledger, Stages};
use flow::authoring::read_number;
use neural_engine::{Dictionary, EvalError};
use semio_framework_3d_brep_engine::{Brep, BrepOperation, BrepStagedOperation, BrepStagedStep, GeometryHandle, HoleHead};
use semio_framework_value::DslValue;
use semio_s_spatial_kernel_semio_session::{map_kernel_error, read_geometry, read_point_list, read_xyz};

/// 🔩️ One request and, once admitted, its kernel operation.
struct Drilling {
    shape: GeometryHandle,
    face: GeometryHandle,
    points: Vec<[f64; 3]>,
    direction: [f64; 3],
    diameter: f64,
    depth: f64,
    tip_angle: f64,
    head: HoleHead,
    job: Option<BrepStagedOperation>,
}

impl Stages for Drilling {
    fn step(&mut self, kernel: &mut Brep, ledger: &mut Ledger) -> Result<Option<DslValue>, EvalError> {
        if self.job.is_none() {
            if self.points.is_empty() {
                let rows = kernel.face_table_sync(&self.face, 1e-4).map_err(|error| map_kernel_error(&error))?;
                let [row] = rows.as_slice() else { return Err(EvalError::InvalidInput("the face input must be exactly one face / der Flächeneingang muss genau eine Fläche sein".into())) };
                self.points.push(row.centroid);
            }
            let operation = BrepOperation::Holes { shape: self.shape.clone(), face: self.face.clone(), points: self.points.clone(), direction: self.direction, diameter: self.diameter, depth: self.depth, tip_angle: self.tip_angle, head: self.head };
            self.job = Some(kernel.staged_operation_sync(operation).map_err(|error| map_kernel_error(&error))?);
            return Ok(None);
        }
        let job = self.job.as_mut().ok_or_else(|| EvalError::InvalidInput("the computation already finished".into()))?;
        match kernel.step_staged_operation_sync(job, usize::MAX).map_err(|error| map_kernel_error(&error))? {
            BrepStagedStep::Working(_) => Ok(None),
            BrepStagedStep::Ready(handles) => {
                let handle = handles.into_iter().next().ok_or_else(|| EvalError::InvalidInput("the operation produced no result / die Operation ergab kein Ergebnis".into()))?;
                let solid = ledger.publish(kernel, handle)?;
                Ok(Some(noticed(object([("solid", solid)]), job.notices())))
            }
        }
    }
}

fn drilling(input: &Dictionary, head: HoleHead) -> Result<Box<dyn Stages>, EvalError> {
    Ok(Box::new(Drilling {
        shape: read_geometry(input, "geometry")?,
        face: read_geometry(input, "face")?,
        points: read_point_list(input, "points")?,
        direction: read_xyz(input, "direction")?,
        diameter: read_number(input, "diameter")?,
        depth: read_number(input, "depth")?,
        tip_angle: read_number(input, "tipAngle")?,
        head,
        job: None,
    }))
}

/// 🕳️ A plain hole, through when the depth is zero.
pub fn simple(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    drilling(input, HoleHead::Plain)
}

/// 🔩️ A hole with a wider cylindrical seat.
pub fn counterbore(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    drilling(input, HoleHead::Counterbore { diameter: read_number(input, "headDiameter")?, depth: read_number(input, "headDepth")? })
}

/// 🔻️ A hole with a conical seat.
pub fn countersink(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    drilling(input, HoleHead::Countersink { diameter: read_number(input, "headDiameter")?, angle: read_number(input, "headAngle")? })
}
