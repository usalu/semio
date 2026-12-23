//! 🔄️ Stepped plans behind the transform and pattern operators. Keys: Translate, Rotate, RotateAbout, Scale, Mirror, Copy, LinearPattern, CircularPattern, GridPattern.

use neural_engine::{Dictionary, EvalError};
use semio_framework_3d_brep_engine::{Brep, BrepOperation, BrepOperationAdmission, BrepOperationJob, BrepOperationStep, GeometryHandle};
use semio_framework_value::DslValue;
use semio_s_spatial_kernel_semio_session::{map_kernel_error, read_channel_number, read_geometry, read_xyz};

use super::super::booleans_and_transforms::read_pattern_count;
use super::super::staged::{object, Ledger, Plan, Stages};

/// 🗺️ The stepped plan of `operation`; without one it runs as one announced kernel call.
pub(super) fn plan(operation: &str) -> Option<Plan> {
    match operation {
        "LinearPattern" => Some(linear as Plan),
        "CircularPattern" => Some(circular as Plan),
        "GridPattern" => Some(grid as Plan),
        _ => None,
    }
}

/// 🔂️ The engine's own pattern job, advanced by one instance per step.
struct Pattern {
    copies: usize,
    operation: Option<BrepOperation>,
    job: Option<BrepOperationJob>,
}

impl Pattern {
    fn staged(instances: usize, operation: BrepOperation) -> Box<dyn Stages> {
        Box::new(Self { copies: instances.saturating_sub(1), operation: Some(operation), job: None })
    }

    fn answer(&mut self, kernel: &Brep, ledger: &mut Ledger, handles: Vec<GeometryHandle>) -> Result<Option<DslValue>, EvalError> {
        self.copies = 0;
        let handle = handles.into_iter().next().ok_or_else(|| EvalError::InvalidInput("operation produced no result".into()))?;
        Ok(Some(object([("compound", ledger.publish(kernel, handle)?)])))
    }
}

impl Stages for Pattern {
    fn step(&mut self, kernel: &mut Brep, ledger: &mut Ledger) -> Result<Option<DslValue>, EvalError> {
        let finished = || EvalError::InvalidInput("the computation already finished".into());
        let Some(job) = self.job.as_mut() else {
            let operation = self.operation.take().ok_or_else(finished)?;
            return match kernel.operation_job_sync(operation).map_err(|error| map_kernel_error(&error))? {
                BrepOperationAdmission::Answered(handles) => self.answer(kernel, ledger, handles),
                BrepOperationAdmission::Job(job) => {
                    self.job = Some(job);
                    Ok(None)
                }
            };
        };
        let before = job.folded();
        loop {
            match kernel.step_operation_job_sync(job, 1).map_err(|error| map_kernel_error(&error))? {
                BrepOperationStep::Working(_) if job.folded() == before => {}
                BrepOperationStep::Working(_) => return Ok(None),
                BrepOperationStep::Ready(handles) => return self.answer(kernel, ledger, handles),
                BrepOperationStep::Cancelled(_) => return Err(finished()),
            }
        }
    }

    fn remaining(&self) -> usize {
        self.copies.saturating_sub(self.job.as_ref().map_or(0, BrepOperationJob::folded)).max(1)
    }
}

fn linear(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let shape = read_geometry(input, "geometry")?;
    let direction = read_xyz(input, "direction")?;
    let spacing = read_channel_number(input, "spacing")?;
    let count = read_pattern_count(input, "count")?;
    Ok(Pattern::staged(count, BrepOperation::LinearPattern { shape, direction, spacing, count }))
}

fn circular(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let shape = read_geometry(input, "geometry")?;
    let axis = read_xyz(input, "axis")?;
    let count = read_pattern_count(input, "count")?;
    Ok(Pattern::staged(count, BrepOperation::CircularPattern { shape, axis, count }))
}

fn grid(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let shape = read_geometry(input, "geometry")?;
    let dir_x = read_xyz(input, "dirX")?;
    let dir_y = read_xyz(input, "dirY")?;
    let spacing_x = read_channel_number(input, "spacingX")?;
    let spacing_y = read_channel_number(input, "spacingY")?;
    let count_x = read_pattern_count(input, "countX")?;
    let count_y = read_pattern_count(input, "countY")?;
    Ok(Pattern::staged(count_x.saturating_mul(count_y), BrepOperation::GridPattern { shape, dir_x, dir_y, spacing_x, spacing_y, count_x, count_y }))
}
