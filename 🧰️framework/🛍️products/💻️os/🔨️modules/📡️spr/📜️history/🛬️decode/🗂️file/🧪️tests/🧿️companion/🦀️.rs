//! 🧿️ Companion tests of os-history: the original History file, frame and Deflate decoders.
//!
//! 🧭️ The tests are mounted unchanged from the production tree and reach the production crate through its public API only.
#![cfg(test)]

pub use semio_os_history::*;
use semio_os_history_testing_retirement as test_retirement;

#[path = ".."]
pub mod retained_history_source {
    use semio_os_history::*;
    use protocol::codec::{RetainedWireByteSource, OriginalWireSourceIdentity, HistoryReadLimits};
    use protocol::dictionary::RetainedSourceDictionary;
    use semio_framework_value::{ErasedSnapshotRetirement, ValueError, ValueRefusalKind, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand};
    use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;

    #[path = "🦀️.rs"]
    mod tests;
}

#[path = "../../📚️frames/🧪️tests"]
pub mod retained_history_source_frames {
    use semio_os_history::*;
    use protocol::codec::{RetainedWireByteSource, OriginalWireSourceIdentity, HistoryReadLimits};
    use semio_framework_value::{ValueError, ValueRefusalKind, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand};
    use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;

    #[path = "🦀️.rs"]
    mod tests;
}

#[path = "../../🗜️deflate/🧪️tests"]
pub mod retained_history_deflate {
    use semio_os_history::*;
    use protocol::codec::{OriginalWireSourceIdentity, RetainedWireByteSource};
    use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
    use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;

    #[path = "🦀️.rs"]
    mod tests;
}
