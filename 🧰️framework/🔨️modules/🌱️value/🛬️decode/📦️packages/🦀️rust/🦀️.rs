//! 🎟️ Original directional native admission and retained continuation ownership.
pub use semio_framework_value_control_contract::*;
pub use semio_framework_value_control_contract as retained_clone;
pub use semio_framework_value_shared_issuance as shared_issuance;
pub use semio_framework_value_retirement::{OriginalRetirementFailure,OriginalRetirementCloseLoan,ErasedSnapshotRetirement,OriginalRetirementPoll,factory_ticket_demands,close_factory_ticket,close_factory_ticket_original};
pub use semio_framework_value_retirement::retirement;
pub use semio_framework_value_native_encoding::{native_encoding,NativeEncodeControl,NativeEncodeContinuation};
#[path="../../🦀️.rs"]
pub mod native_decoding;
pub use native_decoding::*;
pub use native_decoding::construction;
#[cfg(test)]
use semio_framework_value_testing_allocator as allocation_testing;
#[cfg(test)]
pub(crate) use allocation_testing::observe_retirement_allocations;

pub use semio_framework_value_receiving::span::effect::{OriginalEffectAction,OriginalEffectAuthority,OriginalEffectCallbackMode,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete};
pub fn no_pending_receiving_recovery()->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"native receiver has no pending recovery").into()),work:0}}
#[cfg(test)]
pub(crate) use semio_framework_value_testing_effect_bank::original as eff;

