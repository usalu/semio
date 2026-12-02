//! 🔬️ Laws of the retirement cursors that need no private access: they run against the published surface in their own test binary so the library keeps its source boundary.
pub use semio_framework_value_retirement::*;
pub use semio_framework_value_retirement::retirement::*;
pub use semio_framework_value_retirement::retirement::controlled::*;
#[allow(unused_imports)]
use std::mem::ManuallyDrop;
pub(crate) use semio_framework_value_testing_allocator as allocation_testing;
pub(crate) use semio_framework_value_testing_allocator::observe_retirement_allocations;
#[path="../⏱️effect/🦀️.rs"]
mod effect;
#[path="../../⚖️result/🧪️tests/🦀️.rs"]
mod result_tests;
#[path="../../🍃️leaf/🧪️tests/🦀️.rs"]
mod original_leaf_tests;
#[path="../../📦️bytes/🧪️tests/🦀️.rs"]
mod original_bytes_tests;
#[path="../../🔐️mutex/🧪️tests/🦀️.rs"]
mod mutex_tests;
#[path="../../🎟️turn/🧪️tests/🦀️.rs"]
mod turn_tests;
