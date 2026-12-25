//! 🧵️ Reserved tool job of the tool job contract: the owned job request, the reserved input and request, the reserved job trait and state and the reserved tool job with its interactive job and drop implementations. See [`super`].

use super::*;
use crate::ArtifactInstanceOperationOwnerHandle;

pub use semio_plugin_original_job_ownership::ArtifactOriginalToolCommand;

/// 🎒️ Holds the owned request before construction and its resident candidate after input transfer.
pub struct ArtifactOwnedToolJobRequest<A: ArtifactApp> {
    inputs: Option<ArtifactOwnedToolJobInputs<A>>,
    construction: semio_framework::action_bus::ResidentConstruction<semio_framework::ErasedToolJob>,
    construction_failure: Option<semio_framework_job::OriginalConstructionFailure>,
    failure_retirement: Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_job::OriginalConstructionFailure>>,
}

/// 🏷️ Fully owned input handed to an app-defined factory after exact raw admission.
pub struct ArtifactOwnedToolJobInputs<A: ArtifactApp> {
    pub picker_custody: bool,
    pub source_binding: semio_framework::action_bus::OriginalToolSourceBinding,
    pub retained:RetainedCloneGrant,
    pub command: ArtifactOriginalToolCommand<A::Command>,
    pub input: Option<semio_framework::action_bus::RetainedToolWireInput>,
    pub checkpoint: Option<semio_framework::action_bus::RetainedToolWireInput>,
    pub operation: semio_framework_job::Operation,
    pub controller_id: String,
    pub tool_id: String,
    pub payload_schema_id: String,
    pub contract: semio_framework::ToolExecutionContract,
    pub decoded_items: usize,
    pub app_instance_id: u32,
    pub parent_document_id: String,
    pub canonical_base_revision: [u8; 32],
    pub authoring_seed: String,
    pub snapshot: std::sync::Arc<A::Snapshot>,
    /// 🔐️ Exact immutable store authority retained by producers until their private owners close.
    pub snapshot_read: store::os_store::snapshot_read::SnapshotRead<A::Snapshot>,
    pub config: std::sync::Arc<A::Config>,
    pub window_config: Option<WindowConfigSnapshot>,
    pub history: std::sync::Arc<HistoryView>,
    pub interaction_state: std::sync::Arc<protocol::InteractionState>,
    pub interaction_hover: std::sync::Arc<InteractionHoverState>,
    pub context: ArtifactOwnedContextHandle<A>,
    pub instance_operation_owner: ArtifactInstanceOperationOwnerHandle,
    pub output_chunks: ArtifactOutputChunks,
    pub completion: ArtifactToolCompletion<A>,
}

impl<A: ArtifactApp> std::ops::Deref for ArtifactOwnedToolJobRequest<A> {
    type Target = ArtifactOwnedToolJobInputs<A>;

    fn deref(&self) -> &Self::Target {
        self.inputs.as_ref().expect("tool factory receives its inputs before the job is built")
    }
}

impl<A: ArtifactApp> std::ops::DerefMut for ArtifactOwnedToolJobRequest<A> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.inputs.as_mut().expect("tool factory receives its inputs before the job is built")
    }
}

#[path="../🎟️request/🏗️construction/🦀️.rs"]
mod original_request_construction;
#[path="../🎟️request/♻️retirement/🦀️.rs"]
mod original_request_retirement;


/// 🛤️ Internal factory key for the registered, paid paged natural-file route.
pub const NATURAL_SOURCE_TOOL_ID: &str = "import-natural-source";
/// 🗝️ Exact payload schema admitted by the paged natural-file factory.
pub const NATURAL_SOURCE_TOOL_SCHEMA: &str = "framework.reserved.import-natural-source.v1";
/// 📏 Bounds retained decoded output and Pack separately from the paid source extent.
pub const NATURAL_SOURCE_TOOL_CONTRACT: semio_framework::ToolExecutionContract =
    semio_framework::ToolExecutionContract::resumable(1, 8_192, 4_096, 33_554_432, 7_500, 1, 1);

/// 📐 The decode contract of a natural file: whichever route delivers its bytes, the retained decoded output is bounded by the natural-source contract, never by the smaller ordinary media ceiling.
pub const fn natural_decode_contract(admitted: semio_framework::ToolExecutionContract) -> semio_framework::ToolExecutionContract {
    let mut contract = admitted;
    if contract.max_output_bytes < NATURAL_SOURCE_TOOL_CONTRACT.max_output_bytes { contract.max_output_bytes = NATURAL_SOURCE_TOOL_CONTRACT.max_output_bytes; }
    contract
}

/// ✅ Checks the purpose-bound request metadata before the paged decoder receives its source.
pub fn admits_paged_natural_request(
    tool_id: &str, schema: &str, contract: semio_framework::ToolExecutionContract, raw_wire_bytes: usize,
) -> bool {
    tool_id == NATURAL_SOURCE_TOOL_ID && schema == NATURAL_SOURCE_TOOL_SCHEMA
        && contract == NATURAL_SOURCE_TOOL_CONTRACT && raw_wire_bytes == 0
}

/// 🧭️ Owned input for an app-defined implementation of a framework-reserved route. The runtime
/// selects the exact owner/factory/tool/schema proof before constructing this value.
#[derive(semio_framework_value::RetireOwned)]
pub enum ArtifactReservedToolInput {
    Action { args: Option<DslValue>, interaction: store::os_store::snapshot_read::SnapshotRead<protocol::InteractionState> },
    Media { port: String, media: Media },
    OriginalPicker { input: Box<semio_plugin_decl_media::original_media::RawMediaInput> },
    NaturalPaged { port: String, source: semio_plugin_decl_media::original_media::natural_source::NaturalFilePagedSource, args: Option<Vec<u8>>, notice: semio_plugin_decl_media::original_media::natural_source::NaturalFileNoticeSlot },
}

/// 🧊️ Immutable app state plus an owned reserved-route input. Implementations only construct a
/// persistent job here; producer work belongs in that job's bounded `step` calls.
pub struct ArtifactReservedToolJobRequest<A: ArtifactApp> {
    /// 🌐️ Original picker authority bound to the mounted actor instance.
    pub original_host: Option<semio_plugin_actor_host::RetainedOriginalHost>,
    pub source_binding: semio_framework::action_bus::OriginalToolSourceBinding,
    pub retained:RetainedCloneGrant,
    pub controller_id: String,
    pub tool_id: String,
    pub payload_schema_id: String,
    pub contract: semio_framework::ToolExecutionContract,
    pub app_instance_id: u32,
    /// 🌐️ Caller-selected ephemeral presentation axes, when a host context is present.
    pub ui_axes: Option<(Locale, Terminology)>,
    pub parent_document_id: String,
    pub canonical_base_revision: [u8; 32],
    pub authoring_seed: String,
    pub snapshot: std::sync::Arc<A::Snapshot>,
    /// 🧾️ Exact immutable store authority for retained reserved-route source traversal.
    pub snapshot_read: store::os_store::snapshot_read::SnapshotRead<A::Snapshot>,
    pub config: std::sync::Arc<A::Config>,
    pub window_config: Option<semio_plugin_window_config::WindowConfigAuthority>,
    pub history: std::sync::Arc<HistoryView>,
    /// 🧩️ The parent's composed children, the same view `ArtifactView` hands the synchronous
    /// `A::import_media`. A composing app's LIVE scene is its children, not its own snapshot
    /// (sequence's steps live on the `content` Flow child), and the mounted route builds the emit
    /// exclusively from the resumable job — so without this a composed app could not write a
    /// resumable importer at all and every delivery died `interactive-job.missing-reserved-builder`
    /// (ticket 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP, media §8). Cheap to clone
    /// (`Option<Arc<ChildContentRoot>>`); a job releases it as soon as it has decoded.
    pub children: ChildContentView,
    pub raw_wire: Vec<u8>,
    /// 📐️ What the document takes at `canonical_base_revision`, measured for a file action only.
    pub extent: Option<crate::DocumentExtent>,
    pub input: Option<ArtifactReservedToolInput>,
    pub completion: ArtifactToolCompletion<A>,
}
#[path="../🎟️request/♻️reserved/🦀️.rs"]
mod reserved_request_retirement;
#[path="../🎟️request/🏭️reserved/🦀️.rs"]
mod reserved_work;
pub use reserved_work::{ArtifactReservedWork,ArtifactReservedRequestJob,admit_reserved_work};

/// 📬️ Completed document mutations paired with their ephemeral output.
pub(super) type ArtifactToolEmission<A> = (ArtifactMutationOutcome<<A as ArtifactApp>::Mutation, <A as ArtifactApp>::ConfigMutation, <A as ArtifactApp>::DraftMutation>, EphemeralEmit<A>);

pub use semio_plugin_original_job_ownership::{ArtifactReservedJob,ArtifactReservedToolJob,ArtifactReservedToolJobState};
