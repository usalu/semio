//! ✂️ Streams one canonical Clipboard row directly from its retained document projection.
use semio_framework_job::{OriginalTurnFailure, StepContext, close_original_effect_step, receive_original_retained_work};
use semio_framework_pack_json::{ArtifactCanonicalJsonTree, ArtifactCanonicalJsonTreeCursor, retained_alias, retained_alias_demand};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneRef, RetainedCloneStep, RetainedOwnedProjection};

type RowRef<'a> = RetainedCloneRef<'a, dyn ArtifactCanonicalJsonTree>;

#[derive(Default)]
pub struct BorrowedRowEncoder {
    projection: Option<RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>>,
    cursor: Option<ArtifactCanonicalJsonTreeCursor>,
}

#[derive(Default)]
pub struct RowStep {
    pub written: usize,
    pub done: bool,
}

impl BorrowedRowEncoder {
    /// 📏 Quotes the immutable alias for one original row.
    pub fn bind_demand(row: RowRef<'_>) -> Result<RetirementDemand, ValueError> {
        retained_alias_demand(row)
    }

    /// 🪪 Binds an original document row without copying any of its owned content.
    pub fn bind(&mut self, row: RowRef<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.is_empty() {
            return Err(ValueError::invariant("Clipboard row encoder is already bound").into());
        }
        if cx.should_yield() || cx.is_cancelled() {
            return Ok(false);
        }
        cx.set_stage("clipboard.encode.bind-row");
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
            let Some((projection, receipt)) = retained_alias(row, effect)? else {
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()));
            };
            self.projection = Some(projection);
            Ok(RetainedCloneStep::Complete(receipt))
        })? else { return Ok(false) };
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
        Ok(self.projection.is_some())
    }

    /// 🧾 Quotes the next traversal step after the row has been bound.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(cursor) = &self.cursor {
            return cursor.next_demand();
        }
        Ok(if self.projection.is_some() {
            ArtifactCanonicalJsonTreeCursor::constructor_demand()
        } else {
            RetirementDemand::default()
        })
    }

    /// 🧵 Writes only the bytes allowed by this turn into the caller's scratch buffer.
    pub fn advance(&mut self, output: &mut [u8], cx: &mut StepContext<'_>) -> Result<RowStep, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() {
            return Ok(RowStep::default());
        }
        cx.set_stage("clipboard.encode.row");
        let grant = cx.retained_grant();
        let mut written = 0;
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
            if let Some(cursor) = &mut self.cursor {
                let step = cursor.advance(output, effect)?;
                written = step.written_bytes;
                return Ok(step.ownership);
            }
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, ArtifactCanonicalJsonTreeCursor::constructor_demand())
                || !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()));
            }
            let projection = self.projection.take().ok_or_else(|| ValueError::invariant("Clipboard row projection is absent"))?;
            match ArtifactCanonicalJsonTreeCursor::admit(projection, grant) {
                Ok((cursor, receipt)) => {
                    self.cursor = Some(cursor);
                    Ok(RetainedCloneStep::Progress(receipt))
                }
                Err((error, projection)) => {
                    self.projection = Some(projection);
                    Err(error)
                }
            }
        })? else { return Ok(RowStep::default()) };
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
        let done = self.cursor.as_ref().is_some_and(ArtifactCanonicalJsonTreeCursor::is_complete);
        if done {
            self.cursor = None;
        }
        Ok(RowStep { written, done })
    }

    /// ♻️ Quotes closure of either the acquired alias or the remaining traversal.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(cursor) = &self.cursor {
            return cursor.next_demand();
        }
        self.projection.as_ref().map_or_else(|| Ok(RetirementDemand::default()), |row| row.next_close_demand(body))
    }

    /// 🛑 Switches any active traversal to paid retirement.
    pub fn begin_close(&mut self) {
        if let Some(cursor) = &mut self.cursor { cursor.begin_close(); }
    }

    /// 🧹 Releases each partial traversal page before releasing the row alias.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(cursor) = &mut self.cursor {
            cursor.begin_close();
            close_original_effect_step(cx, cursor.next_demand()?, |effect| {
                let result = cursor.close_step(effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            })?;
            if cursor.terminal_is_empty() {
                self.cursor = None;
            }
        } else if let Some(projection) = &mut self.projection {
            let body = cx.retained_grant().maximum_copy_bytes;
            close_original_effect_step(cx, projection.next_close_demand(body)?, |effect| projection.close_step(body, effect))?;
            if projection.terminal_is_empty() {
                self.projection = None;
            }
        }
        Ok(self.is_empty())
    }

    /// 🪹 Reports whether this owner holds no live row alias or traversal.
    pub fn is_empty(&self) -> bool {
        self.projection.is_none() && self.cursor.is_none()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
