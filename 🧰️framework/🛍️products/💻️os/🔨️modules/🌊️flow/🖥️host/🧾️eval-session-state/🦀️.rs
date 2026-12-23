//! 🧾️ The flow evaluation session: tick budgets, ledgers, session state, retirement owners and the `FlowEvalSession` value.

use super::*;

/// 🧊️ Canonical tessellation and the detail level that produced it.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct FlowPreviewMesh {
    pub tolerance: f64,
    pub mesh: MeshData,
}


pub use semio_os_flow_host_source::tick_budget::{flow_eval_inline_continuation_fits, flow_eval_tick_budget, FLOW_EVAL_INLINE_CONTINUATION_RESERVE_US, FLOW_EVAL_TICK_ELAPSED_CEILING_US, FLOW_EVAL_TICK_STEP_BUDGET};

/// 🚦 Per-widget evaluation state for flow graph chrome (not persisted in config).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[serde(tag = "status", rename_all = "camelCase")]
#[value(tag = "status", rename_all = "camelCase")]
pub enum NodeEvalStatus {
    Ok,
    Queued,
    Computing,
    Error { message: String },
    Blocked { ports: Vec<String> },
}

/// 🔒️ What ONE preview window's evaluation chain currently owes, as the retained session sees it.
///
/// ⏱️ `armed` is the latch itself: exactly one `flowEvalTick` may be outstanding for a window at a
/// time, no matter how many independent sources ask for one (a host refresh poll, a
/// `setContributions` install, an example switch, a view command, the tick's own continuation).
/// `in_flight` counts the [`ExtensionInvocation`]s that window's last tick parked — a window waiting
/// on an extension answer must NOT be ticked again, because the tick would recompute the identical
/// pending request and park a duplicate. `owed` remembers that an answer asked for a continuation
/// while its siblings were still outstanding, so the LAST answer arms exactly one tick instead of
/// every answer arming its own. `unfinished` is what the window's own last tick reported, so a
/// refresh poll can tell "this evaluation is still running and nothing is chasing it" from "this
/// evaluation is done" and from "this evaluation gave up" — PER WINDOW, because generate-mode
/// previews evaluate a patched fixture of their own and finish on their own schedule
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub use semio_os_flow_host_source::window_latch::FlowEvalWindowTickLatch;

/// 🔑️ The latch key for one preview window instance id. Hashed rather than retained: the latch map
/// must cost nothing to retire, and a window id is the caller's string, never the session's.
pub fn flow_eval_window_key(window_id:&str)->u64{semio_os_flow_host_source::window_key::FlowEvalWindowKey::cold(window_id).fingerprint()}

/// 📄️ Which instance of a level is shown and what there is to step through: `item` of `items`, `round` of `rounds`, whether a repeat asks for `more` rounds, and how
/// many asked instances are `ready`.
#[derive(Clone, Copy, Default)]
pub(super) struct FlowLevelPage {
    pub(super) item: usize,
    pub(super) items: usize,
    pub(super) round: usize,
    pub(super) rounds: usize,
    pub(super) more: bool,
    pub(super) ready: usize,
}

/// 🚶️ The cluster level one window asks for and how far its instances are walked: the request, the cluster body and input it started from, the cursor and the rows
/// published so far.
pub(super) struct FlowLevelWalk {
    pub(super) picks: Vec<(String, usize, usize)>,
    pub(super) count: usize,
    pub(super) origin: Option<(Tree, Dictionary)>,
    pub(super) depth: usize,
    pub(super) input: Option<Dictionary>,
    pub(super) carry: Option<Dictionary>,
    pub(super) row: usize,
    pub(super) rows: Vec<(String, semio_framework_pack_json::Value)>,
    pub(super) page: FlowLevelPage,
    pub(super) done: usize,
    pub(super) total: usize,
    pub(super) finished: bool,
}

/// 🧵️ In-process evaluation session: neural cache, incremental baseline, eval output, and status — one per app instance, never serialized.
#[doc(hidden)]
pub struct FlowEvalSessionState {
    pub(super) retiring_geometry_port: Option<semio_os_flow_geometry::GeometryPortRetirement>,
    pub geometry_port: Option<Box<dyn semio_os_flow_geometry::GeometryPort>>,
    pub(super) operator_registry: Option<neural::SharedRegistry>,
    pub neural_cache: Option<SharedOwner<NeuralCache>>,
    pub(super) previous_snapshot: Option<SharedOwner<TreeSnapshot>>,
    pub(super) previous_channels: Option<SharedOwner<EvalChannels>>,
    pub(super) eval_json: Option<SharedOwner<String>>,
    pub(super) scene_eval_paired: bool,
    /// 🖼️ Live evaluation with unanswered nodes filled from the last converged evaluation.
    /// Once the walk converges it matches [`FlowEvalSessionState::eval_json`].
    pub painted_eval_json: String,
    /// 🖼️ The last evaluation that CONVERGED — the only honest source for a node the live walk has
    /// not reached. Advanced with the incremental baseline, under the same `remaining.is_empty()`
    /// condition and never apart from it.
    pub converged_eval_json: String,
    /// 🎞️ The displaced converged evaluation supplies channel provenance while newer meshes arrive.
    pub previous_converged_eval_json: String,
    pub status_json: String,
    pub(super) tick_scheduled: bool,
    /// 🔒️ One pending tick per preview window. The latch key owns no window ID.
    pub window_tick_latches: HistoryFoldIndex<u64, FlowEvalWindowTickLatch>,
    pub live_geometry_handles: HistoryFoldIndex<String, ()>,
    /// 🧊️ Canonical native Mesh16 ownership lands only through the original paid receiver.
    pub preview_mesh_by_handle: HistoryFoldIndex<String, FlowPreviewMesh>,
    /// ⏳ In-flight tessellate requests keyed by `nodeHash` forwarded through `InvokeExtension`. A
    /// request is removed the moment its answer is folded, even a partial one — the continuation
    /// re-admits it on the next tick.
    pub pending_tessellate_by_hash: HistoryFoldIndex<u64, String>,
    /// 🔗 Maps unfinished tessellations to their retained handles across round trips.
    pub tessellate_handle_by_hash: HistoryFoldIndex<u64, String>,
    /// 📈 Progress of every tessellation this session has admitted, keyed by `nodeHash`. Plain
    /// `Copy` rows — no heap, so retirement is a single take.
    pub tessellate_progress_by_hash: HistoryFoldIndex<u64, PreviewTessellateProgress>,
    pub(super) preview_tessellate_tolerance: Option<f64>,
    /// 🩺 Blocking validate-gate findings keyed by geometry handle, as a JSON array string.
    pub preview_diagnostics_by_handle: HistoryFoldIndex<String, String>,
    /// 🔢 The extension registry generation that produced this session's cached results.
    pub flow_extension_generation: u64,
    /// 💥 Latest evaluation fault, cleared by a registry change or a folded answer.
    pub extension_evaluate_fault: Option<ExtensionEvaluateFault>,
    /// 🛑 An explicit cancellation stays visible until the next preview tick begins.
    pub preview_cancelled: bool,
    /// ⏹️ The graph whose evaluation a person cancelled; no tick runs until it is resumed or the graph changes.
    pub(super) halted_evaluation: Option<u64>,
    /// 🚶️ The walk through the cluster level a window has open; `None` at the top level.
    pub(super) level_walk: Option<Box<FlowLevelWalk>>,
    /// ⏱️ In-flight operator evaluation progress, keyed by the extension's node hash.
    pub eval_progress_by_hash: HistoryFoldIndex<u64, PreviewEvalProgress>,
    /// 📏️ Fingerprint of the mesh packs the preview last published — lets tessellation land without
    /// moving the evaluation text while still owing a republication
    /// (`📓️slider-mesh-supersession-fallback-2026-09-15.md`).
    pub(super) published_preview_mesh_digest: u64,
    pub baseline_geometry_pending:bool,
    pub(super) invocation_origin_growth:Option<Vec<FlowInvocationEntry>>,
    pub invocation_origins:Vec<FlowInvocationEntry>,
    pub(super) pending_tick_display:Option<SessionLivePublication>,
    pub(super) tick_display_progress:RetainedCloneProgress,
    pub(super) tick_evaluation_ready:u8,
    pub(super) host: Option<SessionHostOwner>,
    pub(super) pending_snapshot_copy:Option<Box<dyn semio_framework_job::OriginalSnapshotIntake<FlowHostSnapshot>>>,
    pub pending_tick_snapshot:Option<FlowHostSnapshot>,
    pub pending_tick_snapshot_retirement:Option<semio_framework_value::retirement::controlled::ControlledRetirement<FlowHostSnapshot>>,
    pub pending_tick_snapshot_origin:Option<(u64,u64)>,
    pub(super) pending_host_cancelled:bool,
    pub(super) preview_cancellation_cursor:Option<usize>,
    pub(super) preview_cancellation_phase:u8,
    pub(super) preview_cancellation_progress:RetainedCloneProgress,
    pub preview_retention:Option<SessionPreviewRetention>,
    pub(super) preview_retention_progress:RetainedCloneProgress,
    pub(super) retirement: SessionRetirement,
    pub(super) closing: bool,
}

/// 🧵️ One evaluation host moves from the active tick to its explicit retirement.
pub(super) enum SessionHostOwner {
    Evaluating(FlowHost),
    Closing(FlowHostRetirement),
}

impl SessionHostOwner {
    pub(super) fn evaluating(&self) -> Option<&FlowHost> {
        match self {
            Self::Evaluating(host) => Some(host),
            Self::Closing(_) => None,
        }
    }

    pub(super) fn evaluating_mut(&mut self) -> Option<&mut FlowHost> {
        match self {
            Self::Evaluating(host) => Some(host),
            Self::Closing(_) => None,
        }
    }
}

/// 💥 One faulted `evaluate` round trip, as the surface publishes it: the addressed extension, the
/// capability that failed, and the fault the SDK decoded from the host's completion. Distinct from
/// [`FlowExtensionAddressMiss`] on purpose — a miss means NOTHING was invoked, this means the
/// extension answered and refused (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExtensionEvaluateFault {
    pub extension_id: String,
    pub capability: String,
    pub code: String,
    pub message: String,
}

semio_framework_value::artifact_retire_struct!(ExtensionEvaluateFault{extension_id,capability,code,message});

impl ExtensionEvaluateFault {
    /// 🪪️ The stable wire code the surface publishes for this fault family.
    pub const CODE: &'static str = "flow.extension-evaluate-failed";

    /// 🌍 English and German headline, with no default language — the message itself stays verbatim.
    pub fn labels(&self) -> (String, String) {
        (format!("Geometry extension '{}' could not evaluate", self.extension_id), format!("Geometrie-Erweiterung '{}' konnte nicht auswerten", self.extension_id))
    }
}

/// 📊️ What the preview-eval publication gate saw and what it let through, since the last reset.
/// `considered`/`considered_bytes` is exactly what an ungated tick chain WOULD have published (one
/// full serialization per tick), so one measured boot reports both the before and the after.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlowEvalPublicationLedger {
    pub considered: u64,
    pub considered_bytes: u64,
    pub published: u64,
    pub published_bytes: u64,
}

/// 📊️ Four relaxed atomic counters, no formatting and no allocation — "how many bytes did this boot
/// publish" is the quantity the hot-path budget is written in, and a log line cannot be asserted on.
/// Process-wide, not thread-local: a retained command's work step runs on whatever thread the host
/// pumps it from, which is never the thread that reads the ledger back.
pub(super) static FLOW_EVAL_PUBLICATION_COUNTERS: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];

/// 📊️ The preview-eval publication ledger since the last reset.
pub fn flow_eval_publication_ledger() -> FlowEvalPublicationLedger {
    FlowEvalPublicationLedger {
        considered: FLOW_EVAL_PUBLICATION_COUNTERS[0].load(AtomicOrdering::Relaxed),
        considered_bytes: FLOW_EVAL_PUBLICATION_COUNTERS[1].load(AtomicOrdering::Relaxed),
        published: FLOW_EVAL_PUBLICATION_COUNTERS[2].load(AtomicOrdering::Relaxed),
        published_bytes: FLOW_EVAL_PUBLICATION_COUNTERS[3].load(AtomicOrdering::Relaxed),
    }
}

/// 📊️ Zeroes the publication ledger, so one measurement starts from a known point.
pub fn reset_flow_eval_publication_ledger() {
    for counter in &FLOW_EVAL_PUBLICATION_COUNTERS {
        counter.store(0, AtomicOrdering::Relaxed);
    }
}

/// 📊️ One evaluation tick's measured wall cost, recorded only while the runtime-diagnostics switch
/// is armed (`semio_framework_job::set_runtime_diagnostics`) — the interactive-step observable for a
/// perf run, absent from a normal boot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlowEvalStepLedger {
    pub steps: u64,
    /// ⏱️ The CHEAPEST tick measured. Wall time on a machine that is also compiling only ever grows,
    /// so the minimum is this machine's real capability and the only sample a budget law can assert
    /// on without asserting the scheduler.
    pub best_us: u64,
    pub worst_us: u64,
    pub total_us: u64,
}

static FLOW_EVAL_STEP_COUNTERS: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(u64::MAX), AtomicU64::new(0), AtomicU64::new(0)];

/// 📊️ The evaluation-step ledger since the last reset.
pub fn flow_eval_step_ledger() -> FlowEvalStepLedger {
    FlowEvalStepLedger {
        steps: FLOW_EVAL_STEP_COUNTERS[0].load(AtomicOrdering::Relaxed),
        best_us: FLOW_EVAL_STEP_COUNTERS[1].load(AtomicOrdering::Relaxed),
        worst_us: FLOW_EVAL_STEP_COUNTERS[2].load(AtomicOrdering::Relaxed),
        total_us: FLOW_EVAL_STEP_COUNTERS[3].load(AtomicOrdering::Relaxed),
    }
}

/// 📊️ Zeroes the evaluation-step ledger.
pub fn reset_flow_eval_step_ledger() {
    FLOW_EVAL_STEP_COUNTERS[0].store(0, AtomicOrdering::Relaxed);
    FLOW_EVAL_STEP_COUNTERS[1].store(u64::MAX, AtomicOrdering::Relaxed);
    FLOW_EVAL_STEP_COUNTERS[2].store(0, AtomicOrdering::Relaxed);
    FLOW_EVAL_STEP_COUNTERS[3].store(0, AtomicOrdering::Relaxed);
}

/// 📊️ Records one evaluation tick's wall cost.
pub fn record_flow_eval_step(elapsed_us: u64) {
    FLOW_EVAL_STEP_COUNTERS[0].fetch_add(1, AtomicOrdering::Relaxed);
    FLOW_EVAL_STEP_COUNTERS[1].fetch_min(elapsed_us, AtomicOrdering::Relaxed);
    FLOW_EVAL_STEP_COUNTERS[2].fetch_max(elapsed_us, AtomicOrdering::Relaxed);
    FLOW_EVAL_STEP_COUNTERS[3].fetch_add(elapsed_us, AtomicOrdering::Relaxed);
}

/// 📤️ What one tick owes the surface's retained preview-eval publication.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FlowEvalPublication {
    /// ♻️ The retained publication already carries exactly these bytes — publish nothing this tick.
    Retained,
    /// 📤️ The eval JSON changed; `None` clears the preview because nothing is evaluated yet.
    Changed(Option<String>),
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct SessionResetFields {
    invocation_growth:Option<Vec<FlowInvocationEntry>>,
    invocations:Vec<FlowInvocationEntry>,
    painted: String,
    pub(super) converged: String,
    previous_converged: String,
    status: String,
    pub handles: HistoryFoldIndex<String, ()>,
    meshes: HistoryFoldIndex<String, FlowPreviewMesh>,
    pub(super) diagnostics: HistoryFoldIndex<String, String>,
    pub(super) pending: HistoryFoldIndex<u64, String>,
    tessellate_handles: HistoryFoldIndex<u64, String>,
    tessellation: HistoryFoldIndex<u64, PreviewTessellateProgress>,
    pub(super) evaluation: HistoryFoldIndex<u64, PreviewEvalProgress>,
    pub(super) fault: Option<ExtensionEvaluateFault>,
    pub(super) latches: Option<HistoryFoldIndex<u64, FlowEvalWindowTickLatch>>,
    retention:Option<SessionPreviewRetention>,
}


#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct SessionResetSources {
    eval: Option<SharedOwner<String>>,
    pub(super) baseline:FlowBaselineLeases,
    pub fields: SessionResetFields,
}

impl SessionResetSources {
    pub(super) fn take(state:&mut FlowEvalSessionState,reset_latches:bool)->Self {
        state.scene_eval_paired=false;
        Self{eval:state.eval_json.take(),baseline:FlowBaselineLeases{snapshot:state.previous_snapshot.take(),channels:state.previous_channels.take(),current:None},fields:SessionResetFields{
            invocation_growth:state.invocation_origin_growth.take(),invocations:std::mem::take(&mut state.invocation_origins),
            painted:std::mem::take(&mut state.painted_eval_json),converged:std::mem::take(&mut state.converged_eval_json),previous_converged:std::mem::take(&mut state.previous_converged_eval_json),status:std::mem::take(&mut state.status_json),
            handles:std::mem::take(&mut state.live_geometry_handles),meshes:std::mem::take(&mut state.preview_mesh_by_handle),diagnostics:std::mem::take(&mut state.preview_diagnostics_by_handle),
            pending:std::mem::take(&mut state.pending_tessellate_by_hash),tessellate_handles:std::mem::take(&mut state.tessellate_handle_by_hash),
            tessellation:std::mem::take(&mut state.tessellate_progress_by_hash),evaluation:std::mem::take(&mut state.eval_progress_by_hash),fault:state.extension_evaluate_fault.take(),latches:reset_latches.then(||std::mem::take(&mut state.window_tick_latches)),retention:state.preview_retention.take(),
        }}
    }
    pub(super) fn restore(self,state:&mut FlowEvalSessionState){
        let Self{eval,baseline:FlowBaselineLeases{snapshot,channels,current},fields:SessionResetFields{invocation_growth,invocations,painted,converged,previous_converged,status,handles,meshes,diagnostics,pending,tessellate_handles,tessellation,evaluation,fault,latches,retention}}=self;
        assert!(current.is_none(),"original session reset has no active Host channel lease");
        state.eval_json=eval;state.previous_snapshot=snapshot;state.previous_channels=channels;state.preview_retention=retention;
        state.invocation_origin_growth=invocation_growth;state.invocation_origins=invocations;
        state.painted_eval_json=painted;state.converged_eval_json=converged;state.previous_converged_eval_json=previous_converged;state.status_json=status;
        state.live_geometry_handles=handles;state.preview_mesh_by_handle=meshes;state.preview_diagnostics_by_handle=diagnostics;
        state.pending_tessellate_by_hash=pending;state.tessellate_handle_by_hash=tessellate_handles;
        state.tessellate_progress_by_hash=tessellation;state.eval_progress_by_hash=evaluation;state.extension_evaluate_fault=fault;if let Some(latches)=latches{state.window_tick_latches=latches;}
    }
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct SessionPreviewCancellationSources {
    invocation_growth:Option<Vec<FlowInvocationEntry>>,
    invocations:Vec<FlowInvocationEntry>,
    retention:Option<SessionPreviewRetention>,
    pub(super) pending:HistoryFoldIndex<u64,String>,
    pub handles:HistoryFoldIndex<u64,String>,
    pub(super) evaluation:HistoryFoldIndex<u64,PreviewEvalProgress>,
}
impl SessionPreviewCancellationSources {
    pub(super) fn take(state:&mut FlowEvalSessionState)->Self{Self{invocation_growth:state.invocation_origin_growth.take(),invocations:std::mem::take(&mut state.invocation_origins),retention:state.preview_retention.take(),pending:std::mem::take(&mut state.pending_tessellate_by_hash),handles:std::mem::take(&mut state.tessellate_handle_by_hash),evaluation:std::mem::take(&mut state.eval_progress_by_hash)}}
    pub(super) fn restore(self,state:&mut FlowEvalSessionState){state.invocation_origin_growth=self.invocation_growth;state.invocation_origins=self.invocations;state.preview_retention=self.retention;state.pending_tessellate_by_hash=self.pending;state.tessellate_handle_by_hash=self.handles;state.eval_progress_by_hash=self.evaluation;}
}

#[derive(semio_framework_value::RetireOwned)]
pub(super) enum SessionRetentionRow {
    Mesh((String,FlowPreviewMesh)),Diagnostic((String,String)),Pending((u64,String)),Progress((u64,PreviewTessellateProgress)),Roster(Vec<String>),
}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct SessionPreviewRetention {
    pub roster:Option<Vec<String>>,pub(super) phase:u8,pub(super) slot:usize,pub(super) comparison:usize,pub(super) matched:bool,
    pub(super) removed:Option<ControlledRetirement<SessionRetentionRow>>,
}

#[derive(semio_framework_value::RetireOwned)]
pub(super) enum SessionCollectionOwner {
    TickSnapshot(FlowHostSnapshot),
    InvocationOrigins(Vec<FlowInvocationEntry>),
    LivePublication(SessionLivePublication),
    Retention(SessionPreviewRetention),
    Cancellation(SessionPreviewCancellationSources),
    Reset(SessionResetSources),
    Baseline(FlowBaselineLeases),
    SourceLease(SharedOwner<String>),
    Text(String),
    Handles(HistoryFoldIndex<String, ()>),
    Meshes(HistoryFoldIndex<String, FlowPreviewMesh>),
    Diagnostics(HistoryFoldIndex<String, String>),
    Pending(HistoryFoldIndex<u64, String>),
    Latches(HistoryFoldIndex<u64, FlowEvalWindowTickLatch>),
    Tessellation(HistoryFoldIndex<u64, PreviewTessellateProgress>),
    Evaluation(HistoryFoldIndex<u64, PreviewEvalProgress>),
    Snapshot(SharedOwner<TreeSnapshot>),
    Channels(SharedOwner<EvalChannels>),
    Registry(neural::SharedRegistry),
    Cache(SharedOwner<NeuralCache>),
    Fault(ExtensionEvaluateFault),
}

pub(super) fn retire_session_collection_cold(value:SessionCollectionOwner){
 let mut owner=ControlledRetirement::retain(value);
 for _ in 0..FLOW_EVAL_SESSION_COLD_CLOSE_STEPS{if owner.terminal_is_empty(){return}let copy=4096.max(owner.next_copy_byte_demand().expect("cold session source copy"));let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).expect("cold session source capacity"),maximum_release_bytes:owner.next_release_byte_demand().expect("cold session source release"),maximum_depth:owner.next_depth_demand().expect("cold session source depth")};let mut turn=semio_framework_job::OriginalRetirementPump::new().turn(1<<16,u64::MAX,||Some(0),grant).expect("cold session source turn");turn.with_effect(|effect|owner.step(copy,effect)).expect("cold session source effect");}
 panic!("cold original session source did not terminate");
}
/// 🧊️ Closes an original diagnostic reply returned unchanged by source admission refusal.
pub fn retire_invocation_reply_cold(source:String){retire_session_collection_cold(SessionCollectionOwner::Text(source));}

#[derive(Default)]
pub(super) struct SessionRetirement {
    pub progress:RetainedCloneProgress,
    pub(super) root: Option<ControlledRetirement<SessionCollectionOwner>>,
    pub(super) owners: RetirementQueue,
}

impl SessionRetirement {
    pub(super) fn terminal_is_empty(&self)->bool{self.root.is_none()&&self.owners.terminal_is_empty()}
    /// 🎰️ Whether the next handoff first needs the original queue slot that a retained root displaces.
    pub(super) fn slot_owed(&self)->bool{self.root.is_some()&&!self.owners.has_reserved_slot()}
    pub(super) fn slot_demands(&self)->Result<RetirementDemand,ValueError>{self.owners.reserve_demand()}
    pub(super) fn reserve_slot(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{self.owners.reserve_step(effect).result}
    pub(super) fn admission_demands(&self)->Result<RetirementDemand,ValueError>{
        if self.root.is_none(){return Ok(RetirementDemand{depth:1,..Default::default()})}
        if !self.owners.has_reserved_slot(){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"session retirement requires an admitted original queue slot"))}
        self.owners.admit_owned_slot_demand::<SessionCollectionOwner>()
    }
    pub(super) fn preflight(&self,grant:RetainedCloneGrant)->Result<(),ValueError>{
        if grant.maximum_items==0{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"session mutation requires an admitted item"))}
        let demand=self.admission_demands()?;
        if grant.maximum_depth<demand.depth{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"session mutation requires original source depth"))}
        if grant.maximum_capacity_bytes<demand.capacity_bytes{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"session mutation requires its original retained frame capacity"))}
        Ok(())
    }
    /// 🎟️ Admits one displaced collection into the session queue under the caller's effect; refusal or an unfunded quote leaves the owner with the caller.
    pub fn admit(&mut self,original:&mut Option<SessionCollectionOwner>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
        if self.root.is_some(){return self.owners.admit_owned(original,effect)}
        let grant=effect.grant();
        if grant.maximum_items==0{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::WorkLimit,"session handoff requires an admitted item")),work:0}}
        if grant.maximum_depth==0{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::DepthLimit,"session handoff requires admitted depth")),work:0}}
        let Some(value)=original.take()else{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("session handoff owner is absent")),work:0}};
        self.root=Some(ControlledRetirement::retain(value));
        let work=match effect.performed(1){Ok(true)=>1,_=>0};
        semio_framework_value::RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,..Default::default()})),work}
    }

    pub(super) fn demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
        if let Some(owner)=self.root.as_ref(){return Ok(RetirementDemand{copy_bytes:owner.next_copy_byte_demand()?,capacity_bytes:owner.next_capacity_byte_demand(copy)?,release_bytes:owner.next_release_byte_demand()?,depth:owner.next_depth_demand()?})}
        Ok(RetirementDemand{copy_bytes:self.owners.next_copy_byte_demand()?,capacity_bytes:self.owners.next_capacity_byte_demand(copy)?,release_bytes:self.owners.next_release_byte_demand()?,depth:self.owners.next_depth_demand()?})
    }
    pub(super) fn step_progress(&self)->RetainedCloneProgress{self.progress}
    pub(super) fn step(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
        use semio_framework_value::{RetainedWorkOutcome,RetainedWorkPoll};
        self.progress=Default::default();
        let Some(owner)=self.root.as_mut()else{let poll=self.owners.step(body,effect);self.progress=self.owners.step_progress();return poll};
        let grant=effect.grant();
        let poll=owner.step(body,effect);self.progress=owner.step_progress();
        let RetainedWorkPoll::Complete(turn)=poll else{return poll};
        let empty=owner.terminal_is_empty();let work=turn.work;
        let result=turn.result.and_then(|step|semio_framework_value::retained_clone::admit_retained_clone_close(grant,step,empty,"Flow session original root").map_err(Into::into));
        if empty{self.root=None;}
        let done=self.terminal_is_empty();
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map(|step|if done{RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())}),work})
    }
}

/// 🧳️ Intake failure retains the exact typed original source or identifies its same-session custody.
pub enum FlowSnapshotIntakeFailure<Original>{Original{failure:semio_framework_job::OriginalTurnFailure,source:Original},Retained{failure:semio_framework_job::OriginalTurnFailure}}

/// 🔒️ Evaluation ownership stays guarded until every collection, domain, cache, and byte frontier is empty.
pub struct FlowEvalSession {
    pub(super) preview_cache_identity: u64,
    pub(super) claimed: bool,
    pub state: std::mem::ManuallyDrop<FlowEvalSessionState>,
}
impl std::ops::Deref for FlowEvalSession {
    type Target = FlowEvalSessionState;
    fn deref(&self) -> &Self::Target {
        &self.state
    }
}
impl std::ops::DerefMut for FlowEvalSession {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}

impl Default for FlowEvalSession {
    fn default() -> Self {
        Self::new()
    }
}

impl FlowEvalSession {
    /// 🪪️ The app instance this session belongs to, as the key of what only that instance may see.
    pub fn instance_identity(&self) -> u64 {
        self.preview_cache_identity
    }
}

impl Drop for FlowEvalSession {
    fn drop(&mut self) {
        semio_os_flow_operators::artifact_nodes::ephemeral::clear(self.preview_cache_identity);
        if !self.terminal_is_empty() {
            assert!(std::thread::panicking(), "FlowEvalSession must finish explicit close before drop");
            return;
        }
        unsafe {
            std::mem::ManuallyDrop::drop(&mut self.state);
        }
    }
}

/// 🧹️ How many close turns one cold evaluation-session teardown pays before it declares the ladder stuck.
pub(super) const FLOW_EVAL_SESSION_COLD_CLOSE_STEPS: usize = 1_000_000;

impl FlowSourceBaseline for FlowEvalSession {
    fn instance(&self) -> u64 { self.preview_cache_identity }
    fn previous_snapshot(&self) -> Option<&SharedOwner<TreeSnapshot>> { self.previous_snapshot.as_ref() }
    fn previous_channels(&self) -> Option<&SharedOwner<EvalChannels>> { self.previous_channels.as_ref() }
    fn baseline_geometry_pending(&self) -> bool { self.baseline_geometry_pending }
    fn preview_cancelled(&self) -> bool { self.preview_cancelled }
    fn pending_host(&self) -> Option<&FlowHost> { self.tick_host() }
    fn flow_extension_generation(&self) -> u64 { self.flow_extension_generation }
}

#[cfg(any(test,feature="testkit"))]
impl FlowEvalSession{
 /// 📐️ Counts the original retained cache without creating another lease.
 pub fn test_evaluation_cache_len(&self)->Option<usize>{self.state.neural_cache.as_ref().map(|cache|cache.len())}
 /// 🕵️ Inspects one genuine cached Dictionary under its defining owner's original borrow.
 pub fn test_inspect_evaluation_cache_original<R>(&self,hash:u64,inspect:impl FnOnce(&Dictionary)->R)->Option<R>{self.state.neural_cache.as_ref().and_then(|cache|cache.inspect_original(hash,inspect))}
}

impl FlowEvalSession{
 /// 🔒️ Whether explicit close has begun, after which no receiver may admit new rows.
 pub fn is_closing(&self)->bool{self.closing}
}
