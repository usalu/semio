//! 📦️ A borrowed typed original remains coupled to its measured Pack producer and SPR operation frame.
use super::BorrowedBinaryOperationCursor;
use semio_framework_dsl_record::{BorrowedRecordSpec, native_encoding::FieldProjectionSource};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};
use semio_os_pack::record::BorrowedProjectedPackCursor;

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn work(effect: &mut RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
    if effect.performed(1)? { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "original projected SPR operation exceeded its work")) }
}

/// ✍️ One funded turn reports final bytes only; measured and staged producer bytes remain private.
#[derive(Default)]
pub struct BorrowedProjectedOperationStep { pub written: usize, pub complete: bool, pub progress: RetainedCloneProgress }

/// 🧵️ Holds one immutable original projection, its two-pass Pack producer and one ordered SPR frame.
/// Each turn reborrows the original source and supplies the same complete committed frontier.
/// The enclosing owner must retain the actual source and validate its current frontier, and must
/// retain any output already delivered on failure.
pub struct BorrowedProjectedOperation<F: Copy + Eq> {
    identity: usize,
    frontier: F,
    spec: BorrowedRecordSpec,
    pack: BorrowedProjectedPackCursor,
    frame: Option<BorrowedBinaryOperationCursor<F>>,
    pending: [u8; 64],
    start: usize,
    end: usize,
    measured: usize,
    phase: u8,
    failed: bool,
    closing: bool,
    closed: bool,
}

impl<F: Copy + Eq> BorrowedProjectedOperation<F> {
    pub fn new(source: &dyn FieldProjectionSource, frontier: F, spec: BorrowedRecordSpec) -> Self {
        Self { identity: source.projection_identity(), frontier, spec, pack: BorrowedProjectedPackCursor::default(), frame: None, pending: [0; 64], start: 0, end: 0, measured: 0, phase: 0, failed: false, closing: false, closed: false }
    }

    pub fn measured_bytes(&self) -> usize { self.measured }
    pub fn is_complete(&self) -> bool { self.phase == 4 && !self.failed && !self.closing }
    pub fn terminal_is_empty(&self) -> bool { self.closed }

    /// 📏️ Quotes the next Pack reservation or frame copy without funding a second operation.
    pub fn advance_demands(&self) -> Result<RetirementDemand, ValueError> {
        match self.phase {
            0 | 3 if self.phase == 0 || (self.start == self.end && !self.pack.is_complete()) => Ok(RetirementDemand { copy_bytes: self.pack.next_minimum_copy_bytes(), capacity_bytes: self.pack.next_capacity_byte_demand()?, depth: self.pack.next_advance_depth_demand()?, ..Default::default() }),
            1 => self.pack.retirement_demands(),
            2 | 3 => Ok(RetirementDemand { copy_bytes: 64, depth: 1, ..Default::default() }),
            _ => Ok(Default::default()),
        }
    }

    /// ✍️ Measures, retires, and replays the same typed original; only the private Pack output reaches the frame.
    pub fn advance(&mut self, source: &dyn FieldProjectionSource, frontier: F, output: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<BorrowedProjectedOperationStep, ValueError> {
        if self.closing || self.closed || self.failed { return Err(invalid("original projected SPR operation is not active")); }
        if frontier != self.frontier || source.projection_identity() != self.identity { self.failed = true; return Err(invalid("original projected SPR operation source or frontier changed")); }
        if self.is_complete() { return Ok(BorrowedProjectedOperationStep { complete: true, ..Default::default() }); }
        let result = self.advance_active(source, output, effect);
        if result.is_err() { self.failed = true; }
        result
    }

    fn advance_active(&mut self, source: &dyn FieldProjectionSource, output: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<BorrowedProjectedOperationStep, ValueError> {
        match self.phase {
            0 => {
                let step = self.pack.advance(source, self.spec, &mut self.pending, effect).map_err(|failure| failure.reason)?;
                self.measured = self.measured.checked_add(step.written_bytes).ok_or_else(|| invalid("projected SPR operation length overflows").with_retained_progress(step.progress))?;
                if step.complete { self.phase = 1; }
                Ok(BorrowedProjectedOperationStep { progress: step.progress, ..Default::default() })
            }
            1 => {
                let step = self.pack.close(effect).map_err(|failure| failure.reason)?;
                if step.complete { self.pack = BorrowedProjectedPackCursor::default(); self.phase = 2; }
                Ok(BorrowedProjectedOperationStep { progress: step.progress, ..Default::default() })
            }
            2 => {
                if effect.grant().maximum_items == 0 { return Ok(Default::default()); }
                work(effect)?;
                self.frame = Some(BorrowedBinaryOperationCursor::new(source, self.frontier, self.measured).map_err(|_| invalid("projected SPR operation length cannot be framed"))?);
                self.phase = 3;
                Ok(BorrowedProjectedOperationStep { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() }, ..Default::default() })
            }
            3 if self.start == self.end && !self.pack.is_complete() => {
                let step = self.pack.advance(source, self.spec, &mut self.pending, effect).map_err(|failure| failure.reason)?;
                let offset = self.frame.as_ref().ok_or_else(|| invalid("projected SPR operation lost its frame"))?.payload_offset();
                if step.written_bytes > self.measured.saturating_sub(offset) { return Err(invalid("projected SPR operation exceeded its measured length").with_retained_progress(step.progress)); }
                self.start = 0;
                self.end = step.written_bytes;
                Ok(BorrowedProjectedOperationStep { progress: step.progress, ..Default::default() })
            }
            3 => {
                if output.is_empty() || effect.grant().maximum_items == 0 { return Ok(Default::default()); }
                work(effect)?;
                let frame = self.frame.as_mut().ok_or_else(|| invalid("projected SPR operation lost its frame"))?;
                let step = frame.advance(source, self.frontier, frame.payload_offset(), &self.pending[self.start..self.end], output, effect.grant())?;
                self.start += step.consumed;
                if self.start == self.end && self.pack.is_complete() {
                    if step.complete { self.phase = 4; }
                    else if step.written == 0 && effect.grant().maximum_copy_bytes > 0 && effect.grant().maximum_depth > 0 { return Err(invalid("projected SPR operation ended before its measured length")); }
                }
                Ok(BorrowedProjectedOperationStep { written: step.written, complete: self.phase == 4, progress: step.progress })
            }
            _ => Err(invalid("original projected SPR operation phase changed")),
        }
    }

    pub fn retirement_demands(&self) -> Result<RetirementDemand, ValueError> {
        if !self.pack.terminal_is_empty() { self.pack.retirement_demands() }
        else if let Some(frame) = &self.frame { Ok(frame.close_demands()) }
        else { Ok(RetirementDemand::default()) }
    }

    /// ♻️ Cancellation retires the real producer before releasing the fixed frame; the caller retains the original.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<BorrowedProjectedOperationStep, ValueError> {
        if self.closed { return Ok(BorrowedProjectedOperationStep { complete: true, ..Default::default() }); }
        if effect.grant().maximum_items == 0 { return Ok(Default::default()); }
        self.closing = true;
        if !self.pack.terminal_is_empty() {
            let step = self.pack.close(effect).map_err(|failure| failure.reason)?;
            return Ok(BorrowedProjectedOperationStep { progress: step.progress, ..Default::default() });
        }
        if let Some(frame) = &mut self.frame {
            work(effect)?;
            let step = frame.close(effect.grant());
            let complete = matches!(step, RetainedCloneStep::Complete(_));
            let progress = step.progress();
            if complete { self.frame = None; }
            return Ok(BorrowedProjectedOperationStep { progress, ..Default::default() });
        }
        work(effect)?;
        self.start = 0; self.end = 0; self.closed = true;
        Ok(BorrowedProjectedOperationStep { complete: true, progress: RetainedCloneProgress { copied_items: 1, ..Default::default() }, ..Default::default() })
    }
}
