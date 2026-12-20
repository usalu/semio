//! 📥️ Appends successive canonical commands to a retained drawing path.

use semio_framework_value::{
    ErasedSnapshotRetirement, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress,
    RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, RetirementPollExit,
    ValueError, paged::{PagedUtf8, PagedUtf8AppendCursor}, retained_clone::retained_clone_grant_admits,
};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::PathSegment;

use super::SvgPathCommandText;

#[derive(Default)]
pub struct SvgPagedPath {
    command: SvgPathCommandText,
    append: PagedUtf8AppendCursor,
}

impl SvgPagedPath {
    /// 📏️ Quotes the next selected command stage before borrowing the pinned destination.
    pub fn next_demand<const N: usize>(&self, destination: &PagedUtf8<N>, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.append.complete || self.append.close_started() {
            return self.close_demand(body);
        }
        match self.command.source() {
            Some(source) => self.append.next_advance_demand(source, destination, body),
            None => Ok(self.command.format_demand().0),
        }
    }

    /// ⛽️ Quotes Work for the same selected command stage as its physical demand.
    pub fn next_work_demand<const N: usize>(&self, destination: &PagedUtf8<N>, body: usize) -> Result<u64, ValueError> {
        if self.append.complete || self.append.close_started() {
            return self.close_work_demand(body);
        }
        match self.command.source() {
            Some(source) => self.append.next_advance_work_demand(source, destination),
            None => Ok(self.command.format_demand().1),
        }
    }

    /// 🎟️ Handles one append stage. The segment may change after the returned step completes.
    ///
    /// Keep the cursor and destination at the same address until completion or paid close.
    pub fn advance<const N: usize>(&mut self, segment: &PathSegment, separated: bool, destination: &mut PagedUtf8<N>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if self.append.complete || self.append.close_started() {
            return self.close_step(body, effect);
        }
        let turn = match self.command.source() {
            Some(source) => self.append.advance_funded(source, destination, body, effect),
            None => self.command.format_step(segment, separated, effect),
        };
        RetainedWorkPoll::Complete(RetainedWorkOutcome {
            work: turn.work,
            result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into),
        })
    }

    /// ♻️ Quotes closure of the pinned command before allowing its storage to be reused.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(RetirementDemand::default()); }
        if !self.append.close_started() {
            return Ok(header(size_of::<bool>() * 2));
        }
        if !self.append.terminal_is_empty() {
            return self.append.next_demand(body);
        }
        Ok(header(if self.command.source().is_some() { size_of::<usize>() } else { size_of::<PagedUtf8AppendCursor>() }))
    }

    /// 🔋️ Quotes the selected retirement or resident scratch reset Work.
    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if self.terminal_is_empty() { return Ok(0); }
        if self.append.close_started() && !self.append.terminal_is_empty() {
            return self.append.next_computational_work(body);
        }
        Ok(1)
    }

    /// 🧾️ Retires a pending command even when the path's destination will never be published.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if self.terminal_is_empty() {
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Complete(Default::default())) });
        }
        if self.append.close_started() && !self.append.terminal_is_empty() {
            return self.append.close_step(body, effect).map(|step| RetainedCloneStep::Progress(step.progress()));
        }
        if self.append.terminal_is_empty() && self.command.source().is_some() {
            let turn = self.command.clear_step(effect);
            return RetainedWorkPoll::Complete(RetainedWorkOutcome {
                work: turn.work,
                result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into),
            });
        }
        let result = (|| {
            let demand = self.close_demand(body)?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let report = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            if self.append.close_started() {
                self.append = PagedUtf8AppendCursor::default();
                Ok(RetainedCloneStep::Complete(report))
            } else {
                self.append.begin_close();
                Ok(RetainedCloneStep::Progress(report))
            }
        })();
        RetirementPollExit::settle(effect, result)
    }

    /// 🕊️ Reports when no live readers or pending append allocations remain.
    pub fn terminal_is_empty(&self) -> bool {
        self.command.source().is_none() && !self.append.close_started()
    }
}

fn header(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}
