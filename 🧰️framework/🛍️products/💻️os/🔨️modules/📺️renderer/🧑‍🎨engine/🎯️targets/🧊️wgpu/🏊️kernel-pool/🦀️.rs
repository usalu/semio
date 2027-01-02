//! 🏊️ Kernel pool: the kernel pool state and its implementation, the pool runner and the kernel client.
//!
//! 🧭️ Native only. The module files stay in the renderer tree; this crate root mounts them and re-exports their surface.

extern crate semio_os_kernel as protocol;
use semio_framework::kernel::{BrokerCapabilityGrant, Effect, Event, JobPlacement, MessageEndpoint, QuotaSchema, TurnResult, UiPatch as KernelUiPatch};
use semio_framework_actor::{
    intersect_capabilities, ActivationEvent, ActorId, ActorKind, Backpressure, Envelope, JobProgressIdentity, JobProgressKind, JobProgressLiveAuthority, JobProgressOverlayStore, JobProgressRejected, JobPublication, JobReplayFault, JobReplayLog,
    JobReplayPublicationKind, JobReplayPublicationPolicy, JobReplayRequest, JobReplayStep, JobTurn, Lane, Origin, PackageHash, PackageId, Payload, JOB_PROGRESS_ACTIVE_CAPACITY,
};
use semio_renderer_wgpu_contracts::ProgramFault;
use semio_renderer_wgpu_host_base::{actor_budget_from_turn_budget, log_debug, renderer_worker_pool, run_renderer_io, KernelPoolFuture};
#[cfg(any(test, feature = "testkit"))]
use semio_renderer_wgpu_kernel_protocol::CANCELLED_KERNEL_TURNS;
pub use semio_renderer_wgpu_kernel_protocol::KernelPreparedClose;
use semio_renderer_wgpu_kernel_protocol::{
    decode_actor_turn_result, extensions_of, find_wasm_artifact, install_job_progress_acknowledge, job_progress_presentation_bridge, kernel_request_interleavable, mounted_product_replay_profile, mounted_product_replay_recovery_registry,
    mounted_product_replay_refusal_registry, mounted_product_replay_worker_slot, native_shard_count, next_seq, open_create_app_source, parallel_runtime, read_native_component, reserve_seq, run_turn_continuation_turns, run_turn_quiescent_continuations,
    CreateAppBorrowed, CreateAppRequestOwner, ExchangeOutcome, ExchangeSurfaceDocument, JobProgressPresentationToken, KernelCloseHandle, KernelCloseStatus, KernelCloseSubmission, KernelCloseSubmissionRegistry, KernelOutcome, KernelRequest, KernelRequestQueue,
    MountedProductReplayAdmissionPermit, MountedProductReplayAuthority, MountedProductReplayCheckpoint, MountedProductReplayClaim, MountedProductReplayExpected, MountedProductReplayRequest, QueuedKernelEvent, RefusedProductReplay,
    RejectedKernelEvents, ResponseSlot, TypedOperationResultPage, COMPILED_COMPONENT_CAPACITY, JOB_PROGRESS_PRESENTATION_CAPACITY, JOB_REPLAY_STEP_GRANT, KERNEL_CLOSE_READY, KERNEL_CLOSE_UNADMITTED, KERNEL_REQUEST_QUEUE_CAPACITY, PRODUCT_REPLAY_PROFILE_COUNT,
    RUN_TURN_OUTCOME_TIMEOUT, RUN_TURN_SETTLE_BUDGET, TURN_BUDGET, TURN_REQUESTS_BETWEEN_SLICES,
};
use semio_renderer_wgpu_kernel_retained::{
    mounted_replay_recovery_registry, ClosingKernelApp, CommandDocumentRetirementRegistry, MountedJobReplay, MountedReplayRouteSeed, PendingJobProgressPresentation, PendingSurfaceRejection, PendingSurfaceRejectionRegistry, ReservedToolJob,
    RetainedSurfaceRegistry,
};
use semio_plugin_host::shard::ShardOutcome;
use semio_plugin_host::{GuestRuntime, GuestRuntimes, PackageRef};
use semio_plugin_interpreter_runtime::OwnedRuntime;
use std::collections::HashMap;
use std::future::Future;
use std::mem::ManuallyDrop;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll, Waker};
use ui_contract::{SurfaceId, UiFixedList, UiRevision, UI_DOCUMENT_LEASE_SLOTS};

#[path = "../🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🦀️.rs"]
mod kernel_pool;
pub use kernel_pool::*;

#[path = "../🧊️renderer/📦️kernel-runtime/📬️kernel-replay-client/🦀️.rs"]
mod kernel_client;
pub use kernel_client::*;

#[path = "📥️lifted/🗃️kernel-retained-state/🦀️.rs"]
mod pool_state;
pub use pool_state::*;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

type VerifiedComponentReceipts = [Option<(u32, [u8; 32])>; 64];
static VERIFIED_COMPONENTS: Mutex<VerifiedComponentReceipts> = Mutex::new([None; 64]);

fn record_verified_component(receipts: &mut VerifiedComponentReceipts, instance: u32, digest: [u8; 32]) -> bool {
    revoke_verified_component(receipts, instance);
    if let Some(slot) = receipts.iter_mut().find(|slot| slot.is_none()) {
        *slot = Some((instance, digest));
        true
    } else {
        false
    }
}

fn revoke_verified_component(receipts: &mut VerifiedComponentReceipts, instance: u32) {
    if let Some(slot) = receipts.iter_mut().find(|slot| slot.as_ref().is_some_and(|(id, _)| *id == instance)) {
        *slot = None;
    }
}

/// 🔐 Returns the digest of the immutable component bytes consumed for a live instance.
pub fn verified_native_instance_component(instance: u32) -> Option<[u8; 32]> {
    VERIFIED_COMPONENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().flatten().find(|(id, _)| *id == instance).map(|(_, digest)| *digest)
}

#[cfg(test)]
mod verified_component_receipt_tests {
    use super::*;

    #[test]
    fn receipt_tracks_exact_instance_and_revocation() {
        let mut receipts = [None; 64];
        assert!(record_verified_component(&mut receipts, 7, [3; 32]));
        assert_eq!(receipts.iter().flatten().find(|(instance, _)| *instance == 7).map(|(_, digest)| *digest), Some([3; 32]));
        revoke_verified_component(&mut receipts, 7);
        assert!(receipts.iter().all(Option::is_none));
    }
}
