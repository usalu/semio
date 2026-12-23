//! 🔀️ Cancellable, bounded-slice planar boolean over placed operands. See [`super`].

use super::*;
use super::affine_path_geometry::include_segments;
use semio_framework_2d::booleans::paths::{PathBooleanInput, PathBooleanJob, PathBooleanOperand};
use semio_framework_2d::booleans::BooleanOperation;
use semio_framework_2d::{DrawingError, PathSegment};
use semio_framework_value::{work::RetainedWorkLedger, RetainedCloneGrant};

const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 22, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 25, maximum_release_bytes: 1 << 26, maximum_depth: 256 };

/// 📏️ Most operands one boolean job accepts.
pub(super) const MAX_OPERANDS: usize = 1024;

/// 🔢️ The largest coordinate an operand reaches after its transform, scaling the boolean's numeric epsilon.
fn magnitude(operand: &PathBooleanOperand) -> f64 {
    let mut bounds = [0.0; 4];
    include_segments(&mut bounds, &operand.segments, Affine2D(operand.transform));
    bounds.into_iter().fold(0.0, |largest, value| largest.max(value.abs()))
}

/// 📶️ Progress of one [`DrawingBoolean`] slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingBooleanProgress {
    pub phase: &'static str,
    pub work: u64,
    pub done: bool,
}

/// ⏱️ A boolean that advances in bounded slices without holding the drawing kernel; dropping it releases it.
pub struct DrawingBoolean {
    job: Option<PathBooleanJob>,
    wallet: semio_framework_value::AuthoringWallet,
}

impl DrawingBoolean {
    pub(super) fn new(operands: Vec<PathBooleanOperand>, operation: &str) -> Result<Self, DrawingError> {
        let operation = BooleanOperation::parse(operation).map_err(|error| DrawingError::InvalidInput(error.to_string()))?;
        if operands.is_empty() || operands.len() > MAX_OPERANDS {
            return Err(DrawingError::InvalidInput("Boolean needs one to 1024 operands".into()));
        }
        let magnitude = operands.iter().map(magnitude).fold(0.0f64, f64::max);
        let job = PathBooleanJob::new(PathBooleanInput { operation, operands, epsilon: 1e-8f64.max(magnitude * f64::EPSILON * 32.0), max_edges: 65536, max_parameters: 262144, max_atomic_edges: 65536, max_segments: 65536, max_work: 100000000 });
        Ok(Self { job: Some(job), wallet: semio_framework_value::AuthoringWallet::new(STOCK, 1 << 48) })
    }

    /// 👣️ Runs one slice of at most `budget` work units.
    pub fn advance(&mut self, budget: usize) -> Result<DrawingBooleanProgress, DrawingError> {
        let Self { job, wallet } = self;
        let job = job.as_mut().ok_or_else(|| DrawingError::Operation("Boolean was released".into()))?;
        let advanced = wallet.run_settled(STOCK, 1 << 24, |effect| {
            let result = job.advance(budget, &mut RetainedWorkLedger::new(STOCK), effect);
            semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let advanced = advanced.map_err(|error| DrawingError::Operation(error.to_string()))?.ok_or_else(|| DrawingError::Operation("Boolean work was not admitted".into()))?.0;
        let progress = advanced.result.map_err(|error| DrawingError::Operation(error.to_string()))?;
        if !progress.done && job.last_turn_work() == 0 {
            return Err(DrawingError::Operation("Boolean made no progress under its ledger".into()));
        }
        Ok(DrawingBooleanProgress { phase: progress.phase.as_str(), work: progress.work, done: progress.done })
    }

    /// 🛑️ Cancels the boolean; later slices and results are refused.
    pub fn cancel(&mut self) {
        if let Some(job) = &mut self.job {
            job.cancel();
        }
    }

    /// 🎁️ The finished outline in the operands' coordinates.
    pub fn segments(&self) -> Result<&[PathSegment], DrawingError> {
        self.job.as_ref().ok_or_else(|| DrawingError::Operation("Boolean was released".into()))?.result().map_err(|error| DrawingError::Operation(error.to_string()))
    }

    fn release(&mut self) -> Result<(), DrawingError> {
        let Some(job) = self.job.take() else { return Ok(()) };
        let (mut retired, _) = job.into_retirement();
        let wallet = &mut self.wallet;
        fn refused<E>(_: E) -> DrawingError {
            DrawingError::Operation("Boolean retirement refused its physical grant".into())
        }
        let drained = (|| -> Result<(), DrawingError> {
            while !retired.terminal_is_empty() {
                let mut body = 0;
                let mut quoted = None;
                for _ in 0..8 {
                    let demand = retired.next_demand(body).map_err(refused)?;
                    if demand.copy_bytes <= body {
                        quoted = Some(demand);
                        break;
                    }
                    body = demand.copy_bytes;
                }
                let Some(demand) = quoted else {
                    return Err(DrawingError::Operation("Boolean retirement quote did not settle".into()));
                };
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: body, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                let step = wallet.run_settled(grant, 1 << 24, |effect| retired.close_step(body, effect)).map_err(refused)?.ok_or_else(|| DrawingError::Operation("Boolean retirement work was not admitted".into()))?.0;
                let work = step.work;
                let step = step.result.map_err(refused)?;
                wallet.post(step.progress()).map_err(refused)?;
                if work == 0 {
                    return Err(DrawingError::Operation("Boolean retirement made no progress".into()));
                }
            }
            Ok(())
        })();
        if !retired.terminal_is_empty() {
            std::mem::forget(retired);
        }
        drained
    }
}

impl Drop for DrawingBoolean {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

/// 🎯️ Drives a boolean to completion and drains its physical owners.
pub(super) fn boolean_operands(operands: Vec<PathBooleanOperand>, operation: &str) -> Result<Vec<PathSegment>, DrawingError> {
    let mut boolean = DrawingBoolean::new(operands, operation)?;
    while !boolean.advance(4096)?.done {}
    let output = boolean.segments()?.to_vec();
    boolean.release()?;
    Ok(output)
}
