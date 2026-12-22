//! 🎟️ Paid Source input, scalar crossings and cold protocol continuation.
#[cfg(test)]
/// 🧮️ Turns a fixture caller funds: one full encode loop plus one full retirement loop of the law's maximum slices.
pub(crate) const FIXTURE_TURN_BOUND:usize=2*4096;
use crate::{SourceJsonEncoder,GuestRelayOutputHome,GuestRelayNativeHome};
#[path="🦀️.rs"]
mod borrowed;
pub use borrowed::{GuestRelayUnitFlow,GuestRelayUnitStatus};
#[cfg(test)]
#[path="🏷️job.rs"]
mod job;
#[path="📥️input.rs"]
mod input;
pub use input::GuestRelayInferenceInput;
#[path="📏️scalar.rs"]
mod scalar;
pub(crate) use scalar::GuestRelayScalarFlow;
#[path="🧭️plan.rs"]
mod plan;
pub use plan::ColdJobCallPlan;
#[path="📄️byte-view.rs"]
mod byte_view;
pub use byte_view::GuestRelayBytes;
use byte_view::GuestRelayByteIdentity;
#[path="📚️provider.rs"]
mod provider;
pub use provider::{GuestRelayJsonSource,GuestRelayByteSource,GuestRelayBorrowedJson,GuestRelayBorrowedBytes,GuestRelayJsonTransform,GuestRelayTransformedOutput};
#[path="🎛️controller.rs"]
mod controller;
pub use controller::GuestRelayColdController;
pub(crate) use controller::ColdHeader;
