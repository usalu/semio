//! 🔗️ Causal glue — wiring only. Domain lives at the owner `🦀️.rs` files.
//!
//! Envelopes, diffs, inverses and frontiers, with their binary and text codecs beside them.


#[cfg(test)]
use semio_framework_value_testing_allocator as _;

pub use semio_framework_replication_causal_core::*;

#[path = "../../payload-equivalence.rs"]
mod payload_equivalence;
pub use payload_equivalence::RetainedMutationPayloadComparison;

#[path = "../../transition-row-comparison.rs"]
mod transition_row_comparison;
pub use transition_row_comparison::{RetainedTransitionRowComparison, ScopedTransitionRowComparison};

#[path = "../../../🚪️io/💾️binary/🔗️causal/🦀️.rs"]
pub mod binary;


#[cfg(test)]
#[path = "../../🧪️tests/🔬️unit/binary-compat.rs"]
mod binary_compat_tests;
