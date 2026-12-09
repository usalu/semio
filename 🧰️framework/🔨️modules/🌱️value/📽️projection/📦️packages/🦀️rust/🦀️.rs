//! 📽️ Original snapshot projection contracts and owned-field cursors share one neutral owner.
pub use semio_framework_value_control_contract::{RetainedWorkOutcome, ValueError, ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress,RetainedAllocationEffect,RetainedCloneStep};
pub use semio_framework_value_retirement::{retirement, RetirementDemand,OriginalRetirementFailure,OriginalRetirementOutcome,OriginalRetirementPoll,forward_original_value_reply};
pub use semio_framework_value_retained_clone::retained_clone;
pub use semio_framework_value_shared_issuance as shared_issuance;
#[path = "../../🦀️.rs"]
pub mod snapshot_projection;
#[doc(hidden)]
pub mod __private {
    pub use super::snapshot_projection;
}
pub use snapshot_projection::{ImmutableRootProjection, MaybeUninit, NativeArrayFieldPlacement, ProjectionOutput, SnapshotProjection, SnapshotProjectionCursor};
#[cfg(test)]
pub use semio_framework_value_derive::{RetireOwned, SnapshotProjection};
#[cfg(test)]
use semio_framework_value_testing_allocator as allocation_testing;
#[cfg(test)]
pub(crate) use allocation_testing::observe_retirement_allocations;


#[cfg(test)]#[path="../../🧪️tests/effect.rs"]pub(crate) mod effect;
#[cfg(test)]pub(crate) fn projection_test_source<T:retirement::RetireOwned+Sync+'static>(value:T)->retained_clone::RetainedCloneSource<T>{effect::source(value)}
#[cfg(test)]pub(crate) fn projection_test_shared<T:retirement::RetireOwned+Send+Sync>(value:T)->shared_issuance::SealedShared<T>{effect::shared(value)}

pub use snapshot_projection::immutable_clone::ImmutableRootCloneCursor;

pub use snapshot_projection::{NativeProjectionBacking,NativeSeedTemplate};
