//! 🥣️ Companion tests of `semio-framework-value-native-encoding`: companion tests of native encoding: allocation, unwind, slot, turn ceiling, receipt and continuation laws.
#![cfg(test)]

pub use semio_framework_value_native_encoding::*;

#[path = "."]
mod w_native_encoding_allocation_tests {
    pub use semio_framework_value_native_encoding::native_encoding::allocation::*;
    use semio_framework_value_native_encoding::{ValueError,ValueRefusalKind};
    use semio_framework_value_native_encoding::{NativeAllocationEvent,NativeAllocationRequest};
    use semio_framework_value_native_encoding::NativeSendAllocationLoan;
    use semio_framework_value_native_outcome::NativeEncodeAllocationOutcome;
    use semio_framework_value_native_outcome::{NativeEncodeAllocationProgress,NativeEncodeAllocationPhase,NativeEncodeAllocationBinding,advance_encode_quotes,settle_encode_allocation};
    #[path = "../../🛂️allocation/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_eff {
    use semio_framework_value_control_contract::*;
    use semio_framework_value_control_contract as retained_clone;
    use semio_framework_value_retirement::{ErasedSnapshotRetirement,retirement,factory_ticket_demands,close_factory_ticket};
    use semio_framework_value_receiving as native_receiving;
    use native_encoding::*;
    use semio_framework_value_testing_allocator as allocation_testing;
    use allocation_testing::observe_retirement_allocations;
    #[path = "../🎟️eff/🦀️.rs"]
    mod eff;
}
#[path = "."]
mod w_native_encoding_allocation_unwind_tests {
    pub use semio_framework_value_native_encoding::native_encoding::allocation::*;
    use semio_framework_value_native_encoding::{ValueError,ValueRefusalKind};
    use semio_framework_value_native_encoding::{NativeAllocationEvent,NativeAllocationRequest};
    use semio_framework_value_native_encoding::NativeSendAllocationLoan;
    use semio_framework_value_native_outcome::NativeEncodeAllocationOutcome;
    use semio_framework_value_native_outcome::{NativeEncodeAllocationProgress,NativeEncodeAllocationPhase,NativeEncodeAllocationBinding,advance_encode_quotes,settle_encode_allocation};
    #[path = "../../🛂️allocation/🧪️tests/🪢️unwind.rs"]
    mod unwind_tests;
}
#[path = "."]
mod w_native_encoding_allocation_slot_tests {
    pub use semio_framework_value_native_encoding::native_encoding::allocation::slot::*;
    use semio_framework_value_native_encoding::{NativeAllocationFailure,ValueError,ValueRefusalKind};
    #[path = "../../🛂️allocation/📦️slot/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_native_encoding_turn_ceiling_tests {
    pub use semio_framework_value_native_encoding::native_encoding::*;
    use semio_framework_value_native_encoding::{ValueError, ValueRefusalKind,ErasedSnapshotRetirement};
    use semio_framework_value_native_encoding::native_receiving::span::{OriginalRecordedIdentity,SendOriginalRecordedLoan};
    use semio_framework_value_native_encoding::native_receiving::span::{OriginalCheckpointRequest,OriginalSpanRequest,OriginalRecordedAuthority,OriginalRecordedProducer,OriginalRecordedReply,OriginalRecordedReplyComplete};
    use semio_framework_value_native_encoding::native_receiving::NativeEncodingReceiverFrame;
    use span::{OriginalSourceCheckpointState,OriginalSourceProgressState};
    use owned_retirement::NativeEncodeRetirement;
    use action::{OriginalWorkAuthority,OriginalWorkActionIssuer,OriginalWorkIssuerIdentity,OriginalWorkLoan,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalSourceTurnIdentity};
    use effect::{native_encode_allocation_outcome_status,NativeEncodeAllocationOutcomeStatus,native_encode_effect_settlement_status,NativeEncodeEffectFailure,NativeEncodeProducerOutcome,NativeEncodeProducerFailure,NativeEncodeProducerReplyFrame,NativeEncodeProducerReplyStep,NativeEncodeOwnedProducerFrame,NativeEncodeEffectFailureSlot,NativeEncodeResidentReplyProducer,NativeEncodeEffectProgress,NativeEncodeEffectState,NativeEncodeSourcePreparation,NativeEncodeEffectSettlementStatus,NativeEncodeEffectSettlement,NativeEncodeEffectPostPhase,NativeEncodeEffectReceipt,NativeEncodeEffectCancellation,NativeEncodeEffectRecovery,NativeEncodeReceiptPayout};
    use construction::{OriginalConstructionAuthority,OriginalConstructionRecipient,OriginalConstructionLoan,OriginalConstructionIssuerIdentity,OriginalConstructionAction,OriginalConstructionPhase,OriginalConstructionGrant,OriginalConstructionGrantComplete,OriginalConstructionAccept,OriginalConstructionAcceptComplete};
    use allocation::{NativeAllocationRequest,NativeAllocationEvent,NativeEncodeAdmissionPhase,NativeEncodeAdmissionProgress,NativeEncodeAllocationOutcome,NativeEncodeAllocationProgress,NativeEncodeAllocationQuoteStatus,NativeEncodeAllocationPhase,NativeEncodeAllocationRecovery,NativeSendAllocationLoan,NativeForwardedEncodeControl,NativeForwardedEncodeContinuation,NativeForwardedEncodeReceipt};
    use recipient::NativeEncodeRetirementRecipient;
    use retirement_continuation::{NativeRetirementEncodeContinuation,NativeDetachedRetirementEncodeContinuation};
    use semio_framework_value_native_outcome::NativeEncodeOperationFailure;
    #[path = "../🚦️turn-ceiling/🦀️.rs"]
    mod turn_ceiling_tests;
}
#[path = "."]
mod w_native_encoding_allocation_receipt_integrity_tests {
    pub use semio_framework_value_native_encoding::native_encoding::allocation::*;
    use semio_framework_value_native_encoding::{ValueError,ValueRefusalKind};
    use semio_framework_value_native_encoding::{NativeAllocationEvent,NativeAllocationRequest};
    use semio_framework_value_native_encoding::NativeSendAllocationLoan;
    use semio_framework_value_native_outcome::NativeEncodeAllocationOutcome;
    use semio_framework_value_native_outcome::{NativeEncodeAllocationProgress,NativeEncodeAllocationPhase,NativeEncodeAllocationBinding,advance_encode_quotes,settle_encode_allocation};
    #[path = "../../🛂️allocation/🧪️tests/🔒️receipt/🦀️.rs"]
    mod receipt_integrity_tests;
}
#[path = "."]
mod w_native_encoding_retirement_continuation_tests {
    pub use semio_framework_value_native_encoding::native_encoding::retirement_continuation::*;
    use semio_framework_value_native_encoding::{ValueError,ValueRefusalKind,ErasedSnapshotRetirement};
    #[path = "../../🫴️recipient/🔁️continuation/🧪️tests/🦀️.rs"]
    mod tests;
}
