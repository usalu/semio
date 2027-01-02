use super::{native::ViewLease, SurfaceContexts};
use semio_framework::{kernel::ActorInstanceLifetime, ViewModel};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use std::sync::Arc;

const PANE_GLOBAL_COHERENCE_ENABLED: bool = false;

/// 🧷️ A future completed-global-refresh authority and its retained original view.
/// No production constructor exists until version invalidation and owned retirement are wired.
#[derive(semio_framework_value::RetireOwned)]
pub struct PaneGlobalViewWitness {
    lifetime: ActorInstanceLifetime,
    allocation: usize,
    registry: usize,
    version: u64,
    source: ViewLease,
}

/// 🚦️ Denied includes absent or nonidentical immutable authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneGlobalCoherence { Pending, Cancelled, Identical, Denied }

fn same_original<T>(left: &Arc<T>, right: &Arc<T>) -> bool { Arc::ptr_eq(left, right) }

/// 🛡️ Requires the exact retained immutable source, live allocation and unchanged registry version.
/// Equal values from another allocation are never accepted as coherence.
pub fn assess_global_view_identity(registry: &SurfaceContexts, witness: Option<&PaneGlobalViewWitness>, live: ActorInstanceLifetime, allocation: usize, candidate: &Arc<ViewModel>, cx: &mut StepContext<'_>) -> Result<PaneGlobalCoherence, OriginalTurnFailure> {
    use PaneGlobalCoherence::{Cancelled, Denied, Identical, Pending};
    if !PANE_GLOBAL_COHERENCE_ENABLED { return Ok(Denied); }
    if cx.is_cancelled() { return Ok(Cancelled); }
    let Some(witness) = witness else { return Ok(Denied) };
    if cx.should_yield() || cx.fuel_remaining() < 1 { return Ok(Pending); }
    cx.consume_fuel(1);
    if allocation == 0 || witness.lifetime != live || witness.allocation != allocation || witness.registry != registry as *const _ as usize || registry.leases_exhausted || witness.version != registry.version || !same_original(&witness.source.0, candidate) { return Ok(Denied); }
    Ok(Identical)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_identity_rejects_equal_copies() {
        let source = Arc::new(42_u32); let alias = Arc::clone(&source); let equal_copy = Arc::new(42_u32);
        assert!(same_original(&source, &alias)); assert!(!same_original(&source, &equal_copy));
    }
}
