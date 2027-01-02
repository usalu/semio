//! 🖥️ Plugin host facade: the sandboxed Wasmtime component plugin host assembled from its producer crates, with the session, metrics, activation and package-asset glue of the host itself.
#![allow(async_fn_in_trait)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../../🦀️.rs"]
mod component;
pub use component::{ArtifactSession, RuntimeMetricsPublisher, SessionLanePack, decode_conflicts, decode_dispatch_report, decode_merge_report};
#[cfg(not(target_arch = "wasm32"))]
pub use component::{activation, package_assets};
pub use semio_framework_actor::{PackageHash, PackageId};
pub use semio_plugin_guest_contract::original_actor_context;
pub use semio_plugin_interpreter_runtime::{OriginalHostLease, OriginalQueryActorAuthority, OriginalQueryHostLease, OwnedRuntime};
pub use semio_plugin_host_engine::{ISOLATED_COMPILE_DEFERRED_EXIT, IsolatedCompileTarget, SharedEngineConfig, compile_component_isolated, compiled_cache_scratch_path, default_compiled_cache_root, isolated_compile_exit_code};
pub use semio_plugin_host_component_codec::{GUEST_CODEC_BUDGET, OwnedComponentDocumentCodec, issued_codec_budget};
pub use semio_plugin_host_guest_runtime::{CompiledHandle, GuestActorOpening, GuestInstance, GuestRuntime, GuestRuntimes, JobFunds, self_issued_budget, PackageRef, WasmtimeRuntime, retryable_lifecycle_turn};
pub use semio_plugin_host_post_turn_relay::{PluginInstanceHandle, RuntimeActorId, GuestRelayOperation, GuestRelayOperationAdmission, GuestRelayOperationStatus, GuestRelayBytes, GuestRelayNativeHome, GuestRelayOutput, GuestRelayOutputHome, SourceJsonEncoder, OriginalJobBudgetJson, GuestRelayFaultHome, GuestRelayFault, GuestRelayResult, GuestRelayNativeOrigin, GuestRelayNativeResolver, GuestRelayNativeCustody, GuestRelayNativeState, NativeInstanceHome, NativeInstanceRetirement};
pub use semio_plugin_host_post_turn_relay::origin_registry;
pub use semio_plugin_host_codec::GuestCodecOperationIssuer;
pub use semio_plugin_host_routers::{call_plugin, AppRouter, ArtifactInferenceRouter, ArtifactMutationRouter, GuestRelayOwnedQueryCall, GuestRelayQueryRecoveryPermit, PluginCallDrivers, PluginRegistration, HostMutationInputs, HostMutationRosterEntry, HostTransactionCoordinator, InstanceDirectory, IoRouter, OpeningResolver, PluginGraph, TransactionError, TransactionMember, TransactionOutcome};
pub use semio_plugin_host_wake::{GuestRelayDriverPolicy, GuestRelayWakeDriver, GuestRelayOperationCaps, GuestRelayOperationRequest, GuestRelayGuestSubloan, GuestRelayGuestPurpose, GuestRelayOperationReserve, GuestRelayOperationTransit, GuestRelayOperationInfrastructure, GuestRelayAdmissionCall, GuestRelayAdmissionFailure};

pub mod shard {
    pub use semio_plugin_host_shard::{ExactCloseReceipt, ExactCloseReservation, ORIGINAL_RANGE_SOURCE_BYTES, OriginalShardIdentity, OriginalShardIdentityIssuer, ShardFrame, ShardIdentityPolicy, ShardOutcome, grant, native_identity_issuer, to_actor_turn_result};
    pub mod executor {
        pub use semio_plugin_host_shard_executor::{ExactCloseAttempt, FrameIngress, NativeRangeFrameLease, NativeRangeFrameView, NativeRangeInspection, OutcomeSink, OutcomeWake, ShardExecutor};
        #[cfg(feature = "native-range-testkit")]
        pub use semio_plugin_host_shard_executor::testkit::NativeRangeTestFixture;
    }
}

/// 🧪️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (B1 world-collapse): the one world's contract-parity
/// test (effect ↔ host-async import parity, plus the collapsed shape itself) — mounted here rather than inside `🦀️.rs` (other packets are live
/// in that file). This test uses a narrow owned WIT source inspector; the flat-parameter law below validates
/// against `wit-parser`, a dev-only dependency.
#[cfg(test)]
#[path = "../../🪞️schema-parity/🧪️tests/🔬️unit/🦀️.rs"]
mod schema_parity;

/// 🧮️ The canonical-ABI flat-parameter law: every async export of the plugin world flattens to at most 16 core params, validated against `wit-parser`'s own canonical-ABI signatures.
#[cfg(test)]
#[path = "../../🪞️schema-parity/🧪️tests/🧮️canonical-abi-flat-params/🦀️.rs"]
mod canonical_abi_flat_params;
