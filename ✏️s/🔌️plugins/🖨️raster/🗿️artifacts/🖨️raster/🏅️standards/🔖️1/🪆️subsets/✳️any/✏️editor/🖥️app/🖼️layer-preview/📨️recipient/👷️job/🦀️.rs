//! 👷️ Original bounded job for one visible Raster thumbnail request.
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::reactor::jobs::{BoundedJob, BoundedJobFactory, IoRunControl, JobStep, SqliteSnapshotControl};

/// 🏷️ Registered host job kind for the mounted visible-row recipient.
pub const KIND: &str = "s.raster.visible-thumbnail";

struct VisibleThumbnailJob { slot: u8, job: u64, input: Option<Vec<u8>>, drained: bool, acknowledged: bool }

impl BoundedJob for VisibleThumbnailJob {
    fn step(&mut self, _original: &mut IoRunControl<'_, '_>, _snapshot: &mut SqliteSnapshotControl<'_>, cx: &mut StepContext<'_>) -> Result<JobStep, OriginalTurnFailure> {
        super::job_step(self.slot, self.job, cx)
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.drained {
            if !super::job_is_closed(self.slot, self.job) {
                super::job_close_step(self.slot, self.job, cx)?;
                return Ok(false);
            }
            let demand = RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?;
            cx.consume_fuel(1);
            self.drained = true;
            return Ok(false);
        }
        if let Some(input) = self.input.as_ref() {
            let demand = RetirementDemand { release_bytes: input.capacity(), depth: 1, ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, released_bytes: input.capacity(), ..Default::default() })?;
            cx.consume_fuel(1);
            self.input = None;
            return Ok(false);
        }
        if !self.acknowledged {
            let demand = RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?;
            cx.consume_fuel(1);
            super::job_release_ack(self.slot, self.job);
            self.acknowledged = true;
            return Ok(false);
        }
        Ok(true)
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let release = self.input.as_ref().map_or(0, Vec::capacity);
        if !self.drained {
            if super::job_is_closed(self.slot, self.job) { return Ok(RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() }); }
            return super::job_retirement_demand(self.slot, self.job, body);
        }
        Ok(RetirementDemand { copy_bytes: usize::from(self.input.is_none() && !self.acknowledged), release_bytes: release, depth: 1, ..Default::default() })
    }

    fn cancel(&mut self) { super::job_cancel(self.slot, self.job); }
    fn checkpoint(&self) -> Option<Vec<u8>> { None }
    fn replay_input(&self) -> Option<&[u8]> { self.input.as_deref() }
    fn terminal_drop_is_shallow(&self) -> bool { self.drained && self.input.is_none() && self.acknowledged }
}

fn decode(job: u64, input: &[u8]) -> Option<u8> {
    if input.len() != 9 || u64::from_le_bytes(input[1..9].try_into().ok()?) != job { return None; }
    Some(input[0])
}

fn demands(_job: u64, input: &Option<Vec<u8>>, restored: &Option<Vec<u8>>, _cx: &StepContext<'_>) -> Result<RetainedCloneGrant, ValueError> {
    semio_plugin::reactor::jobs::original_job_admission_demands::<VisibleThumbnailJob>(input, restored)
}

fn admit(job: u64, input: &mut Option<Vec<u8>>, restored: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<Option<Box<dyn BoundedJob>>, ValueError> {
    let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue, "raster.visible-thumbnail.input");
    if restored.is_some() { return Err(invalid()); }
    let slot = decode(job, input.as_deref().ok_or_else(invalid)?).ok_or_else(invalid)?;
    if !super::job_matches(slot, job) { return Err(invalid()); }
    semio_plugin::reactor::jobs::admit_original_job(input, restored, cx, move |input, _| VisibleThumbnailJob { slot, job, input: Some(input), drained: false, acknowledged: false })
}

/// 🏭️ Registers the original host job factory before the recipient spawns work.
pub fn initialize() -> bool {
    thread_local! { static REGISTERED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    REGISTERED.with(|registered| {
        if registered.get() { return true; }
        let installed = semio_plugin::reactor::jobs::register_bounded_job_kind(KIND, BoundedJobFactory { admit, demands });
        registered.set(installed);
        installed
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
