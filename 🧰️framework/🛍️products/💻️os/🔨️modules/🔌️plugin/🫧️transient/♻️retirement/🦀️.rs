//! 🫧️ Exact zero-payload transient closure through tracked read retirement.

use semio_plugin_transient_publication::transient_publication::transient_store_disposer;
use crate::store::TransientStore;
use crate::store;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use crate::NoTransient;
use crate::NoTransientMutation;
use semio_framework_value::{OwnedValueRetirementFactory, SharedValueRetirementFactory};
use std::sync::Arc;

type Store = TransientStore<NoTransient, NoTransientMutation>;
const _: () = assert!(size_of::<NoTransient>() == 0 && !std::mem::needs_drop::<NoTransient>());
const _: () = assert!(size_of::<NoTransientMutation>() == 0 && !std::mem::needs_drop::<NoTransientMutation>());

pub fn no_transient_store_disposer() -> Box<dyn ArtifactOwnedDisposer<Store>> {
    transient_store_disposer(Arc::new(OwnedValueRetirementFactory::<NoTransient>::default()))
}

/// ♻️ The default retirement of a displaced or returned transient root: it drops the shared alias. Every transient store needs
/// one, because each command context reads its root and an unpumped returned read keeps its lease slot.
pub fn shared_transient_local_root_retirement_factory<P>() -> Arc<dyn store::SnapshotRetirementFactory<P>>
where
    P: semio_framework_value::retirement::RetireOwned + Sync + 'static,
{
    Arc::new(SharedValueRetirementFactory::<P>::default())
}

pub fn no_transient_local_root_retirement_factory() -> Arc<dyn store::SnapshotRetirementFactory<NoTransient>> {
    Arc::new(SharedValueRetirementFactory::<NoTransient>::default())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
