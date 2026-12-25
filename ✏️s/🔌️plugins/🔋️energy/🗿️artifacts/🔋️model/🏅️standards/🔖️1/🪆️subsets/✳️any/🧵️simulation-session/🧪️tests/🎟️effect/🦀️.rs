//! 🎟️ Original effect funding for the session tests.
use super::*;

/// 🎟️ Runs one closure inside one original effect funded by exactly `grant`, with the heap bytes it requested and released.
pub(crate) fn test_effect<R>(grant: RetainedCloneGrant, run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> R) -> (Option<R>, (usize, usize)) {
    let mut sequence = 0;
    let mut receipt = Default::default();
    let mut cx = StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(u64::MAX, u64::MAX, grant), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut receipt);
    let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| cx.with_original_effect(grant, |_, effect| run(effect)).expect("original test effect"));
    assert!(!heap.overflowed);
    (result.map(|(result, _)| result), (heap.requested_bytes, heap.released_bytes))
}
