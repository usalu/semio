//! 🧭️ The general distance search inside the retained job: one observed turn per step, receipts that state what the
//! allocator recorded, and a counted release of an unfinished search.

use neural_engine::Dictionary;
use semio_framework_3d_brep_engine::{PlanarClosestJob, PlanarClosestOutput};
use semio_framework_trace::observe_heap_allocations_on_this_thread;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetainedCloneStep as Step, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_spatial_kernel_semio_session::Session;

use super::inputs::geometry_handle;

/// 📏️ The most one turn may allocate or release beyond the growth of the search tables.
const TURN_BYTES: usize = 1 << 24;

/// 🎟️ Quotes the next turn.
pub fn demand(job: &PlanarClosestJob, depth: usize) -> RetirementDemand {
    let capacity_bytes = TURN_BYTES.saturating_add(job.search_growth_bytes());
    RetirementDemand { capacity_bytes, release_bytes: capacity_bytes.saturating_add(job.held_bytes()), depth, ..Default::default() }
}

/// ⏱️ Runs one observed turn; the answer once the bounds stand.
pub fn step(job: &mut PlanarClosestJob, session: &Session, input: &Dictionary, depth: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<(Option<PlanarClosestOutput>, Progress), ValueError> {
    if !retained_clone_grant_admits(effect.grant(), demand(job, depth)) || !effect.performed(1)? { return Ok((None, Progress::default())); }
    let (result, heap) = observe_heap_allocations_on_this_thread(|| {
        session.step_distance_search(geometry_handle(input, "a")?, geometry_handle(input, "b")?, job)
    });
    let receipt = Progress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: heap.requested_bytes, released_bytes: heap.released_bytes };
    match result {
        Ok(found) => {
            if found.is_none() { job.record_heap(heap.requested_bytes, heap.released_bytes); }
            Ok((found, receipt))
        }
        Err(error) => {
            job.record_heap(heap.requested_bytes, heap.released_bytes);
            Err(error.with_retained_progress(receipt))
        }
    }
}

/// 🎟️ Quotes the release of an unfinished search.
pub fn close_demand(job: &PlanarClosestJob) -> RetirementDemand {
    RetirementDemand { release_bytes: job.held_bytes(), depth: 1, ..Default::default() }
}

/// ♻️ Releases an unfinished search.
pub fn close(job: &mut PlanarClosestJob, effect: &mut RetainedAllocationEffect<'_>) -> Result<Step, ValueError> {
    if !retained_clone_grant_admits(effect.grant(), close_demand(job)) || !effect.performed(1)? { return Ok(Step::Progress(Progress::default())); }
    let (_, heap) = observe_heap_allocations_on_this_thread(|| job.release_search());
    Ok(Step::Progress(Progress { copied_items: 1, released_bytes: heap.released_bytes, ..Default::default() }))
}
