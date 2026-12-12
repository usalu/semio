//! 🛤️ Retirement cursor contract and its non-generic frontier machine, shared by every typed owner crate.
pub use semio_framework_value_control_contract::*;
pub use semio_framework_value_control_contract as retained_clone;
pub use semio_framework_value_paged_list::list;
pub use semio_framework_value_retirement_contract as retirement_contract;
pub use retirement_contract::*;
#[path="../../🦀️.rs"]
mod cursor;
pub use cursor::{COLD_RELEASE_CEILING_BYTES,RetirementCursor,RetirementStep};
#[path="../../🎮️core/🦀️.rs"]
mod frontier;
pub use frontier::{ControlledCore,borrowed_child_step,Invoke,OriginalSlot,Reserve,refusal};
