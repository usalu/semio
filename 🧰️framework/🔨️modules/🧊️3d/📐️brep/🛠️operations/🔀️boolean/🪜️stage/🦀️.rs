//! 🪜️ The boolean as a staged operation. See [`super`].

use super::*;

// #region 🔖️Stage
/// 🔀 A boolean as a staged operation. The fast paths answer in one unit; the general engine runs
/// one [`BooleanJob`] unit per advance plus one finishing unit for its terminal transition.
pub struct BooleanStage {
    pub(super) job: Option<BooleanJob>,
    answered: Option<SolidId>,
    finished: bool,
}

impl BooleanStage {
    /// 🔀 Admits `a op b` against `body` (the fast paths run here).
    pub fn new(body: &mut Body, a: SolidId, b: SolidId, op: BooleanOp, tol: f64, rec: &mut OpRecorder) -> Result<Self, KernelError> {
        Ok(match boolean_job(body, a, b, op, tol, rec)? {
            BooleanAdmission::Answered(solid) => Self { job: None, answered: Some(solid), finished: false },
            BooleanAdmission::Job(job) => Self { job: Some(job), answered: None, finished: false },
        })
    }

    /// 🍃️ Admits the trim of the wrapped sheet `a` by the solid `b` ([`BooleanJob::sheet`]); no fast path applies.
    pub(super) fn sheet(body: &mut Body, a: SolidId, b: SolidId, op: BooleanOp, tol: f64, rec: &mut OpRecorder) -> Result<Self, KernelError> {
        Ok(Self { job: Some(BooleanJob::sheet(body, a, b, op, tol, rec)?), answered: None, finished: false })
    }
}

impl StagedOperation for BooleanStage {
    fn progress(&self) -> StageProgress {
        match &self.job {
            None => StageProgress { done: usize::from(self.finished), total: 1, phase: "boolean", detail: None },
            Some(job) => {
                let progress = job.progress();
                StageProgress { done: progress.units_done + usize::from(self.finished), total: progress.units_total.max(progress.units_done) + 1, phase: progress.phase.tag(), detail: None }
            }
        }
    }

    fn close(&mut self) -> bool {
        self.job.take().is_none()
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        if let Some(solid) = self.answered {
            self.finished = true;
            return Ok(StageStep::Done(StageOutput::Solid(solid)));
        }
        let job = self.job.as_mut().ok_or_else(|| KernelError::Operation("boolean stage already finished".into()))?;
        match job.step_budgeted(body, rec, 1)? {
            BooleanStep::Working(_) => Ok(StageStep::Working),
            BooleanStep::Done(solid) => {
                self.finished = true;
                Ok(StageStep::Done(StageOutput::Solid(solid)))
            }
            BooleanStep::Cancelled(_) => Err(KernelError::Operation("boolean stage was cancelled".into())),
        }
    }
}
// #endregion 🔖️Stage
