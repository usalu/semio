//! 🎯️ Original selected retirement laws retain their own test binary and allocator.
pub use semio_framework_value_retirement::*;
pub use semio_framework_value_retirement::retirement::*;
pub(crate) use semio_framework_value_testing_allocator::observe_retirement_allocations;
pub use semio_framework_value_retirement::retained_clone;
pub(crate) use semio_framework_value_testing_allocator as allocation_testing;
#[path="../⏱️effect/🦀️.rs"]
mod effect;
/// 🪜️ Wraps an original so it declares no cold quote and walks the full retirement ladder.
#[derive(Debug)]
pub struct Ladder<T:RetireOwned>(pub T);
impl<T:RetireOwned> RetireOwned for Ladder<T>{type RetirementCursor=T::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{self.0.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.0.retirement_birth_bytes()}fn retirement_ready(&self)->bool{self.0.retirement_ready()}fn controlled_retirement_supported()->bool{T::controlled_retirement_supported()}fn retirement_element_copy_bytes()->usize{T::retirement_element_copy_bytes()}}

#[path="🦀️.rs"]
mod original_selected_body_tests;
