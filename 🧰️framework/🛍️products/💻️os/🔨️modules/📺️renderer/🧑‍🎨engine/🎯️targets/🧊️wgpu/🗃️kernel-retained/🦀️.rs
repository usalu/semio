//! 🗃️ Kernel retained state: retained document exchange and surfaces, pending rejections, mounted replay routes and command document retirement, publication ordering and mounted operation custody.
//!
//! 🧭️ Native only. The module file stays in the renderer tree; this crate root mounts it and re-exports its surface.

use semio_framework::kernel::{JobPlacement, UiPatch as KernelUiPatch};
use semio_framework_actor::{ActorId, JobProgressReceipt, JobPublication, JobReplayLog, JobReplayPublicationPolicy, JobReplayRequest, JobReplayRoute, JobTurn, JOB_PROGRESS_ACTIVE_CAPACITY};
use semio_renderer_wgpu_kernel_protocol::{next_seq, reserve_seq, ExchangeSurfaceDocument, JobProgressPresentationToken, JOB_REPLAY_STEP_GRANT};
use std::mem::ManuallyDrop;
use std::sync::{Mutex, OnceLock};
use ui_contract::{SurfaceId, UiDocumentBuilder, UiDocumentLease, UiFixedList, UiRevision, UiSnapshotState, UI_DOCUMENT_LEASE_SLOTS};

#[path = "../🧊️renderer/📦️kernel-runtime/🗃️kernel-retained-state/🦀️.rs"]
mod kernel_retained_state;
pub use kernel_retained_state::*;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[path = "../🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/🔒️publication-barrier.rs"]
mod publication_barrier;
pub use publication_barrier::{PublicationLease, PublicationStore};

#[path = "../🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/window-custody.rs"]
mod window_custody;
pub use window_custody::{WindowRegistry, WindowWitness};

#[path = "../🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/custody.rs"]
#[doc(hidden)]
pub mod operation_custody;

#[path = "../🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/range-escrow.rs"]
#[allow(dead_code)]
mod range_escrow;

#[path = "../🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/range-turn-resident.rs"]
#[allow(dead_code)]
mod range_turn_resident;

#[path = "../🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/range-slots.rs"]
#[doc(hidden)]
pub mod range_slots;
