//! 📤️ One lent outcome of a job: owns the bytes and closes their publication turn by turn.

use semio_framework_job::{InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeView, OriginalTurnFailure, RetainedCloneProgress, RetainedCloneStep, StepContext};
use semio_framework_job_publication::{JobPublicationKind, RetainedJobPublication};
use semio_framework_value::{OriginalRetirementFailure, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};

/// 📦️ One publication with its source bytes.
pub struct Outbox {
    publication: RetainedJobPublication,
    kind: JobPublicationKind,
    bytes: Vec<u8>,
    delivered: bool,
    abandoned: bool,
}

impl Outbox {
    pub fn new(kind: JobPublicationKind, bytes: Vec<u8>) -> Box<Self> {
        Box::new(Self { publication: RetainedJobPublication::new(), kind, bytes, delivered: false, abandoned: false })
    }

    #[cfg(test)]
    pub(super) fn test_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// 📬️ Whether the outcome has been lent, so that only closing is left.
    pub fn delivered(&self) -> bool {
        self.delivered
    }

    /// 🗑️ Gives up an outcome that was not lent yet; only closing is left.
    pub fn abandon(&mut self) {
        self.abandoned = true;
    }

    /// 🧹️ Whether only closing is left.
    pub fn spent(&self) -> bool {
        self.delivered || self.abandoned
    }

    /// ✍️ Advances one paid unit toward the lent outcome.
    pub fn poll<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        let result = self.publication.advance_from_source(self.kind, &self.bytes, cx)?;
        if result.is_some() {
            self.delivered = true;
        }
        Ok(result)
    }

    pub fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        self.publication.borrow_outcome(descriptor)
    }

    /// 📏️ The next close frontier of `slot`.
    pub fn demands(slot: &Option<Box<Self>>) -> Result<RetirementDemand, ValueError> {
        match slot {
            None => Ok(Default::default()),
            Some(outbox) if outbox.publication.terminal_is_empty() => Ok(RetirementDemand { release_bytes: std::mem::size_of::<Self>() + outbox.bytes.capacity(), depth: 1, ..Default::default() }),
            Some(outbox) => outbox.publication.retirement_demands(),
        }
    }

    /// ♻️ Closes one inner turn of `slot`, or drops its empty box on a paid turn of its own.
    pub fn close(slot: &mut Option<Box<Self>>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = Self::demands(slot)?;
        let Some(outbox) = slot.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }) };
        if !outbox.publication.terminal_is_empty() {
            return semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| outbox.publication.close_step(effect).result.map_err(OriginalRetirementFailure::from));
        }
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            drop(slot.take());
            RetainedWorkOutcome { result: Ok::<_, ValueError>(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() })), work: 1 }
        })
    }

    /// 🚫️ The refusal of an outcome the job never lent.
    pub fn absent() -> ValueError {
        ValueError::literal(ValueRefusalKind::InvariantViolated, "nest job outcome has no staged publication")
    }
}
