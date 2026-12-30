//! 🧪 Bounded candidate; the host must settle the returned receipt and original work.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, ValueError, ValueRefusalKind};
use crate::producer::{Failure, FailureKind, PagedColorFinish};
fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "paged color batch receipt is invalid") }
fn remaining(grant: RetainedCloneGrant, used: RetainedCloneProgress) -> Result<RetainedCloneGrant, ValueError> {
    Ok(RetainedCloneGrant {
        maximum_items: grant.maximum_items.checked_sub(used.copied_items).ok_or_else(invalid)?,
        maximum_copy_bytes: grant.maximum_copy_bytes.checked_sub(used.copied_bytes).ok_or_else(invalid)?,
        maximum_capacity_bytes: grant.maximum_capacity_bytes.checked_sub(used.retained_capacity_bytes).ok_or_else(invalid)?,
        maximum_release_bytes: grant.maximum_release_bytes.checked_sub(used.released_bytes).ok_or_else(invalid)?,
        maximum_depth: grant.maximum_depth,
    })
}
fn add(a: RetainedCloneProgress, b: RetainedCloneProgress) -> Result<RetainedCloneProgress, ValueError> { a.checked_add(b) }
pub fn advance_batch(owner: &mut PagedColorFinish, input: &[[f64; 3]], revision: [u8; 32], effect: &mut RetainedAllocationEffect<'_>, maximum_actions: usize, mut stop: impl FnMut() -> bool) -> RetainedWorkOutcome<RetainedCloneStep, Failure> {
    let before = effect.performed_work();
    let mut total = RetainedCloneProgress::default();
    let result = (|| {
        for _ in 0..maximum_actions {
            if stop() { break; }
            let Some(quote) = owner.quote(input, revision).map_err(|kind| Failure { kind: FailureKind::Value(kind), effects: total })? else { return Ok(RetainedCloneStep::Complete(total)); };
            let available = remaining(effect.grant(), total).map_err(|kind| Failure { kind: FailureKind::Value(kind), effects: total })?;
            let work = effect.remaining_work_units().map_err(|kind| Failure { kind: FailureKind::Value(kind), effects: total })?;
            let mut child = effect.reborrow(available, work).map_err(|kind| Failure { kind: FailureKind::Value(kind), effects: total })?;
            if !child.funds(quote.retained, quote.work).map_err(|kind| Failure { kind: FailureKind::Value(kind), effects: total })? { break; }
            let turn = owner.advance(input, revision, false, &mut child);
            let progress = match turn.result {
                Ok(RetainedCloneStep::Progress(p) | RetainedCloneStep::Complete(p)) => p,
                Err(mut failure) => { failure.effects = total.saturating_add(failure.effects); return Err(failure); }
            };
            let combined = add(total, progress).map_err(|kind| Failure { kind: FailureKind::Value(kind), effects: total.saturating_add(progress) })?;
            if !progress.fits(available) { return Err(Failure { kind: FailureKind::Value(invalid()), effects: combined }); }
            total = combined;
            if progress == RetainedCloneProgress::default() && turn.work == 0 { break; }
        }
        if owner.is_complete() { Ok(RetainedCloneStep::Complete(total)) } else { Ok(RetainedCloneStep::Progress(total)) }
    })();
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(before) }
}
