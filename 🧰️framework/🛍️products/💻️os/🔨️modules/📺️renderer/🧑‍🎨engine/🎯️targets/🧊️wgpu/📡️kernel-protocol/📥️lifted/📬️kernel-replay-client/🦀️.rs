//! 📬️ Kernel replay vocabulary: mounted product replay admission, recovery and refusal registries, typed operation result pages and the exchange and response slots.
use semio_framework::kernel::{Effect, JobPlacement, TurnResult};
use semio_framework_actor::{ActorId, JobOperation, JobReplayRecordHeader, JobReplayRequest, JobReplayRoute, JobTurn, Lane, JOB_PROGRESS_ACTIVE_CAPACITY};
use semio_renderer_wgpu_contracts::ProgramFault;
use semio_os_kernel as protocol;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::task::Waker;
use ui_contract::{SurfaceId, UiDocumentLease, UiFixedList, UI_DOCUMENT_LEASE_SLOTS};

#[path = "🔁️spawn-recovery/🦀️.rs"]
mod spawn_and_recovery;
pub use spawn_and_recovery::{
    mounted_product_replay_recovery_registry, MountedProductReplayRecoveryOwner, MountedProductReplayRecoveryRegistry,
    MountedProductReplayRecoveryToken, RawSpawnJobDisposition, RawSpawnJobOwner, PRODUCT_REPLAY_INPUT_BYTES,
    PRODUCT_REPLAY_KIND_BYTES, PRODUCT_REPLAY_PROFILE_COUNT,
};
use spawn_and_recovery::RetainedMountedProductReplayRequest;
#[cfg(any(test, feature = "testkit"))]
pub use spawn_and_recovery::{ProductReplayRecoveryOwnerKind, ProductReplayRecoveryOwnerView};

#[path = "🚫️request-refusal/🦀️.rs"]
mod request_and_refusal;
pub use request_and_refusal::{
    mounted_product_replay_refusal_registry, MountedProductReplayRefusalCause, MountedProductReplayRefusalRegistry,
    MountedProductReplayRefusalStep, MountedProductReplayRefusalToken, MountedProductReplayRequest,
};
use request_and_refusal::{MountedProductReplayRefusalPhase, RetainedRefusedProductReplay};
#[cfg(any(test, feature = "testkit"))]
pub use request_and_refusal::ProductReplayRefusalOwnerView;

#[path = "🛂️admission-claim/🦀️.rs"]
mod admission_and_claim;
pub use admission_and_claim::{
    mounted_product_replay_profile, mounted_product_replay_worker_slot,
    MountedProductReplayAdmission, MountedProductReplayAdmissionPermit,
    MountedProductReplayAuthority, MountedProductReplayCheckpoint, MountedProductReplayClaim,
    MountedProductReplayExpected, RefusedProductReplay,
};

#[path = "📄️typed-result/🦀️.rs"]
mod typed_result_and_exchange;
pub use typed_result_and_exchange::{
    ExchangeOutcome, ExchangeSurfaceDocument, KernelOutcome, ResponseSlot, ResponseState, TypedOperationResultPage,
    TypedOperationResultToken, TYPED_OPERATION_RESULT_PAGE_BYTES,
};

//#region 🎠️KernelRuntime
//#region 🔖️Requests/Outcomes

//#region 📬️TypedOperationResultPage

#[cfg(test)]
#[path = "../../../../../🧪️tests/🗞️typed-result-page/🦀️.rs"]
mod typed_result_page_tests;

//#endregion 📬️TypedOperationResultPage

//#endregion

//#endregion 🎠️KernelRuntime
