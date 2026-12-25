//! 🎟️ Paid Source input, scalar crossings and cold protocol continuation.
#[cfg(test)]
/// 🧮️ Turns a fixture caller funds: one full encode loop plus one full retirement loop of the law's maximum slices.
pub(crate) const FIXTURE_TURN_BOUND:usize=2*4096;
#[cfg(test)]
/// 📏️ Copy bytes one fixture turn supplies: one page of payload beside the unit's own progress record and birth metadata.
pub(crate) fn fixture_turn_copy_bytes()->usize{4096+crate::SourceJsonEncoder::minimum_birth_metadata_copy_bytes()+std::mem::size_of::<Option<semio_plugin_host_guest_runtime::OwnedOriginalCallProgress>>()+std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>()+std::mem::size_of::<usize>()}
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
