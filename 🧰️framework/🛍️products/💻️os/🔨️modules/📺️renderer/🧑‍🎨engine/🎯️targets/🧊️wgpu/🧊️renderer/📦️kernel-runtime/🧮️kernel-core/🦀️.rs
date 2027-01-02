//! 🧮️ Kernel core: sequence authority, job progress presentation, turn budget, extension index, requests and close submissions.
use semio_ui_contract_validation::{UiDocumentLimits};
use super::*;

//#region 🎠️KernelRuntime
#[derive(Default)]
pub struct RendererSequenceAuthority {
    pub committed: u64,
    pub reserved: Option<u64>,
    pub exhausted: bool,
}

impl RendererSequenceAuthority {
    pub fn try_reserve(&mut self) -> Result<u64, String> {
        if self.exhausted || self.reserved.is_some() {
            return Err("renderer sequence authority is exhausted or reserved".to_string());
        }
        let generation = self.committed.checked_add(1).filter(|generation| *generation != 0).ok_or_else(|| "renderer sequence authority is permanently exhausted".to_string())?;
        self.reserved = Some(generation);
        Ok(generation)
    }

    pub fn commit(&mut self, generation: u64) -> Result<(), String> {
        if self.reserved != Some(generation) || self.committed.checked_add(1) != Some(generation) {
            return Err("renderer sequence reservation is stale".to_string());
        }
        self.reserved = None;
        self.committed = generation;
        self.exhausted = generation == u64::MAX;
        Ok(())
    }

    pub fn rollback(&mut self, generation: u64) {
        if self.reserved == Some(generation) {
            self.reserved = None;
        }
    }
}

pub struct RendererSequenceReservation {
    generation: u64,
    active: bool,
}

impl RendererSequenceReservation {
    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn commit(mut self) -> Result<u64, String> {
        let mut authority = renderer_sequence_authority().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        authority.commit(self.generation)?;
        self.active = false;
        Ok(self.generation)
    }
}

impl Drop for RendererSequenceReservation {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        let mut authority = renderer_sequence_authority().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        authority.rollback(self.generation);
    }
}

fn renderer_sequence_authority() -> &'static Mutex<RendererSequenceAuthority> {
    static AUTHORITY: OnceLock<Mutex<RendererSequenceAuthority>> = OnceLock::new();
    AUTHORITY.get_or_init(|| Mutex::new(RendererSequenceAuthority::default()))
}

pub fn reserve_seq() -> Result<RendererSequenceReservation, String> {
    let mut authority = renderer_sequence_authority().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let generation = authority.try_reserve()?;
    Ok(RendererSequenceReservation { generation, active: true })
}

pub const JOB_PROGRESS_PRESENTATION_CAPACITY: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JobProgressPresentationState {
    Vacant,
    Reserved,
    Ready,
    CheckedOut,
    Presented,
}

#[derive(Clone, Copy, Debug)]
struct JobProgressPresentationSlot {
    pub epoch: u64,
    admission_sequence: u64,
    state: JobProgressPresentationState,
    pub identity: JobProgressIdentity,
    kind: JobProgressKind,
    pub applied_progress: u64,
}

impl JobProgressPresentationSlot {
    fn vacant() -> Self {
        Self {
            epoch: 0,
            admission_sequence: 0,
            state: JobProgressPresentationState::Vacant,
            identity: JobProgressIdentity { actor: ActorId(0), job: 0, operation: 0, base_revision: 0, generation: 0, step_sequence: 0, preview_sequence: 0 },
            kind: JobProgressKind::Yield,
            applied_progress: 0,
        }
    }
}

/// 🔌️ The inversion seam of the lease: the kernel pool installs how a presented progress token is handed back to the pool, so this file never names the pool's client.
pub type JobProgressAcknowledge = fn(JobProgressPresentationToken) -> bool;

pub struct JobProgressPresentationBridge {
    pub slots: [JobProgressPresentationSlot; JOB_PROGRESS_PRESENTATION_CAPACITY],
    reserve_cursor: usize,
    next_admission_sequence: u64,
    acknowledge: Option<JobProgressAcknowledge>,
}

impl JobProgressPresentationBridge {
    #[cfg(any(test, feature = "testkit"))]
    pub fn slot_identity(&self, index: usize) -> JobProgressIdentity {
        self.slots[index].identity
    }

    pub fn new() -> Self {
        Self { slots: [JobProgressPresentationSlot::vacant(); JOB_PROGRESS_PRESENTATION_CAPACITY], reserve_cursor: 0, next_admission_sequence: 1, acknowledge: None }
    }

    pub fn install_acknowledge(&mut self, acknowledge: JobProgressAcknowledge) {
        self.acknowledge = Some(acknowledge);
    }

    pub fn reserve(&mut self, identity: JobProgressIdentity, kind: JobProgressKind, applied_progress: u64) -> Option<JobProgressPresentationToken> {
        let index = (0..JOB_PROGRESS_PRESENTATION_CAPACITY)
            .map(|offset| (self.reserve_cursor + offset) % JOB_PROGRESS_PRESENTATION_CAPACITY)
            .find(|index| self.slots[*index].state == JobProgressPresentationState::Vacant && self.slots[*index].epoch != u64::MAX)?;
        let admission_sequence = self.next_admission_sequence;
        self.next_admission_sequence = self.next_admission_sequence.checked_add(1)?;
        let slot = &mut self.slots[index];
        slot.epoch = slot.epoch.checked_add(1)?;
        slot.admission_sequence = admission_sequence;
        slot.state = JobProgressPresentationState::Reserved;
        slot.identity = identity;
        slot.kind = kind;
        slot.applied_progress = applied_progress;
        self.reserve_cursor = (index + 1) % JOB_PROGRESS_PRESENTATION_CAPACITY;
        Some(JobProgressPresentationToken { index, epoch: slot.epoch })
    }

    pub fn publish(&mut self, token: JobProgressPresentationToken) -> bool {
        let Some(slot) = self.slots.get_mut(token.index) else { return false };
        if slot.epoch != token.epoch || slot.state != JobProgressPresentationState::Reserved {
            return false;
        }
        slot.state = JobProgressPresentationState::Ready;
        true
    }

    pub fn cancel(&mut self, token: JobProgressPresentationToken) -> bool {
        let Some(slot) = self.slots.get_mut(token.index) else { return false };
        if slot.epoch != token.epoch || !matches!(slot.state, JobProgressPresentationState::Reserved | JobProgressPresentationState::Ready) {
            return false;
        }
        slot.state = JobProgressPresentationState::Vacant;
        true
    }

    pub fn can_cancel(&self, token: JobProgressPresentationToken) -> bool {
        self.slots.get(token.index).is_some_and(|slot| slot.epoch == token.epoch && matches!(slot.state, JobProgressPresentationState::Reserved | JobProgressPresentationState::Ready))
    }

    pub fn take(&mut self) -> Option<JobProgressPresentationLease> {
        let index = self.oldest_ready_index()?;
        let slot = &mut self.slots[index];
        slot.state = JobProgressPresentationState::CheckedOut;
        Some(JobProgressPresentationLease { token: JobProgressPresentationToken { index, epoch: slot.epoch }, kind: slot.kind, applied_progress: slot.applied_progress, terminal: false, acknowledge: self.acknowledge })
    }

    fn oldest_ready_index(&self) -> Option<usize> {
        self.slots.iter().enumerate().filter(|(_, slot)| slot.state == JobProgressPresentationState::Ready).min_by_key(|(_, slot)| slot.admission_sequence).map(|(index, _)| index)
    }

    pub fn return_lease(&mut self, token: JobProgressPresentationToken) -> bool {
        let Some(slot) = self.slots.get_mut(token.index) else { return false };
        if slot.epoch != token.epoch || slot.state != JobProgressPresentationState::CheckedOut {
            return false;
        }
        slot.state = JobProgressPresentationState::Ready;
        true
    }

    pub fn presented(&mut self, token: JobProgressPresentationToken) -> bool {
        let Some(slot) = self.slots.get_mut(token.index) else { return false };
        if slot.epoch != token.epoch || slot.state != JobProgressPresentationState::CheckedOut {
            return false;
        }
        slot.state = JobProgressPresentationState::Presented;
        true
    }

    pub fn release_presented(&mut self, token: JobProgressPresentationToken) -> bool {
        let Some(slot) = self.slots.get_mut(token.index) else { return false };
        if slot.epoch != token.epoch || slot.state != JobProgressPresentationState::Presented {
            return false;
        }
        slot.state = JobProgressPresentationState::Vacant;
        true
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.slots.iter().all(|slot| slot.state == JobProgressPresentationState::Vacant)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JobProgressPresentationToken {
    pub index: usize,
    pub epoch: u64,
}

pub struct JobProgressPresentationLease {
    pub token: JobProgressPresentationToken,
    kind: JobProgressKind,
    pub applied_progress: u64,
    pub terminal: bool,
    acknowledge: Option<JobProgressAcknowledge>,
}

impl JobProgressPresentationLease {
    pub fn visual(&self) -> (JobProgressKind, u64) {
        (self.kind, self.applied_progress)
    }

    pub fn acknowledge_presented(&mut self) -> bool {
        if self.terminal {
            return false;
        }
        let admitted = self.acknowledge.is_some_and(|acknowledge| acknowledge(self.token));
        self.terminal = admitted;
        admitted
    }
}

impl Drop for JobProgressPresentationLease {
    fn drop(&mut self) {
        if !self.terminal {
            let returned = job_progress_presentation_bridge().lock().expect("job progress presentation bridge lock").return_lease(self.token);
            assert!(std::thread::panicking()||(returned), "job-progress presentation lease must return to its exact generation slot");
        }
    }
}

pub fn job_progress_presentation_bridge() -> &'static Mutex<JobProgressPresentationBridge> {
    static BRIDGE: OnceLock<Mutex<JobProgressPresentationBridge>> = OnceLock::new();
    BRIDGE.get_or_init(|| Mutex::new(JobProgressPresentationBridge::new()))
}

pub fn install_job_progress_acknowledge(acknowledge: JobProgressAcknowledge) {
    job_progress_presentation_bridge().lock().expect("job progress presentation bridge lock").install_acknowledge(acknowledge);
}

pub fn take_job_progress_presentation() -> Option<JobProgressPresentationLease> {
    job_progress_presentation_bridge().lock().expect("job progress presentation bridge lock").take()
}

pub fn next_seq() -> Result<u64, String> {
    reserve_seq()?.commit()
}

/// 🧾️ Decodes one actor turn back into the kernel's shape. A turn that painted nothing crosses
/// with EMPTY `ui_patches` bytes — the plugin-host bridge (`🧵️shard`'s `to_actor_turn_result`)
/// publishes a transport token only for a non-empty patch owner — so empty bytes are the empty
/// owner, never a malformed token.
pub fn decode_actor_turn_result(result: &semio_framework_actor::TurnResult, session: u64) -> Result<TurnResult, String> {
    let status = match &result.status {
        semio_framework_actor::TurnStatus::Idle => semio_framework::kernel::TurnStatus::Idle,
        semio_framework_actor::TurnStatus::MoreWork => semio_framework::kernel::TurnStatus::MoreWork,
        semio_framework_actor::TurnStatus::CheckpointReady { checkpoint } => semio_framework::kernel::TurnStatus::CheckpointReady { checkpoint: checkpoint.clone() },
        semio_framework_actor::TurnStatus::Faulted { detail } => semio_framework::kernel::TurnStatus::Faulted(detail.clone()),
        status => return Err(format!("kernel: unexpected job status in reactor turn: {status:?}")),
    };
    Ok(TurnResult {
        retained_receipt: result.retained_receipt,
        ui_patches: if result.ui_patches.is_empty() {
            semio_framework::kernel::UiTurnPatches::default()
        } else {
            semio_framework::kernel::UiTurnPatchTransportLease::try_from_token(&result.ui_patches, session)
                .map_err(|error| format!("kernel: decode ui patch transport: {error}"))?
                .take_owner()
                .map_err(|_| "kernel: turn patch transport lease lost its exact owner".to_string())?
        },
        effects: serde_json::from_slice(&result.effects).map_err(|error| format!("kernel: decode effects: {error}"))?,
        presence: Vec::new(),
        next_wake: result.next_wake,
        status,
        fuel_used: result.usage.fuel,
        command_ingress: serde_json::from_slice(&result.command_ingress).map_err(|error| format!("kernel: decode command ingress: {error}"))?,
        cold_pair_ingress: result.cold_pair_ingress.clone(),
        lifecycle_receipt: result.lifecycle_receipt,
        ui_patch_receipt: result.ui_patch_receipt,
    })
}

/// ⛽️ One generous constant turn budget until the DRR scheduler threads a real per-lane one
/// through (the `reactor::poll` turn-budget; host jobs are funded by the Kernel-issued actor grant).
pub const TURN_BUDGET: semio_renderer_wgpu_host_base::RendererTurnLimits = semio_renderer_wgpu_host_base::RendererTurnLimits { fuel: 50_000_000, deadline_us: 100_000, max_effects: 64, max_patch_bytes: 1 << 20, max_frames: 8 };

/// 🎟️ The retained grant one job-replay-log step is funded with: the pages, copy, capacity and release of one operation's state and output payloads (the declared actor bridge grant), shared by the pool and the retained-state recovery close.
pub const JOB_REPLAY_STEP_GRANT: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: semio_framework_actor::JOB_REPLAY_PROCESS_PAGE_CAPACITY,
    maximum_copy_bytes: 2 * semio_framework_job_payload::JOB_PAYLOAD_OPERATION_BYTES,
    maximum_capacity_bytes: 2 * semio_framework_job_payload::JOB_PAYLOAD_OPERATION_BYTES,
    maximum_release_bytes: 2 * semio_framework_job_payload::JOB_PAYLOAD_OPERATION_BYTES,
    maximum_depth: 64,
};

/// ⏳️ terra-kernel-loop: same tripwire shape as `scale_bench`'s own `PUMP_OUTCOME_TIMEOUT` —
/// how long `run_turn`'s tick loop waits for a granted turn's `ShardOutcome` before giving up.
pub const RUN_TURN_OUTCOME_TIMEOUT: Duration = Duration::from_secs(5);

/// ⏳️ How long one [`KernelPoolState::run_turn`] request keeps settling a guest that COMPLETED its turn
/// answering `MoreWork`: past it the guest is handed back settled-as-far-as-it-got, never mid-call. A
/// guest preempted MID-call is never bounded by wall-clock time: it yields its slice to the other
/// actors ([`KernelPoolState::yield_slice`]) and only an explicit cancel ends it
/// ([`KernelPoolState::turn_cancelled`]).
pub const RUN_TURN_SETTLE_BUDGET: Duration = Duration::from_secs(30);

/// ⚖️ How many queued requests of other instances run between two slices of a mid-flight turn — the
/// fairness contract's `requestsBetweenSlices` (`🧑‍🎨engine/🧫️fixtures/🧵️kernel-pool-future` `turnFairness`); a
/// slice itself is [`TURN_BUDGET`]'s fuel and wall.
pub const TURN_REQUESTS_BETWEEN_SLICES: usize = 1;

/// 🧩️ How many compiled components the kernel keeps for reuse by content hash — a reopened kind, a second
/// window of one app — before the oldest is dropped (its live instances keep their own handle).
pub const COMPILED_COMPONENT_CAPACITY: usize = 8;

/// 🧪️ How many mid-flight turns their owners cancelled in this test process ([`KernelPoolState::retire_cancelled_turn`]).
#[cfg(any(test, feature = "testkit"))]
pub static CANCELLED_KERNEL_TURNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// 🤫️ Consecutive continuation turns that carried nothing after which [`KernelPoolState::run_turn`]
/// stops settling a guest that still answers `MoreWork`: that guest is waiting on a host round trip
/// no empty turn delivers. Derived exactly like the React host's `PLUGIN_UI_QUIESCENT_CONTINUATIONS`
/// (`🔌️PluginRuntime/🟦️.tsx`) — the patch pages one surface may take
/// (`max_patch_bytes / max_text_bytes`, `🖱️ui/🧬️contract/🛡️limits`) times its continuation batch of 8.
/// 🧵️ The turns one continuation takes: every owed event (a lifecycle ACK, a typed-operation ACK)
/// on a turn of its own — a guest left owning ingress by the first must not receive the second in
/// the same grant — or one empty-event turn for a guest that only answered `MoreWork`.
pub fn run_turn_continuation_turns(continuation: Option<Vec<Event>>) -> std::collections::VecDeque<Vec<Event>> {
    match continuation {
        None => std::collections::VecDeque::new(),
        Some(events) if events.is_empty() => std::collections::VecDeque::from([Vec::new()]),
        Some(events) => events.into_iter().map(|event| vec![event]).collect(),
    }
}

pub fn run_turn_quiescent_continuations() -> usize {
    let limits = UiDocumentLimits::default();
    limits.max_patch_bytes.div_ceil(limits.max_text_bytes) * 8
}

/// 🧵️ P1e (INTERACTIVE-JOB-RUNTIME-REFACTOR, one-pool-worker-runtime): sized from
/// `semio_framework_async::worker_count_for` — the SAME formula [`crate::renderer_worker_pool`]
/// itself sizes its one process-wide `WorkerPool` from — rather than a fresh ad-hoc formula,
/// keeping "no component sizes itself per-CPU" true even though a shard count is minted before
/// the pool object itself is touched here (`ShardExecutor` count, not thread count — shards are a
/// pure scheduling/affinity unit post-P1c, never a thread per shard). `available_parallelism()`
/// failing (rare; a sandboxed/exotic host) falls back to `4` cores' worth of shards rather than
/// faulting the kernel pool task before it can start.
pub fn native_shard_count() -> u16 {
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    semio_framework_async::worker_count_for(semio_framework_async::ProcessKind::InteractiveNative, cores) as u16
}

//#region 🔖️ExtensionIndex
/// 🧩️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (terra-extension-activation): the descriptor-driven
/// source of truth for "which extensions activate alongside plugin X" — `📓️design-unified.md`
/// §M6. Embedded at COMPILE time via `include_str!` (never a runtime path lookup into `🤖️
/// generated/**`, which is gitignored and has no stable runtime location once packaged) — the
/// same registry `🖥️hosts/🦀️.rs` a few lines above this module already mounts as real Rust source,
/// just read as data here instead of compiled as code. READ-ONLY: this file is `🤖️generated/**`,
/// registrar-owned; never edited by this packet.


/// 🧩️ The handful of fields this host actually needs out of one registry entry — every other
/// field (`hashes`, `dependsOn`, `activationEvents`, …) is irrelevant to activation and left
/// unparsed (serde ignores unknown JSON fields by default).
#[derive(serde::Deserialize)]
struct PluginDescriptorJson {
    #[serde(rename = "pluginId")]
    plugin_id: String,
    role: String,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    extends: Option<String>,
}

/// 🧩️ One extension's activation-relevant identity — `extension_id`/`package` are the SAME
/// string (the extension crate's own `pluginId`, deliberately distinct from its parent's
/// `PackageId` — see `activate_extensions_of`'s own doc for why this matters for package-wide
/// quarantine isolation). `capability_requests` mirrors the registry's `capabilities` array
/// verbatim as unscoped [`CapabilityGrant`]s (`scope: None` — this host has no capability broker
/// populating scopes for ANY actor kind yet, extension or plugin).
#[derive(Clone)]
pub struct ExtensionRecord {
    pub extension_id: String,
    pub package: PackageId,
    pub capability_requests: Vec<CapabilityGrant>,
}

impl ExtensionRecord {
    /// 🧩️ The activation identity of a runtime-installed extension: package and extension id are the same string and `capabilities` are the capability names its package manifest requests, as unscoped requests (`scope: None`) — the web registry's own `manifest.caps` of an extension. They are only REQUESTS: activation grants the intersection with the host's own grants, never more.
    pub fn installed(extension_id: &str, capabilities: &[String]) -> Self {
        Self { extension_id: extension_id.to_string(), package: PackageId(extension_id.to_string()), capability_requests: capabilities.iter().map(|capability| CapabilityGrant { capability: capability.clone(), scope: None }).collect() }
    }
}

/// 🧩️ `by_parent[plugin_id]` = every installed extension whose descriptor `extends == plugin_id`
/// — exactly the "descriptors carry `extends`... zero special-casing" design requirement.
pub struct ExtensionIndex {
    by_parent: HashMap<String, Vec<ExtensionRecord>>,
}

impl ExtensionIndex {
    fn load() -> Self {
        let mut by_parent: HashMap<String, Vec<ExtensionRecord>> = HashMap::new();
        let entries=crate::plugin_catalog::plugin_catalog_v1().plugins.iter().cloned();
        for entry in entries {
            if entry.role != "extension" {
                continue;
            }
            let Some(parent) = entry.extends else { continue };
            let record = ExtensionRecord { extension_id: entry.plugin_id.clone(), package: PackageId(entry.plugin_id), capability_requests: entry.capabilities.into_iter().map(|capability| CapabilityGrant { capability, scope: None }).collect() };
            by_parent.entry(parent).or_default().push(record);
        }
        Self { by_parent }
    }
}

/// 🧩️ Parsed once, lazily — the registry JSON is fixed at compile time (`include_str!`), so
/// there is nothing to invalidate or re-read across the process's lifetime.
pub fn extensions_of(plugin_id: &str) -> &'static [ExtensionRecord] {
    static INDEX: OnceLock<ExtensionIndex> = OnceLock::new();
    INDEX.get_or_init(ExtensionIndex::load).by_parent.get(plugin_id).map(Vec::as_slice).unwrap_or(&[])
}

/// 🧩️ Mirrors `program_bridge::load_wasm_plugins`'s own "first `.wasm` file directly inside the
/// plugin's own directory" convention — kept as a small local helper rather than importing that
/// module's version, which is embedded inside its own `find`-style closure, not a reusable fn.
pub async fn find_wasm_artifact(dir:&std::path::Path)->Result<Option<semio_os_services_native_io::OriginalSuppliedNativePath>,crate::RendererSourceIoError>{crate::find_renderer_wasm_path(dir).await}
//#endregion 🔖️ExtensionIndex

//#region 🔖️Requests/Outcomes
#[path="🐣️create-app/🎟️source/🦀️.rs"]
mod create_app_source;
pub use create_app_source::{CreateAppBorrowed,CreateAppRequestOwner,CreateAppSourceFailure,CreateAppSourceFailureKind,open_create_app_source};

#[path = "📥️original-media.rs"]
mod queued_original_media;
use queued_original_media::QueuedOriginalMedia;
use semio_framework::kernel::ActorInstanceOpenPurpose;

/// 🎟️ Checks bounded launch intent metadata before accepting a CreateApp request.
pub fn valid_instance_open_purpose(purpose: &ActorInstanceOpenPurpose) -> bool {
    match purpose {
        ActorInstanceOpenPurpose::Ordinary => true,
        ActorInstanceOpenPurpose::NaturalSource { declaration, extent } =>
            queued_original_media::valid_natural_declaration(declaration, *extent),
    }
}

/// 📞️ What a queued call event is: an inbound `Event::Request` from the shell instance `origin` (its capability rides `message_endpoint`, its payload `message_payload`), or the `Event::Completed` answer to a request this actor made (its pack bytes ride `message_payload`).
#[derive(Clone)]
pub enum QueuedCallRole {
    Request { origin: String },
    CompletedOk,
    CompletedFault,
}

#[derive(Clone, Copy)]
pub enum QueuedKernelEventKind {
    SurfaceVisible,
    SurfaceHidden,
    StagedFormRequested,
    MessageShell,
    MessageBackbone,
    OriginalMedia,
    Call,
}

pub struct QueuedKernelEvent {
    pub kind: Option<QueuedKernelEventKind>,
    pub surface: Option<String>,
    pub surface_body_key: Option<String>,
    pub surface_view_state: Option<Vec<u8>>,
    pub staged_instance: Option<u32>,
    pub staged_request: Option<Vec<u8>>,
    pub message_endpoint: Option<String>,
    pub message_payload: Option<Vec<u8>>,
    original_media: Option<QueuedOriginalMedia>,
    call: Option<(u64, QueuedCallRole)>,
}

impl QueuedKernelEvent {
    /// 🧪️ A surface-visible event holding only `surface` (no body key, no view state), as the queue-shutdown law drains it unit by unit.
    pub fn surface_only(surface: String) -> Self {
        Self { kind: Some(QueuedKernelEventKind::SurfaceVisible), surface: Some(surface), surface_body_key: None, surface_view_state: None, staged_instance: None, staged_request: None, message_endpoint: None, message_payload: None, original_media: None, call: None }
    }

    fn hidden_surface_matches(instance: u32, surface: &String) -> bool {
        instance != 0
            && surface.capacity() <= ui_contract::UI_TEXT_MAX_BYTES
            && ui_contract::UiText::try_from_str(surface).is_some()
            && surface.split_once(':').is_some_and(|(prefix, name)| {
                !prefix.is_empty() && !prefix.starts_with('0') && !name.is_empty()
                    && prefix.bytes().all(|byte| byte.is_ascii_digit())
                    && prefix.parse::<u32>().ok() == Some(instance)
            })
    }

    /// 🪟️ Takes one exact-instance hide without a temporary collection, returning refusal custody intact.
    pub fn try_from_hidden_surface(instance: u32, surface: String) -> Result<Self, String> {
        if !Self::hidden_surface_matches(instance, &surface) { return Err(surface); }
        Ok(Self { kind: Some(QueuedKernelEventKind::SurfaceHidden), surface: Some(surface), surface_body_key: None, surface_view_state: None, staged_instance: None, staged_request: None, message_endpoint: None, message_payload: None, original_media: None, call: None })
    }

    /// 🪟️ Admits a hide only for the exact exchange instance and bounded surface owner.
    pub fn try_from_events_for_instance(instance: u32, mut events: Vec<Event>) -> Result<Self, RejectedKernelEvents> {
        if let [Event::SurfaceHidden { surface }] = events.as_slice() {
            if !Self::hidden_surface_matches(instance, surface) { return Err(RejectedKernelEvents { events: events.into() }); }
            let Event::SurfaceHidden { surface } = events.pop().expect("one hidden event") else { unreachable!() };
            return Ok(Self::try_from_hidden_surface(instance, surface).unwrap_or_else(|_| unreachable!("borrowed hide was already validated")));
        }
        Self::try_from_events(events)
    }

    pub fn try_from_events(events: Vec<Event>) -> Result<Self, RejectedKernelEvents> {
        let mut events = std::collections::VecDeque::from(events);
        if events.len() != 1 {
            return Err(RejectedKernelEvents { events });
        }
        match events.pop_front().expect("one queued event is present") {
            Event::SurfaceVisible { surface, body_key, view_state } => {
                Ok(Self { kind: Some(QueuedKernelEventKind::SurfaceVisible), surface: Some(surface), surface_body_key: Some(body_key), surface_view_state: Some(view_state), staged_instance: None, staged_request: None, message_endpoint: None, message_payload: None, original_media: None, call: None })
            }
            Event::StagedFormRequested { instance, surface, body_key, request } => {
                Ok(Self { kind: Some(QueuedKernelEventKind::StagedFormRequested), surface: Some(surface), surface_body_key: Some(body_key), surface_view_state: None, staged_instance: Some(instance), staged_request: Some(request), message_endpoint: None, message_payload: None, original_media: None, call: None })
            }
            Event::Message { source: MessageEndpoint::Shell { instance }, payload } if !payload.is_empty() && payload.len() <= semio_plugin::document_backbone_binding::DOCUMENT_BACKBONE_BINDING_CONTROL_MAXIMUM_BYTES => {
                Ok(Self { kind: Some(QueuedKernelEventKind::MessageShell), surface: None, surface_body_key: None, surface_view_state: None, staged_instance: None, staged_request: None, message_endpoint: Some(instance.0), message_payload: Some(payload), original_media: None, call: None })
            }
            Event::Message { source: MessageEndpoint::Backbone { uri }, payload } if !payload.is_empty() && payload.len() <= store_sync::os_store::backbone::BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES => {
                Ok(Self { kind: Some(QueuedKernelEventKind::MessageBackbone), surface: None, surface_body_key: None, surface_view_state: None, staged_instance: None, staged_request: None, message_endpoint: Some(uri), message_payload: Some(payload), original_media: None, call: None })
            }
            Event::Request { req, from: MessageEndpoint::Shell { instance }, capability, payload } if !capability.is_empty() => {
                Ok(Self { kind: Some(QueuedKernelEventKind::Call), surface: None, surface_body_key: None, surface_view_state: None, staged_instance: None, staged_request: None, message_endpoint: Some(capability), message_payload: Some(payload), original_media: None, call: Some((req.0, QueuedCallRole::Request { origin: instance.0 })) })
            }
            Event::Completed { req, result } => {
                let (role, payload) = match result {
                    semio_framework::kernel::RequestOutcome::Ok(bytes) => (QueuedCallRole::CompletedOk, bytes),
                    semio_framework::kernel::RequestOutcome::Err(bytes) => (QueuedCallRole::CompletedFault, bytes),
                };
                Ok(Self { kind: Some(QueuedKernelEventKind::Call), surface: None, surface_body_key: None, surface_view_state: None, staged_instance: None, staged_request: None, message_endpoint: None, message_payload: Some(payload), original_media: None, call: Some((req.0, role)) })
            }
            rejected => {
                events.push_front(rejected);
                Err(RejectedKernelEvents { events })
            }
        }
    }

    /// 🎛️ Keeps the actor's original-media continuation on the host's bounded poll lane.
    pub fn is_original_media(&self) -> bool { self.original_media.is_some() }

    pub fn try_from_original_media(instance: u32, event: Event) -> Result<Self, RejectedKernelEvents> {
        let same_instance = match &event {
            Event::OriginalMediaControl(control) => control.loan.instance_id == instance,
            Event::NaturalSourcePrepare(prepare) => prepare.instance_id == instance,
            Event::NaturalSourceControl(control) => control.loan.instance_id == instance,
            Event::FolderArchiveLoad(load) => load.instance == instance,
            Event::MountedDownloadControl(control) => control.instance == instance,
            Event::CommandIngressPage { cursor, .. } => cursor.instance == instance,
            Event::Wake => instance != 0,
            _ => false,
        };
        let original_media = if same_instance { QueuedOriginalMedia::admit(event) } else { Err(event) }
            .map_err(|event| RejectedKernelEvents { events: [event].into() })?;
        Ok(Self { kind: Some(QueuedKernelEventKind::OriginalMedia), surface: None, surface_body_key: None,
            surface_view_state: None, staged_instance: None, staged_request: None, message_endpoint: None,
            message_payload: None, original_media: Some(original_media), call: None })
    }

    pub fn into_event(mut self) -> Event {
        match self.kind.take().expect("queued event kind is present") {
            QueuedKernelEventKind::OriginalMedia => self.original_media.take().expect("queued Original media is present").into_event(),
            QueuedKernelEventKind::SurfaceVisible => Event::SurfaceVisible {
                surface: self.surface.take().expect("queued surface-visible surface is present"),
                body_key: self.surface_body_key.take().expect("queued surface-visible body key is present"),
                view_state: self.surface_view_state.take().expect("queued surface-visible view state is present"),
            },
            QueuedKernelEventKind::SurfaceHidden => Event::SurfaceHidden { surface: self.surface.take().expect("queued surface-hidden surface is present") },
            QueuedKernelEventKind::StagedFormRequested => Event::StagedFormRequested {
                instance: self.staged_instance.take().expect("queued staged instance is present"),
                surface: self.surface.take().expect("queued staged surface is present"),
                body_key: self.surface_body_key.take().expect("queued staged body is present"),
                request: self.staged_request.take().expect("queued original staged request is present"),
            },
            QueuedKernelEventKind::Call => {
                let (req, role) = self.call.take().expect("queued call identity is present");
                let req = semio_framework::kernel::RequestId(req);
                let payload = self.message_payload.take().expect("queued call payload is present");
                match role {
                    QueuedCallRole::Request { origin } => Event::Request { req, from: MessageEndpoint::Shell { instance: semio_framework::kernel::PluginInstanceId(origin) }, capability: self.message_endpoint.take().expect("queued call capability is present"), payload },
                    QueuedCallRole::CompletedOk => Event::Completed { req, result: semio_framework::kernel::RequestOutcome::Ok(payload) },
                    QueuedCallRole::CompletedFault => Event::Completed { req, result: semio_framework::kernel::RequestOutcome::Err(payload) },
                }
            }
            QueuedKernelEventKind::MessageShell => Event::Message {
                source: MessageEndpoint::Shell { instance: semio_framework::kernel::PluginInstanceId(self.message_endpoint.take().expect("queued shell-message instance is present")) },
                payload: self.message_payload.take().expect("queued shell-message payload is present"),
            },
            QueuedKernelEventKind::MessageBackbone => {
                Event::Message { source: MessageEndpoint::Backbone { uri: self.message_endpoint.take().expect("queued backbone-message uri is present") }, payload: self.message_payload.take().expect("queued backbone-message payload is present") }
            }
        }
    }

    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        if let Some(original_media) = self.original_media.as_ref() {
            let (_, bytes) = original_media.credits();
            if bytes > maximum_bytes { return (false, 0, 0); }
            drop(self.original_media.take());
            self.kind = None;
            return (true, 1, bytes);
        }
        if let Some(length) = self.surface.as_ref().map(|surface| if matches!(self.kind, Some(QueuedKernelEventKind::SurfaceHidden)) { surface.capacity() } else { surface.len() }) {
            if length > maximum_bytes {
                return (false, 0, 0);
            }
            drop(self.surface.take().expect("queued surface-visible surface is present"));
            return (self.remaining_bytes() == 0, 1, length);
        }
        if let Some(length) = self.surface_body_key.as_ref().map(String::len) {
            if length > maximum_bytes {
                return (false, 0, 0);
            }
            drop(self.surface_body_key.take().expect("queued surface-visible body key is present"));
            return (self.remaining_bytes() == 0, 1, length);
        }
        if let Some(length) = self.surface_view_state.as_ref().map(Vec::len) {
            if length > maximum_bytes {
                return (false, 0, 0);
            }
            drop(self.surface_view_state.take().expect("queued surface-visible view state is present"));
            return (self.remaining_bytes() == 0, 1, length);
        }
        if let Some(bytes) = self.staged_request.as_ref().map(Vec::capacity) {
            if bytes > maximum_bytes { return (false, 0, 0); }
            drop(self.staged_request.take().expect("queued staged request backing is present"));
            self.staged_instance=None;
            return (self.remaining_bytes()==0,1,bytes);
        }
        if let Some(length) = self.message_endpoint.as_ref().map(String::len) {
            if length > maximum_bytes {
                return (false, 0, 0);
            }
            drop(self.message_endpoint.take().expect("queued message endpoint is present"));
            return (self.remaining_bytes() == 0, 1, length);
        }
        let Some(length) = self.message_payload.as_ref().map(Vec::len) else {
            self.kind = None;
            return (true, 0, 0);
        };
        if length > maximum_bytes {
            return (false, 0, 0);
        }
        drop(self.message_payload.take().expect("queued message payload is present"));
        self.kind = None;
        (true, 1, length)
    }

    fn credits(&self) -> (usize, usize) {
        if let Some(original_media) = self.original_media.as_ref() { return original_media.credits(); }
        (0, self.remaining_bytes())
    }

    fn remaining_bytes(&self) -> usize {
        self.surface.as_ref().map_or(0, |surface| if matches!(self.kind, Some(QueuedKernelEventKind::SurfaceHidden)) { surface.capacity() } else { surface.len() })
            + self.surface_body_key.as_ref().map_or(0, String::len)
            + self.surface_view_state.as_ref().map_or(0, Vec::len)
            + self.staged_request.as_ref().map_or(0, Vec::capacity)
            + self.message_endpoint.as_ref().map_or(0, String::len)
            + self.message_payload.as_ref().map_or(0, Vec::len)
    }
}

pub struct RejectedKernelEvents {
    pub events: std::collections::VecDeque<Event>,
}

impl RejectedKernelEvents {
    pub fn close_step(&mut self) -> (bool, usize) {
        let Some(event) = self.events.pop_front() else {
            return (true, 0);
        };
        drop(event);
        (self.events.is_empty(), 1)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

/// 🧩️ The wire schema of a LIVE extension activation: the DECLARED host plugin (`parent_plugin`, the extension's `extends`, as the web registry keys `extensionsByParent` by `dependsOn[0]`) and one live instance of that plugin the extension joins (its actor is linked to that parent actor, so closing the parent still takes it down; an instance of any other plugin is refused) and the extension's own activation identity — the same [`ExtensionRecord`] the startup cascade of `activate_extensions_of` reads from the generated registry, here supplied at runtime by the store door. The extension's wasm travels as the request's `CreateAppRequestOwner` (the one bounded, cancellable compile intake every native program uses).
#[derive(Clone)]
pub struct ExtensionActivation {
    pub parent_instance: u32,
    pub parent_plugin: String,
    pub extension: ExtensionRecord,
}

/// 📮️ The owned reply and pre-reserved close follow the actual create request.
#[derive(Default)]
pub struct ResponseState {
    pub result: Option<KernelOutcome>,
    pub waker: Option<Waker>,
    pub prepared_close: Option<KernelPreparedClose>,
}
#[derive(Default)]
pub struct ResponseSlot {
    pub state: Mutex<ResponseState>,
    pub abandoned: std::sync::atomic::AtomicBool,
}
impl ResponseSlot {
    /// 🛑️ Reports that the requester abandoned its original future.
    pub fn abandoned(&self) -> bool { self.abandoned.load(std::sync::atomic::Ordering::Acquire) }
    pub fn deliver(&self, outcome: KernelOutcome) {
        let waker = {
            let mut state = self.state.lock().expect("response slot lock");
            state.result = Some(outcome);
            state.waker.take()
        };
        if let Some(waker) = waker { waker.wake(); }
    }
}

pub enum KernelRequest {
    /// 🔍️ Checks the exact component before publishing a replacement without activating an app.
    PreflightComponent { owner: CreateAppRequestOwner, component_sha256: [u8; 32], expected_bytes: Option<u64>, generation: Option<Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>> },
    CreateApp {
        owner: CreateAppRequestOwner,
        purpose: ActorInstanceOpenPurpose,
        component_sha256: Option<[u8; 32]>,
        generation: Option<Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>>,
        close_preparation: Option<KernelClosePreparation>,
    },
    /// 🧩️ Activates a runtime-installed extension beside a live parent WITHOUT re-creating the parent; answered as `KernelOutcome::Created(instance)`, where `instance` is the extension's own instance id (its surfaces and its close address it like any app instance; `DestroyApp` retires it).
    ActivateExtension {
        owner: CreateAppRequestOwner,
        activation: ExtensionActivation,
        component_sha256: Option<[u8; 32]>,
        generation: Option<Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>>,
    },
    DestroyApp {
        owner: Arc<KernelCloseSubmission>,
    },
    /// 📡️ Non-command reactor events. Command bytes use [`KernelRequest::ExchangeCommands`]
    /// so the retained host batch lowers exactly one admitted page per turn.
    Exchange {
        instance: u32,
        event: QueuedKernelEvent,
    },
    /// 📨 Reserves ordered publication custody before dispatching one native query event.
    ExchangePublished {
        instance: u32,
        event: QueuedKernelEvent,
    },
    AdvanceRetained {
        instance: u32,
        surface: SurfaceId,
    },
    MountProductReplay {
        owner: MountedProductReplayRequest,
    },
    RetireProductReplay {
        owner: MountedProductReplayRequest,
    },
    RetireProductReplayRefusal {
        owner: RefusedProductReplay,
    },
    AdvanceProductReplay {
        instance: u32,
    },
    ExchangeCommands {
        instance: u32,
        driver: semio_framework::kernel::CommandBatchDriver,
    },
    CloseRejectedCommandBuild {
        key: u64,
        owner: semio_framework::kernel::RejectedCommandBuild,
    },
    CloseRejectedEvents {
        owner: RejectedKernelEvents,
    },
    CloseRealm {
        owner: Arc<KernelCloseSubmission>,
    },
    AcknowledgeJobProgress {
        token: JobProgressPresentationToken,
    },
}

/// ⚖️ Whether `request` may be served between two slices of a turn that is mid-flight on instance `busy`
/// (the fairness contract `🧑‍🎨engine/🧫️fixtures/🧵️kernel-turn-fairness`): every request of ANOTHER instance
/// that owns its outcome, and a new app; never one for the busy instance itself (its guest owns the next
/// call), never a close or a retained-rejection drain (their maintenance invariants hold only between
/// whole requests).
pub fn kernel_request_interleavable(request: &KernelRequest, busy: u32) -> bool {
    match request {
        KernelRequest::Exchange { instance, .. } | KernelRequest::ExchangePublished { instance, .. } | KernelRequest::AdvanceRetained { instance, .. } | KernelRequest::AdvanceProductReplay { instance } | KernelRequest::ExchangeCommands { instance, .. } => *instance != busy,
        KernelRequest::MountProductReplay { owner } | KernelRequest::RetireProductReplay { owner } => owner.instance != busy,
        KernelRequest::CreateApp { .. } | KernelRequest::PreflightComponent { .. } | KernelRequest::ActivateExtension { .. } | KernelRequest::AcknowledgeJobProgress { .. } => true,
        KernelRequest::DestroyApp { .. } | KernelRequest::CloseRealm { .. } | KernelRequest::RetireProductReplayRefusal { .. } | KernelRequest::CloseRejectedCommandBuild { .. } | KernelRequest::CloseRejectedEvents { .. } => false,
    }
}

impl KernelRequest {
    pub fn command_credits(&self) -> (usize, usize) {
        match self {
            Self::ExchangeCommands { driver, .. } => (driver.remaining_pages(), driver.remaining_bytes()),
            Self::CloseRejectedCommandBuild { owner, .. } => (owner.remaining_pages(), owner.remaining_bytes()),
            Self::ActivateExtension { .. } | Self::PreflightComponent { .. } => (0, 0),
            Self::CreateApp { purpose, .. } => (0, match purpose {
                ActorInstanceOpenPurpose::Ordinary => 0,
                ActorInstanceOpenPurpose::NaturalSource { declaration, .. } =>
                    queued_original_media::natural_declaration_bytes(declaration),
            }),
            Self::Exchange { event, .. } | Self::ExchangePublished { event, .. } => event.credits(),
            Self::AdvanceRetained { .. }
            | Self::MountProductReplay { .. }
            | Self::RetireProductReplay { .. }
            | Self::RetireProductReplayRefusal { .. }
            | Self::AdvanceProductReplay { .. }
            | Self::DestroyApp { .. }
            | Self::CloseRealm { .. }
            | Self::CloseRejectedEvents { .. }
            | Self::AcknowledgeJobProgress { .. } => (0, 0),
        }
    }
}

pub const KERNEL_CLOSE_SUBMISSION_CAPACITY: usize = 64;
pub const KERNEL_CLOSE_UNADMITTED: u8 = 0;
const KERNEL_CLOSE_ADMITTING: u8 = 1;
pub const KERNEL_CLOSE_READY: u8 = 2;
const KERNEL_CLOSE_SCHEDULED: u8 = 3;
const KERNEL_CLOSE_QUEUEING: u8 = 4;
pub const KERNEL_CLOSE_QUEUED: u8 = 5;
const KERNEL_CLOSE_COMPLETE: u8 = 6;
const KERNEL_CLOSE_FAULT: u8 = 7;
#[cfg(any(test, feature = "testkit"))]
const KERNEL_CLOSE_DISARMED: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelCloseStatus {
    AdmissionBlocked,
    Pending,
    Complete,
    Fault,
}

pub struct KernelCloseSubmissionRegistry {
    pub slots: Mutex<[Option<(u32, u64, Arc<KernelCloseSubmission>)>; KERNEL_CLOSE_SUBMISSION_CAPACITY]>,
}

impl KernelCloseSubmissionRegistry {
    pub fn new() -> Self {
        Self { slots: Mutex::new(std::array::from_fn(|_| None)) }
    }

    pub fn slot(instance: u32) -> usize {
        instance as usize % KERNEL_CLOSE_SUBMISSION_CAPACITY
    }

    fn try_insert(&self, instance: u32, generation: u64, owner: Arc<KernelCloseSubmission>) -> Result<(), Arc<KernelCloseSubmission>> {
        let Ok(mut slots) = self.slots.try_lock() else {
            return Err(owner);
        };
        let slot = &mut slots[Self::slot(instance)];
        if let Some((_, _, retained)) = slot {
            if retained.terminal_status().is_some() {
                let terminal = slot.take().expect("terminal kernel close submission is retained");
                drop(terminal);
            }
        }
        if slot.is_some() {
            return Err(owner);
        }
        *slot = Some((instance, generation, owner));
        Ok(())
    }

    fn try_remove(&self, instance: u32, generation: u64) -> bool {
        let Ok(mut slots) = self.slots.try_lock() else {
            return false;
        };
        let slot = &mut slots[Self::slot(instance)];
        if !matches!(slot, Some((retained_instance, retained_generation, _)) if *retained_instance == instance && *retained_generation == generation) {
            return false;
        }
        let terminal = slot.take().expect("exact terminal kernel close submission is retained");
        drop(terminal);
        true
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn contains(&self, instance: u32, generation: u64) -> bool {
        self.slots.try_lock().is_ok_and(|slots| matches!(&slots[Self::slot(instance)], Some((retained_instance, retained_generation, _)) if *retained_instance == instance && *retained_generation == generation))
    }
}

pub struct KernelCloseSubmission {
    pub instance: u32,
    pub realm: bool,
    pub generation: u64,
    pub queue: Arc<KernelRequestQueue>,
    pub pool: semio_framework_async::WorkerPool,
    pub registry: std::sync::Weak<KernelCloseSubmissionRegistry>,
    pub phase: std::sync::atomic::AtomicU8,
    pub retry_woken: std::sync::atomic::AtomicBool,
    pub reservation: Mutex<Option<KernelCloseReservation>>,
    pub completion_waker: Mutex<Option<Waker>>,
}

pub struct KernelCloseReservation {
    ticket: semio_framework_async::WorkerDeferredWakeTicket,
    _pool_use: Arc<semio_framework_async::WorkerPoolUse>,
}

/// 🎟️ Reserves the worker wake and pool custody before a temporary actor can activate.
pub struct KernelClosePreparation {
    queue: Arc<KernelRequestQueue>,
    pool: semio_framework_async::WorkerPool,
    registry: Arc<KernelCloseSubmissionRegistry>,
    generation: u64,
    reservation: Option<KernelCloseReservation>,
}

impl KernelClosePreparation {
    pub fn reserve(queue: Arc<KernelRequestQueue>, pool: semio_framework_async::WorkerPool, registry: Arc<KernelCloseSubmissionRegistry>, generation: u64) -> Result<Self, String> {
        let pool_use = pool.acquire_use().map_err(|_| "kernel: close pool unavailable".to_string())?;
        let ticket = pool.install_deferred_wake_partition().map_err(|_| "kernel: close wake reservation unavailable".to_string())?;
        Ok(Self { queue, pool, registry, generation, reservation: Some(KernelCloseReservation { ticket, _pool_use: pool_use }) })
    }

    /// 🪪️ Binds the reserved continuation to the exact instance before activation.
    pub fn bind(mut self, instance: u32) -> Result<KernelPreparedClose, Self> {
        let owner = Arc::new(KernelCloseSubmission {
            instance, realm: false, generation: self.generation, queue: self.queue.clone(), pool: self.pool.clone(),
            registry: Arc::downgrade(&self.registry),
            phase: std::sync::atomic::AtomicU8::new(KERNEL_CLOSE_ADMITTING),
            retry_woken: std::sync::atomic::AtomicBool::new(false),
            reservation: Mutex::new(self.reservation.take()),
            completion_waker: Mutex::new(None),
        });
        match self.registry.try_insert(instance, self.generation, owner.clone()) {
            Ok(()) => {
                owner.phase.store(KERNEL_CLOSE_READY, std::sync::atomic::Ordering::Release);
                Ok(KernelPreparedClose { handle: Some(KernelCloseHandle { owner }) })
            }
            Err(rejected) => {
                self.reservation = rejected.reservation.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
                drop(rejected);
                drop(owner);
                Err(self)
            }
        }
    }
}

impl Drop for KernelClosePreparation {
    fn drop(&mut self) {
        if let Some(reservation) = self.reservation.take() {
            assert!(self.pool.remove_deferred_wake_partition(reservation.ticket).unwrap_or(false), "unused kernel close reservation did not retire");
        }
    }
}

/// 🧳️ Holds a registered close until ownership transfers or its drop schedules retirement.
#[must_use = "retain the prepared close until the actor is transferred or retired"]
pub struct KernelPreparedClose {
    handle: Option<KernelCloseHandle>,
}

impl KernelPreparedClose {
    pub fn try_prepare(handle: KernelCloseHandle) -> Result<Self, KernelCloseHandle> {
        if handle.owner.phase.load(std::sync::atomic::Ordering::Acquire) != KERNEL_CLOSE_UNADMITTED
            || !handle.owner.try_admit()
            || handle.owner.phase.load(std::sync::atomic::Ordering::Acquire) != KERNEL_CLOSE_READY {
            return Err(handle);
        }
        Ok(Self { handle: Some(handle) })
    }

    /// 📤️ Starts close and transfers the exact terminal receipt to the caller.
    pub fn start_close(mut self) -> KernelCloseHandle {
        let handle = self.handle.take().expect("prepared kernel close is present");
        let _ = handle.poll();
        handle
    }

    /// 🔓️ Exercises exact reservation return without exposing unproven production transfer.
    #[cfg(any(test, feature = "testkit"))]
    pub fn disarm(mut self) -> Result<(), Self> {
        let owner = self.handle.as_ref().expect("prepared kernel close is present").owner.clone();
        let Some(registry) = owner.registry.upgrade() else { return Err(self) };
        let Ok(mut slots) = registry.slots.try_lock() else { return Err(self) };
        let slot = &mut slots[KernelCloseSubmissionRegistry::slot(owner.instance)];
        if !matches!(slot, Some((instance, generation, retained)) if *instance == owner.instance && *generation == owner.generation && Arc::ptr_eq(retained, &owner)) {
            return Err(self);
        }
        if owner.phase.compare_exchange(KERNEL_CLOSE_READY, KERNEL_CLOSE_ADMITTING, std::sync::atomic::Ordering::AcqRel, std::sync::atomic::Ordering::Acquire).is_err() { return Err(self); }
        let Ok(mut reservation) = owner.reservation.try_lock() else {
            owner.phase.store(KERNEL_CLOSE_READY, std::sync::atomic::Ordering::Release);
            return Err(self);
        };
        let released = reservation.as_ref().is_some_and(|retained| owner.pool.remove_deferred_wake_partition(retained.ticket).unwrap_or(false));
        if !released {
            owner.phase.store(KERNEL_CLOSE_READY, std::sync::atomic::Ordering::Release);
            return Err(self);
        }
        reservation.take();
        slot.take();
        owner.phase.store(KERNEL_CLOSE_DISARMED, std::sync::atomic::Ordering::Release);
        drop(reservation);
        drop(slots);
        self.handle.take();
        Ok(())
    }
}

impl Drop for KernelPreparedClose {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            let status = handle.poll();
            assert!(matches!(status, KernelCloseStatus::Pending | KernelCloseStatus::Complete) || std::thread::panicking(), "prepared kernel close could not be scheduled");
        }
    }
}

struct KernelCloseRunner(Arc<KernelCloseSubmission>);

struct KernelCloseCompletionWake {
    owner: Arc<KernelCloseSubmission>,
    waiter: Waker,
}

impl std::task::Wake for KernelCloseCompletionWake {
    fn wake(self: Arc<Self>) {
        self.owner.release_reservation_if_terminal();
        self.waiter.wake_by_ref();
    }
}

impl std::task::Wake for KernelCloseRunner {
    fn wake(self: Arc<Self>) {
        self.0.clone().run_queue_admission();
        self.0.release_reservation_if_terminal();
    }
}

impl KernelCloseSubmission {
    pub fn terminal_status(&self) -> Option<KernelCloseStatus> {
        match self.phase.load(std::sync::atomic::Ordering::Acquire) {
            KERNEL_CLOSE_COMPLETE => Some(KernelCloseStatus::Complete),
            KERNEL_CLOSE_FAULT => Some(KernelCloseStatus::Fault),
            _ => None,
        }
    }

    pub fn try_admit(self: &Arc<Self>) -> bool {
        if self.phase.compare_exchange(KERNEL_CLOSE_UNADMITTED, KERNEL_CLOSE_ADMITTING, std::sync::atomic::Ordering::AcqRel, std::sync::atomic::Ordering::Acquire).is_err() {
            return matches!(self.phase.load(std::sync::atomic::Ordering::Acquire), KERNEL_CLOSE_READY | KERNEL_CLOSE_SCHEDULED | KERNEL_CLOSE_QUEUEING | KERNEL_CLOSE_QUEUED);
        }
        let Some(registry) = self.registry.upgrade() else {
            self.phase.store(KERNEL_CLOSE_FAULT, std::sync::atomic::Ordering::Release);
            return false;
        };
        let pool_use = match self.pool.acquire_use() {
            Ok(pool_use) => pool_use,
            Err(_) => {
                self.phase.store(KERNEL_CLOSE_FAULT, std::sync::atomic::Ordering::Release);
                return false;
            }
        };
        let ticket = match self.pool.install_deferred_wake_partition() {
            Ok(ticket) => ticket,
            Err(semio_framework_async::WorkerDeferredWakeError::Shutdown) => {
                self.phase.store(KERNEL_CLOSE_FAULT, std::sync::atomic::Ordering::Release);
                return false;
            }
            Err(_) => {
                self.phase.store(KERNEL_CLOSE_UNADMITTED, std::sync::atomic::Ordering::Release);
                return false;
            }
        };
        *self.reservation.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(KernelCloseReservation { ticket, _pool_use: pool_use });
        match registry.try_insert(self.instance, self.generation, self.clone()) {
            Ok(()) => {
                self.phase.store(KERNEL_CLOSE_READY, std::sync::atomic::Ordering::Release);
                true
            }
            Err(rejected) => {
                drop(rejected);
                self.release_reservation();
                self.phase.store(KERNEL_CLOSE_UNADMITTED, std::sync::atomic::Ordering::Release);
                false
            }
        }
    }

    fn release_reservation(&self) {
        let mut reservation = self.reservation.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(retained) = reservation.as_ref() {
            if self.pool.remove_deferred_wake_partition(retained.ticket).unwrap_or(false) {
                reservation.take();
            }
        }
    }

    fn release_reservation_if_terminal(&self) {
        if self.terminal_status().is_some() {
            self.release_reservation();
        }
    }

    pub fn try_schedule(self: &Arc<Self>) -> bool {
        if self.phase.compare_exchange(KERNEL_CLOSE_READY, KERNEL_CLOSE_SCHEDULED, std::sync::atomic::Ordering::AcqRel, std::sync::atomic::Ordering::Acquire).is_err() {
            return false;
        }
        let reservation = self.reservation.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let result = reservation.as_ref().map(|retained| self.pool.defer_wake(retained.ticket, 0, Waker::from(Arc::new(KernelCloseRunner(self.clone())))));
        drop(reservation);
        match result {
            Some(Ok(())) => true,
            _ => {
                self.finish(KernelCloseStatus::Fault);
                false
            }
        }
    }

    fn run_queue_admission(self: Arc<Self>) {
        if self.phase.compare_exchange(KERNEL_CLOSE_SCHEDULED, KERNEL_CLOSE_QUEUEING, std::sync::atomic::Ordering::AcqRel, std::sync::atomic::Ordering::Acquire).is_err() {
            return;
        }
        self.retry_woken.store(false, std::sync::atomic::Ordering::Release);
        let wake = Waker::from(self.clone());
        self.phase.store(KERNEL_CLOSE_QUEUED, std::sync::atomic::Ordering::Release);
        let request = if self.realm { KernelRequest::CloseRealm { owner: self.clone() } } else { KernelRequest::DestroyApp { owner: self.clone() } };
        match self.queue.try_push(request, Arc::new(ResponseSlot::default()), Some(&wake)) {
            Ok(()) => {}
            Err((request, slot)) => {
                drop(request);
                drop(slot);
                let closing = self.queue.state.try_lock().ok().map(|state| state.closing);
                if closing == Some(true) {
                    self.finish(KernelCloseStatus::Fault);
                } else if self.phase.compare_exchange(KERNEL_CLOSE_QUEUED, KERNEL_CLOSE_READY, std::sync::atomic::Ordering::AcqRel, std::sync::atomic::Ordering::Acquire).is_ok()
                    && (closing.is_none() || self.retry_woken.swap(false, std::sync::atomic::Ordering::AcqRel)) {
                    let _ = self.try_schedule();
                }
            }
        }
    }

    pub fn finish(self: &Arc<Self>, status: KernelCloseStatus) {
        let phase = match status {
            KernelCloseStatus::Complete => KERNEL_CLOSE_COMPLETE,
            KernelCloseStatus::Fault => KERNEL_CLOSE_FAULT,
            KernelCloseStatus::AdmissionBlocked | KernelCloseStatus::Pending => return,
        };
        let mut current = self.phase.load(std::sync::atomic::Ordering::Acquire);
        loop {
            if current == KERNEL_CLOSE_COMPLETE || current == KERNEL_CLOSE_FAULT {
                break;
            }
            match self.phase.compare_exchange_weak(current, phase, std::sync::atomic::Ordering::AcqRel, std::sync::atomic::Ordering::Acquire) {
                Ok(_) => break,
                Err(observed) => current = observed,
            }
        }
        let waiter = self.completion_waker.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        if let Some(waiter) = waiter {
            let reservation = self.reservation.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let deferred = reservation.as_ref().map(|retained| self.pool.defer_wake(retained.ticket, 1, Waker::from(Arc::new(KernelCloseCompletionWake { owner: self.clone(), waiter: waiter.clone() }))));
            drop(reservation);
            if !matches!(deferred, Some(Ok(()))) {
                waiter.wake();
            }
        }
        self.release_reservation();
        if let Some(registry) = self.registry.upgrade() {
            let _ = registry.try_remove(self.instance, self.generation);
        }
    }
}

impl Drop for KernelCloseSubmission {
    fn drop(&mut self) {
        self.release_reservation();
    }
}

impl std::task::Wake for KernelCloseSubmission {
    fn wake(self: Arc<Self>) {
        self.retry_woken.store(true, std::sync::atomic::Ordering::Release);
        let _ = self.try_schedule();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.retry_woken.store(true, std::sync::atomic::Ordering::Release);
        let _ = self.try_schedule();
    }
}

#[must_use = "kernel close ownership must be polled through terminal completion"]
pub struct KernelCloseHandle {
    pub owner: Arc<KernelCloseSubmission>,
}

impl KernelCloseHandle {
    pub fn poll(&self) -> KernelCloseStatus {
        if let Some(status) = self.owner.terminal_status() {
            if let Some(registry) = self.owner.registry.upgrade() {
                let _ = registry.try_remove(self.owner.instance, self.owner.generation);
            }
            return status;
        }
        if !self.owner.try_admit() {
            return self.owner.terminal_status().unwrap_or(KernelCloseStatus::AdmissionBlocked);
        }
        let _ = self.owner.try_schedule();
        self.owner.terminal_status().unwrap_or(KernelCloseStatus::Pending)
    }

    pub fn poll_with_waker(&self, waker: &Waker) -> KernelCloseStatus {
        let status = self.poll();
        if status != KernelCloseStatus::Pending {
            return status;
        }
        let mut waiter = self.owner.completion_waker.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(status) = self.owner.terminal_status() {
            return status;
        }
        if waiter.as_ref().is_none_or(|old| !old.will_wake(waker)) {
            *waiter = Some(waker.clone());
        }
        KernelCloseStatus::Pending
    }
}
//#endregion
//#endregion 🎠️KernelRuntime

#[cfg(test)]
mod surface_hidden_tests {
    use super::*;
    #[test]
    fn direct_hidden_admission_retains_the_original_allocation() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("surface-hidden.json")).unwrap();
        for row in cases.as_array().unwrap().iter().filter(|row| row["count"].as_u64() == Some(1)) {
            let surface = row["surface"].as_str().unwrap().to_owned();
            let ptr = surface.as_ptr();
            let capacity = surface.capacity();
            let result = QueuedKernelEvent::try_from_hidden_surface(row["instance"].as_u64().unwrap() as u32, surface);
            assert_eq!(result.is_ok(), row["admitted"].as_bool().unwrap(), "{}", row["id"]);
            let retained = match result {
                Ok(queued) => match queued.into_event() { Event::SurfaceHidden { surface } => surface, _ => panic!("hidden event changed type") },
                Err(surface) => surface,
            };
            assert_eq!(retained.as_ptr(), ptr);
            assert_eq!(retained.capacity(), capacity);
            assert_eq!(retained, row["surface"].as_str().unwrap());
        }
        let mut oversized = String::with_capacity(ui_contract::UI_TEXT_MAX_BYTES + 1);
        oversized.push_str("17:pane");
        let ptr = oversized.as_ptr();
        let capacity = oversized.capacity();
        let rejected = match QueuedKernelEvent::try_from_hidden_surface(17, oversized) {
            Err(surface) => surface,
            Ok(_) => panic!("oversized owner admitted"),
        };
        assert_eq!(rejected.as_ptr(), ptr);
        assert_eq!(rejected.capacity(), capacity);
    }

    #[test]
    fn neutral_vectors_preserve_queue_or_rejected_owner() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("surface-hidden.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let surface = row["surface"].as_str().unwrap();
            let count = row["count"].as_u64().unwrap() as usize;
            let events = (0..count).map(|_| Event::SurfaceHidden { surface: surface.to_owned() }).collect();
            let result = QueuedKernelEvent::try_from_events_for_instance(row["instance"].as_u64().unwrap() as u32, events);
            assert_eq!(result.is_ok(), row["admitted"].as_bool().unwrap(), "{}", row["id"]);
            match result {
                Ok(queued) => match queued.into_event() {
                    Event::SurfaceHidden { surface: retained } => assert_eq!(retained, surface),
                    _ => panic!("hidden event changed type"),
                },
                Err(mut rejected) => {
                    assert_eq!(rejected.events.len(), count);
                    while !rejected.terminal_is_empty() { rejected.close_step(); }
                }
            }
        }
        let mut oversized = String::with_capacity(ui_contract::UI_TEXT_MAX_BYTES + 1);
        oversized.push_str("17:pane");
        let rejected = QueuedKernelEvent::try_from_events_for_instance(17, vec![Event::SurfaceHidden { surface: oversized }]);
        match rejected {
            Err(mut owner) => { assert_eq!(owner.events.len(), 1); assert_eq!(owner.close_step(), (true, 1)); }
            Ok(_) => panic!("oversized owner admitted"),
        }

        let unscoped = QueuedKernelEvent::try_from_events(vec![Event::SurfaceHidden { surface: "17:pane".into() }]);
        match unscoped {
            Err(mut owner) => { assert_eq!(owner.events.len(), 1); assert_eq!(owner.close_step(), (true, 1)); }
            Ok(_) => panic!("unscoped hide admitted"),
        }
        let too_long = format!("17:{}", "x".repeat(ui_contract::UI_TEXT_MAX_BYTES));
        let rejected = QueuedKernelEvent::try_from_events_for_instance(17, vec![Event::SurfaceHidden { surface: too_long }]);
        match rejected {
            Err(mut owner) => { assert_eq!(owner.events.len(), 1); assert_eq!(owner.close_step(), (true, 1)); }
            Ok(_) => panic!("oversized surface admitted"),
        }
        let surface = String::from("17:pane");
        let capacity = surface.capacity();
        let mut queued = match QueuedKernelEvent::try_from_events_for_instance(17, vec![Event::SurfaceHidden { surface }]) {
            Ok(queued) => queued,
            Err(_) => panic!("valid hidden event refused"),
        };
        assert_eq!(queued.close_step(capacity - 1), (false, 0, 0));
        assert_eq!(queued.close_step(capacity), (true, 1, capacity));
    }
}
