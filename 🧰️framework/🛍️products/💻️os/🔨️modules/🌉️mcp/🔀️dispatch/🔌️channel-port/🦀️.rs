//! 🔌️ Channel port of the port crate: The artifact channel port, mutation records and the policy engine.

#[cfg(any(test, feature = "testkit"))]
use std::collections::BTreeMap;
#[cfg(any(test, feature = "testkit"))]
use std::sync::Arc;
#[cfg(any(test, feature = "testkit"))]
use std::sync::Mutex;
use semio_framework_dispatch_macros::dyn_enum;
pub use semio_framework::manifest::{ExecutionClass, PreviewMode};
use semio_framework_value::DslValue;
use semio_framework_value::ValueError;
use serde::Deserialize;
use serde::Serialize;
use semio_os_mcp_catalog::catalog::CapabilityDefinition;
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::opaque_json::dsl_json;
use semio_os_mcp_foundation::reports::RevisionStamp;

/// 🌉️ `serde_json::Value` ↔ `DslValue` bridge, built on `🌱️value/🦀️.rs`'s own infallible
/// `From<&DslValue>`/`From<&serde_json::Value>` impls — shared by every field in this file typed
/// `serde_json::Value`.
fn json_value_to_dsl(value: &serde_json::Value) -> DslValue {
    semio_framework_value::DslValue::from(value)
}

/// 🌉️ See [`json_value_to_dsl`] — the `FromValue` direction, infallible.
fn dsl_to_json_value(value: DslValue) -> Result<serde_json::Value, ValueError> {
    Ok(serde_json::Value::from(value))
}

/// 🗝️ The named arguments an action's JSON input carries, as the framework's own values: the members of an object, none for a null input, a named refusal for anything else. The one place a channel implementation meets the JSON type of [`AppCommand::PureCommand`].
pub fn action_input_arguments(input: &serde_json::Value) -> Result<std::collections::BTreeMap<String, DslValue>, String> {
    match input {
        serde_json::Value::Object(map) => Ok(map.iter().map(|(key, value)| (key.clone(), json_value_to_dsl(value))).collect()),
        serde_json::Value::Null => Ok(std::collections::BTreeMap::new()),
        other => Err(format!("an action's input is a named argument object; this call carried {other}")),
    }
}

//#region 🔖️Port

/// 📦️ One op payload set, split by store lane — matches `📓️luna-channel-audit.md` §4's recommended [Design notes](README.md#source-notes-42).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct PreparedOps {
    pub document: Vec<Vec<u8>>,
    pub config: Vec<Vec<u8>>,
    pub draft: Vec<Vec<u8>>,
    #[serde(default)]
    #[value(default)]
    pub children: Vec<u8>,
}

impl PreparedOps {
    pub fn op_counts(&self) -> serde_json::Value {
        serde_json::json!({ "document": self.document.len(), "config": self.config.len(), "draft": self.draft.len(), "childOpBytes": self.children.len() })
    }

    /// 📭️ Whether the preview produced no operation in any lane and touched no owned child: nothing to prepare,
    /// commit or undo.
    pub fn is_empty(&self) -> bool {
        self.document.is_empty() && self.config.is_empty() && self.draft.is_empty() && self.children.is_empty()
    }
}

/// 📄️ A previewed whole-document replacement: the canonical pair a verb loads in place of the document and its history.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct DocumentReplacement {
    pub pack: Vec<u8>,
    pub spr: Vec<u8>,
}

/// ⚠️ The notice a preview that replaces the document reports, and the invocation that applies it reports again.
pub const REPLACEMENT_NOTICE: &str = "notice: replaces the whole document and its history; this cannot be undone";

/// ✋️ The fault of a shell that ran a verb and found it replaces the document without an approval: nothing was applied.
pub const REPLACEMENT_APPROVAL_FAULT_CODE: &str = "approval.required";

/// 📭️ The one warning an invocation whose preview produced no operation answers with. Such a verb
/// changed nothing (a selection verb with nothing selected, or a verb whose change is a host effect
/// the two-phase agent lane does not carry), so no transaction is opened, the revision stays where
/// it was and there is no undo token: never a guest transaction over an empty op list.
pub const NO_CHANGE_WARNING: &str = "no-change: the action produced no document, config or draft operation, so nothing was committed and there is nothing to undo";

/// ✍️ `MutationOrigin::Agent` — the real channel's `origin` field on `TransactionPrepare`
/// (`📋️master.md` §3.3: `origin: MutationOrigin::Agent{..}`); this packet's own minimal mirror,
/// carrying just enough for the real channel's `Origin::Agent` (peer ticket packet A1, leased) to be
/// constructed FROM by P7's real `ArtifactChannel` implementation.
#[derive(Clone, Debug, PartialEq)]
pub enum MutationOrigin {
    Agent { principal: String, invocation_id: String },
}

/// 📤️ Commands this adapter sends — a deliberate, minimal subset of the real channel's `AppCommand` [Design notes](README.md#source-notes-86).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActionTarget {
    pub instance_id: Option<String>,
    pub plugin_id: Option<String>,
    pub app_id: Option<String>,
    pub artifact_ref: Option<String>,
    pub window_id: Option<String>,
    pub mode_id: Option<String>,
}

/// 🌳️ A framework-owned history change, separate from reversible document operations.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FrameworkHistoryAction {
    CreateAlternative { name: String },
    CommitCheckpoint {
        #[serde(skip_serializing_if = "Option::is_none")]
        message: Option<String>,
    },
}

impl FrameworkHistoryAction {
    pub fn from_request(id: &str, input: &serde_json::Value) -> Result<Option<Self>, GatewayError> {
        Ok(match id {
            "framework.createAlternative" => {
                let name = match input.get("name") {
                    None => "Alternative",
                    Some(value) => value.as_str().filter(|name| !name.trim().is_empty())
                        .ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, "alternative name must be nonempty text"))?,
                };
                Some(Self::CreateAlternative { name: name.into() })
            }
            "framework.commitCheckpoint" => {
                let message = match input.get("message") {
                    None => None,
                    Some(value) => Some(value.as_str().ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, "checkpoint message must be text"))?.to_owned()),
                };
                Some(Self::CommitCheckpoint { message })
            },
            _ => None,
        })
    }
}

#[path = "🎥️view/🦀️.rs"]
mod view;
pub use view::*;

#[derive(Clone, Debug, PartialEq)]
pub enum AppCommand {
    /// 🎥️ Reads or drives the headless view session.
    View(ViewRequest),
    /// 📄️ Loads an approved replacement as the whole document.
    ReplaceDocument { pack: Vec<u8>, spr: Vec<u8> },
    /// ✅️ Lets the prepared transaction's run replace the document, once a human approved exactly that.
    ApproveReplacement { txn_id: String },
    ReadHistory,
    FrameworkHistory { action: FrameworkHistoryAction },
    PureCommand { capability_id: String, input: serde_json::Value, view_state: Option<OwnedViewModel> },
    TransactionPrepare { txn_id: String, ops: PreparedOps, origin: MutationOrigin },
    TransactionCommit { txn_id: String },
    TransactionRollback { txn_id: String },
    TransactionUndo { group_id: String },
    TransactionRedo { group_id: String },
    Infer(InferCommand),
    /// 📤️ Export one artifact through the owning app's own media OUT port — `document`/`document_spr`
    /// are the artifact's real pack bytes, loaded into the guest through the stepped archive load before
    /// the port is read. Mirrors the archive load → `MediaOut` sequence `🏃️run`'s workflow executor
    /// drives; this port adds no export-specific wire of its own.
    ExportMedia { port: String, document: Vec<u8>, document_spr: Vec<u8> },
    /// 🆕️ Read the guest's own freshly-opened (genesis) document — how a plugin-typed artifact is
    /// created without this host ever knowing that plugin's schema.
    ReadArtifact,
    /// 🪆️ The HEAD snapshot pack of every owned member of the instance's composed document; answered [`AppFrame::ChildHeads`].
    ReadChildHeads,
    /// 🕰️ The guest's complete history patch: entries, undo and redo state, active line and command filter.
    ReadHistoryPatch,
    /// ⏳️ One history verb on the artifact: a document verb (`undo`, `redo`, `commitCheckpoint`,
    /// `createAlternative`, `switchAlternative`, `checkoutCheckpoint`) or a framework action
    /// (`revertToCommand`, `setHistoryCommandFilter`) with its own arguments.
    HistoryVerb { verb: String, args: serde_json::Value },
    /// 🎚️ The app's local config document.
    ReadConfigState,
    /// 📝️ Reads the draft lane's envelope; answered `AppFrame::State`.
    ReadDraftState,
    /// 🔎️ Decoded app state for one `{part, at?, warm?}` query; answered `AppFrame::State`.
    ReadDecodedState { query: serde_json::Value },
    /// 📸️ The document's current snapshot pack, or the one at a past point, for one `{part: "pack", at?, warm?, through?}` query; answered [`AppFrame::SnapshotPack`].
    ReadSnapshotPack { query: serde_json::Value },
    /// 🪟️ Every window config document of the app instance.
    ReadWindowConfigState,
    /// ⚔️ Every open conflict of the artifact.
    ReadConflictState,
    /// 🤝️ Accepts (`0`) or discards (`1`) one open conflict.
    ResolveConflict { conflict_id: String, resolution: u8 },
    /// ⚖️ Pins the merge policy: `0` laissez-faire, `1` normal, `2` vigilant.
    SetMergePolicy { policy: u8 },
}

/// 💡️ One plugin-declared inference execution — the `Infer` command's whole payload, kept as its own [Design notes](README.md#source-notes-124).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HostOperationReserve {
    pub retained: semio_framework_value::RetainedCloneGrant,
    pub work_fuel: u64,
    pub execution_fuel: u64,
    pub maximum_microseconds: u64,
}

/// 📦️ Native framing and handback retain an explicit budget separate from guest logical work.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct HostOperationTransit{pub retained:semio_framework_value::RetainedCloneGrant,pub work_fuel:u64}

/// 🏗️ Guest allocator and protocol work consume a separate explicit infrastructure grant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct HostOperationInfrastructure{pub retained:semio_framework_value::RetainedCloneGrant,pub work_fuel:u64,pub maximum_cleanup_microseconds:u64}

/// 🎚️ A configured server may issue fresh finite requests only in its explicitly declared scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum HostOperationScope{PerOperation}

/// 🛂️ The exact closed administrative operation policy contains no caller or clock authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct HostOperationPolicy{pub scope:HostOperationScope,pub cleanup:HostOperationReserve,pub transit:HostOperationTransit,pub infrastructure:HostOperationInfrastructure}

#[derive(Clone, Debug, PartialEq)]
pub struct InferCommand {
    pub plugin_id: String,
    pub artifact_kind: String,
    pub inference_schema: String,
    pub revision: u64,
    pub document_generation: u64,
    pub retained_policy: semio_framework_value::RetainedCloneGrant,
    pub cancellation_id: String,
    pub work_units: u64,
    pub maximum_elapsed_milliseconds: u64,
    pub canonical_payload: Vec<u8>,
    /// 🔗️ The artifact this inference is being run ON, and its canonical pair. An inference over an [Design notes](README.md#source-notes-174).
    pub artifact_id: String,
    pub artifact_document: Option<ArtifactDocumentBinding>,
    pub cancel: InferenceCancel,
}

/// 👁️ What one running inference has shown so far: its host turns and its newest intermediate result.
#[derive(Default)]
struct InferenceObservation {
    turns: std::sync::atomic::AtomicU64,
    partial: std::sync::Mutex<Option<InferencePartial>>,
}

/// 📶️ The newest intermediate result envelope of a run; `sequence` counts every one published so far.
#[derive(Clone)]
pub struct InferencePartial {
    pub sequence: u64,
    pub envelope: std::sync::Arc<[u8]>,
}

/// 🛑️ The inference job's cancellation and activation reporting scope, and what its run has shown.
#[derive(Clone)]
pub struct InferenceCancel {
    scope: std::sync::Arc<ActivationScope>,
    observed: std::sync::Arc<InferenceObservation>,
}

impl Default for InferenceCancel {
    fn default() -> Self {
        Self { scope: std::sync::Arc::new(ActivationScope::detached()), observed: Default::default() }
    }
}

impl InferenceCancel {
    pub fn activation(&self) -> &ActivationScope {
        &self.scope
    }

    /// 💓️ Counts one host turn of the running guest.
    pub fn count_turn(&self) {
        self.observed.turns.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn turns(&self) -> u64 {
        self.observed.turns.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// 📶️ Keeps only the newest intermediate result, so a slow reader never holds up the guest.
    pub fn publish_partial(&self, envelope: &[u8]) {
        let mut newest = self.observed.partial.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let sequence = newest.as_ref().map_or(0, |partial| partial.sequence) + 1;
        *newest = Some(InferencePartial { sequence, envelope: envelope.into() });
    }

    pub fn partial(&self) -> Option<InferencePartial> {
        self.observed.partial.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    pub fn with_activation_report(&self, report: impl Fn(ActivationPhase, f64) + Send + Sync + 'static) -> Self {
        Self { scope: std::sync::Arc::new(ActivationScope::new(self.activation().cancel().clone(), report)), observed: std::sync::Arc::clone(&self.observed) }
    }
}

impl std::fmt::Debug for InferenceCancel {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "InferenceCancel(cancelled: {})", self.activation().cancel().is_cancelled_now())
    }
}

impl PartialEq for InferenceCancel {
    fn eq(&self, other: &Self) -> bool {
        self.activation().cancel().is_cancelled_now() == other.activation().cancel().is_cancelled_now()
    }
}

/// 🧭️ One phase of activating a plugin session and reading its document — `SessionActivationPhaseV1` [Design notes](README.md#source-notes-210).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationPhase {
    ResolvingComponent,
    ReadingComponent,
    HashingComponent,
    LoadingCompiledCode,
    CompilingComponent,
    OpeningGuest,
    LoadingDocument,
    ReadingDocument,
}

impl ActivationPhase {
    pub const ALL: [ActivationPhase; 8] = [Self::ResolvingComponent, Self::ReadingComponent, Self::HashingComponent, Self::LoadingCompiledCode, Self::CompilingComponent, Self::OpeningGuest, Self::LoadingDocument, Self::ReadingDocument];

    /// 🪪️ The schema's kebab-case id.
    pub fn id(self) -> &'static str {
        match self {
            Self::ResolvingComponent => "resolving-component",
            Self::ReadingComponent => "reading-component",
            Self::HashingComponent => "hashing-component",
            Self::LoadingCompiledCode => "loading-compiled-code",
            Self::CompilingComponent => "compiling-component",
            Self::OpeningGuest => "opening-guest",
            Self::LoadingDocument => "loading-document",
            Self::ReadingDocument => "reading-document",
        }
    }

    /// 📈️ Where the phase starts within an activation, `0..1`; each job maps it onto its own span.
    pub fn position(self) -> f64 {
        Self::ALL.iter().position(|phase| *phase == self).map_or(0.0, |index| index as f64 / Self::ALL.len() as f64)
    }

    /// 📏️ Where `fraction` of this phase lands within an activation, `0..1`.
    pub fn at(self, fraction: f64) -> f64 {
        self.position() + fraction.clamp(0.0, 1.0) / Self::ALL.len() as f64
    }
}

/// 🏷️ The fault code an activation stopped by its caller's cancel carries; [`map_fault`] answers it
/// as `CANCELLED`.
pub const ACTIVATION_CANCELLED_FAULT_CODE: &str = "job.cancelled";

thread_local! {
    static DEFERRABLE_CALL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 🎫️ Marks this worker thread's call as one that outlives its answer as a job, so its bounds are the job's.
pub fn mark_call_deferrable() {
    DEFERRABLE_CALL.with(|deferrable| deferrable.set(true));
}

/// 🎫️ Whether this thread runs a call that is answered with a job handle once it takes long.
pub fn call_is_deferrable() -> bool {
    DEFERRABLE_CALL.with(std::cell::Cell::get)
}

/// 🎚️ Progress and cancellation for one session activation. Every interruptible phase boundary is a
/// [`ActivationScope::checkpoint`]; a phase with measurable size (hashing) reports its fraction.
pub struct ActivationScope {
    pub cancel: semio_framework_async::CancelToken,
    pub report: Box<dyn Fn(ActivationPhase, f64) + Send + Sync>,
    pub deadline: Option<std::time::Instant>,
    cancel_check: Option<fn() -> bool>,
    command_work: Option<std::sync::Mutex<CommandWorkWatch>>,
    load_deadline: std::sync::OnceLock<std::time::Instant>,
}

struct CommandWorkWatch {
    deadline: std::time::Instant,
    last_work: std::time::Instant,
    last_fuel: Option<u64>,
    idle: std::time::Duration,
}

impl CommandWorkWatch {
    fn observe(&mut self, now: std::time::Instant, fuel: Option<u64>) -> Result<(), Fault> {
        if now >= self.deadline || now.saturating_duration_since(self.last_work) >= self.idle {
            return Err(Fault { code: "budget.exceeded".to_string(), message: "interactive command exceeded its wall or unreceipted-work limit".to_string() });
        }
        if let Some(fuel) = fuel {
            if self.last_fuel.is_some_and(|last| fuel > last) { self.last_work = now; }
            if self.last_fuel.is_none_or(|last| fuel > last) { self.last_fuel = Some(fuel); }
        }
        Ok(())
    }
}

#[cfg(test)]
mod interactive_command_budget_tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn receipted_work_obeys_total_and_liveness_contract() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("interactive-command-budget-cases.json")).unwrap();
        let origin = Instant::now();
        for row in rows.as_array().unwrap() {
            let mut watch = CommandWorkWatch {
                deadline: origin + Duration::from_millis(row["wall"].as_u64().unwrap()),
                last_work: origin,
                last_fuel: None,
                idle: Duration::from_millis(row["idle"].as_u64().unwrap()),
            };
            let mut allowed = true;
            for sample in row["samples"].as_array().unwrap() {
                if watch.observe(origin + Duration::from_millis(sample[0].as_u64().unwrap()), Some(sample[1].as_u64().unwrap())).is_err() { allowed = false; break; }
            }
            assert_eq!(allowed, row["allowed"].as_bool().unwrap(), "{}", row["name"]);
        }
    }

    #[test]
    fn caller_deadline_and_cancellation_remain_authoritative() {
        let fallback = Instant::now() + Duration::from_secs(60);
        assert_eq!(ActivationScope::detached().command_deadline(fallback), fallback);
        let caller_deadline = Instant::now() + Duration::from_secs(5);
        let cancel = semio_framework_async::CancelToken::root_now();
        let scope = ActivationScope::new(cancel.clone(), |_, _| {}).with_deadline(caller_deadline).with_interactive_command_budget();
        assert_eq!(scope.command_deadline(Instant::now() + Duration::from_secs(60)), caller_deadline);
        assert!(scope.checkpoint().is_ok());
        assert!(scope.observe_command_execution(Some(1)).is_ok());
        cancel.cancel_now();
        assert_eq!(scope.checkpoint().unwrap_err().code, ACTIVATION_CANCELLED_FAULT_CODE);
        assert_eq!(scope.observe_command_execution(Some(1)).unwrap_err().code, ACTIVATION_CANCELLED_FAULT_CODE);
    }
}

impl ActivationScope {
    pub fn new(cancel: semio_framework_async::CancelToken, report: impl Fn(ActivationPhase, f64) + Send + Sync + 'static) -> Self {
        Self { cancel, report: Box::new(report), deadline: None, cancel_check: None, command_work: None, load_deadline: std::sync::OnceLock::new() }
    }

    /// ⏳️ Bounds the whole activation by one wall-clock instant, so the sequential walls of its phases (guest open, document load, command exchange) cannot add up past the caller's own call budget.
    pub fn with_deadline(mut self, deadline: std::time::Instant) -> Self {
        self.deadline = Some(self.deadline.map_or(deadline, |existing| existing.min(deadline)));
        if let Some(watch) = &mut self.command_work { watch.get_mut().expect("command work watch poisoned").deadline = self.deadline.unwrap(); }
        self
    }

    /// ⏱️ Applies the authored finite wall and execution-receipt liveness limits to a deferred interactive command.
    pub fn with_interactive_command_budget(mut self) -> Self {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        struct Policy { maximum_wall_milliseconds: u64, maximum_unreceipted_work_milliseconds: u64 }
        let policy: Policy = serde_json::from_str(include_str!("interactive-command-budget.json")).expect("interactive command budget contract");
        assert!(policy.maximum_wall_milliseconds > 0 && policy.maximum_unreceipted_work_milliseconds > 0, "interactive command budget must be positive");
        let now = std::time::Instant::now();
        let deadline = now.checked_add(std::time::Duration::from_millis(policy.maximum_wall_milliseconds)).expect("interactive command deadline fits the clock");
        self.deadline = Some(self.deadline.map_or(deadline, |caller| caller.min(deadline)));
        self.command_work = Some(std::sync::Mutex::new(CommandWorkWatch { deadline: self.deadline.unwrap(), last_work: now, last_fuel: None, idle: std::time::Duration::from_millis(policy.maximum_unreceipted_work_milliseconds) }));
        self
    }

    /// ⏳️ Uses the explicit command ceiling only for a scope that carries this policy.
    pub fn command_deadline(&self, fallback: std::time::Instant) -> std::time::Instant {
        if self.command_work.is_some() { self.deadline.expect("command policy has a deadline") } else { self.clamp_before(fallback, std::time::Duration::ZERO) }
    }

    /// ⛽️ Observes committed guest fuel as liveness only; it is not semantic progress.
    pub fn observe_command_execution(&self, fuel: Option<u64>) -> Result<(), Fault> {
        if self.cancel.is_cancelled_now() || self.cancel_check.is_some_and(|check| check()) {
            return Err(Fault { code: ACTIVATION_CANCELLED_FAULT_CODE.to_string(), message: "the caller cancelled while its plugin session was being activated".to_string() });
        }
        if let Some(watch) = &self.command_work {
            watch.lock().expect("command work watch poisoned").observe(std::time::Instant::now(), fuel)?;
        }
        Ok(())
    }

    pub fn with_cancel_check(mut self, check: fn() -> bool) -> Self {
        self.cancel_check = Some(check);
        self
    }

    /// 📐️ `at`, pulled forward to leave `reserve` before this scope's deadline; `at` itself when the scope has no deadline.
    pub fn clamp_before(&self, at: std::time::Instant, reserve: std::time::Duration) -> std::time::Instant {
        self.deadline.map_or(at, |deadline| at.min(deadline.checked_sub(reserve).unwrap_or(deadline)))
    }

    /// ⏳️ The one instant by which every document load of this call has ended: the first load sets it to `latest`, and no retry or
    /// reseed of the same call renews it.
    pub fn load_deadline(&self, latest: std::time::Instant) -> std::time::Instant {
        self.clamp_before(*self.load_deadline.get_or_init(|| latest), std::time::Duration::ZERO)
    }

    /// 🫥️ An activation nobody watches or cancels — what an ordinary command exchange opens with.
    pub fn detached() -> Self {
        Self::new(semio_framework_async::CancelToken::root_now(), |_, _| {})
    }

    pub fn cancel(&self) -> &semio_framework_async::CancelToken {
        &self.cancel
    }

    /// ▶️ Reports entry into `phase`, then checks the caller's cancel.
    pub fn enter(&self, phase: ActivationPhase) -> Result<(), Fault> {
        (self.report)(phase, 0.0);
        self.checkpoint()
    }

    /// 📏️ Reports `fraction` (0..=1) of `phase` done, then checks the caller's cancel.
    pub fn advance(&self, phase: ActivationPhase, fraction: f64) -> Result<(), Fault> {
        (self.report)(phase, fraction.clamp(0.0, 1.0));
        self.checkpoint()
    }

    pub fn checkpoint(&self) -> Result<(), Fault> {
        self.observe_command_execution(None)
    }
}

/// 📦️ One artifact's current snapshot on its way to a guest inference — host-opaque bytes, carried verbatim.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ArtifactDocumentBinding {
    /// 📸️ The document's snapshot pack at its head, or at the past point the caller named; never the genesis baseline.
    pub pack: Vec<u8>,
    /// 🪆️ Every owned member of a composed document, nested ones included: `child:<slot>/<childId>` and that member's HEAD snapshot pack, in the guest's order.
    pub children: Vec<(String, Vec<u8>)>,
}

/// 📮️ Whether a hub document acknowledged the envelopes one commit relayed to it — and, when its link is
/// terminal (`access-revoked`, `link-expired`), the code that says the hub will never take them.
#[derive(Clone, Debug, PartialEq)]
pub struct HubRelayOutcome {
    pub acknowledged: bool,
    pub detail: String,
    pub refused: Option<String>,
}

/// 📥️ Replies — [`AppFrame::Error`] is a COMMAND-level (business) failure (e.g. generation-mismatch,
/// instance-busy); a hard transport-level failure (no such instance, dead connection) is
/// `Err(Fault)` at the [`ArtifactChannel::exchange`] boundary instead.
#[derive(Clone, Debug, PartialEq)]
pub enum AppFrame {
    /// 🎥️ The headless view session's answer.
    View(ViewReply),
    HistorySnapshot(RevisionStamp),
    Emit { ops: PreparedOps, warnings: Vec<String>, output: Option<serde_json::Value> },
    /// 📄️ A preview whose verb replaces the document; nothing is applied yet.
    Replacement { ops: PreparedOps, replacement: DocumentReplacement, warnings: Vec<String>, output: Option<serde_json::Value> },
    DocumentReplaced,
    TransactionPrepared { txn_id: String },
    /// 💠️ `relay` is present when the commit relayed envelopes to a hub document: whether the hub
    /// acknowledged them within [`crate::workspace::HUB_RELAY_ACK_WAIT_MS`].
    TransactionCommitted { txn_id: String, edit_id: String, relay: Option<HubRelayOutcome>, output: Option<serde_json::Value>, follow_up: bool },
    TransactionRolledBack { txn_id: String },
    TransactionUndone { group_id: String },
    TransactionRedone { group_id: String },
    /// 💡️ The guest's own inference result, exactly as its `artifact-infer` job returned it:
    /// `payload` is the result wire's `canonicalPayload` bytes and `complete` its `complete` flag.
    /// Never a host-synthesised value — a guest that refuses answers [`AppFrame::Error`] instead.
    Inferred { inference_schema: String, complete: bool, payload: Option<Vec<u8>> },
    /// 📤️ The guest's own exported media for one OUT port, exactly as `AppFrame::Media` carried it:
    /// `descriptor` is the guest's packed media descriptor, `data` the exported bytes.
    Exported { port: String, descriptor: Vec<u8>, data: Vec<u8> },
    /// 🆕️ The guest's own document pack+spr bytes, host-opaque.
    Artifact { pack: Vec<u8>, spr: Vec<u8> },
    /// 🪆️ One `child:<slot>/<childId>` key and HEAD snapshot pack per owned member.
    ChildHeads(Vec<(String, Vec<u8>)>),
    /// 📖️ One state or history read as JSON: the answer to the history and state commands.
    State(serde_json::Value),
    /// 📸️ The raw bytes a [`AppCommand::ReadSnapshotPack`] answered.
    SnapshotPack(Vec<u8>),
    Error(Fault),
}

/// ⚠️ This port's own minimal `Fault` — `code` mirrors the real channel's fault code strings
/// (`"transaction.generation-mismatch"`, `"transaction.instance-busy"`, `"app.command.rejected"`,
/// `"viewer.read-only"`, `"capability-denied"`) verbatim, per `📋️master.md` §3.3's Fault code table,
/// plus `"budget.exceeded"` (quota exhaustion, this crate's own addition, mapped to
/// `GatewayErrorCode::BudgetExceeded`).
#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub code: String,
    pub message: String,
}

/// 💡️ What [`ActionAdapter::run_inference`] hands back — the guest's own result payload and its
/// `complete` flag, plus the exact requested `inferenceSchema` echoed by the guest.
#[derive(Clone, Debug, PartialEq)]
pub struct InferenceOutcome {
    pub inference_schema: String,
    pub complete: bool,
    pub payload: Option<Vec<u8>>,
}

/// 🔌️ Drives capability previews and transactions through the owning channel.
/// Selected session-local instances retain the owner's resolved artifact and live surface identity.
/// `#[dyn_enum]` here + `dyn_enum_close!` at `🏠️workspace`'s `ArtifactChannels` (the module both
/// implementors are jointly nameable from) closes it into an enum instead of `Box<dyn ArtifactChannel>`.
#[dyn_enum]
pub trait ArtifactChannel: Send {
    fn select_target(&mut self, _instance: u32, _capability_id: &str, _target: &ActionTarget) -> Result<ActionTarget, Fault> {
        Err(Fault { code: "plugin.unavailable".to_string(), message: "this channel has no target directory".to_string() })
    }

    fn select_target_scoped(&mut self, instance: u32, capability_id: &str, target: &ActionTarget, scope: &ActivationScope) -> Result<ActionTarget, Fault> {
        scope.checkpoint()?;
        self.select_target(instance, capability_id, target)
    }

    async fn exchange(&mut self, instance: u32, commands: Vec<AppCommand>) -> Result<Vec<AppFrame>, Fault>;

    async fn exchange_scoped(&mut self, instance: u32, commands: Vec<AppCommand>, scope: &ActivationScope) -> Result<Vec<AppFrame>, Fault> {
        scope.checkpoint()?;
        let frames = self.exchange(instance, commands).await?;
        scope.checkpoint()?;
        Ok(frames)
    }

    /// 🔌️ Brings `instance`'s session up to where its next exchange runs without opening anything:
    /// the component compiled, the guest open. Reports each phase to `scope` and stops at the next
    /// interruptible boundary once `scope` is cancelled, leaving no half-open guest behind.
    fn activate(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault>;
}

/// 🌉️ The synchronous tool boundary's one entry into [`ArtifactChannel::exchange`]: the tool registry's handlers are plain
/// functions, so the exchange future is driven here and nowhere inside a channel.
pub fn exchange_blocking<C: ArtifactChannel>(channel: &mut C, instance: u32, commands: Vec<AppCommand>) -> Result<Vec<AppFrame>, Fault> {
    semio_framework_async::block_on(channel.exchange(instance, commands))
}

pub fn exchange_scoped_blocking<C: ArtifactChannel>(channel: &mut C, instance: u32, commands: Vec<AppCommand>, scope: &ActivationScope) -> Result<Vec<AppFrame>, Fault> {
    semio_framework_async::block_on(channel.exchange_scoped(instance, commands, scope))
}

/// 📩️ Receives a single artifact response and preserves both channel and command refusal semantics.
pub fn first_artifact_reply(reply: Result<Vec<AppFrame>, Fault>) -> Result<Option<AppFrame>, GatewayError> {
    match reply.map_err(|fault| map_fault(&fault))?.into_iter().next() {
        Some(AppFrame::Error(fault)) => Err(map_fault(&fault)),
        frame => Ok(frame),
    }
}

/// ↩️ Private durable-history port; only a Hub-bound workspace implements the remote member.
pub trait HistoryUndoPort: Send + Sync {
    fn undo_hub_inference_approval(&self, member: &HubInferenceApprovalUndoMemberV1) -> Result<(), GatewayError>;
}

/// 🧭️ The fault the plugin SDK's agent-lane preview (`🔌️plugin` `preview_addressed_action`) answers for a
/// verb whose previewed result publishes a lane an agent transaction cannot carry — anything beside its document, config,
/// draft and owned-child operations (`agent_lane_carriage`: every host effect, extension calls, events, follow-up tasks,
/// ephemeral lanes). The preview fails closed, so the verb runs only from the shell.
pub const AGENT_LANE_UNCARRIED_FAULT_CODE: &str = "interactive-job.agent-lane-uncarried";

/// 🪟️ The fault the same preview answers for a verb with no document operation whose other lanes are view state only: it
/// runs statefully in the headless view session.
pub const AGENT_LANE_VIEW_ONLY_FAULT_CODE: &str = "interactive-job.agent-lane-view-only";

/// 🫥️ The fault the same preview answers for a verb that, in the document's current state, carries no operation and only
/// presents something to its human — a notice (each one a structured `app.notice` cause of the fault) or a selection.
pub const COMMAND_NO_EFFECT_FAULT_CODE: &str = "app.command.no-effect";

/// ⏱️ The fault the same preview answers for a job still running past its preview budget; like
/// [`AGENT_LANE_UNCARRIED_FAULT_CODE`] the verb runs only from the shell.
pub const AGENT_LANE_PREVIEW_BUDGET_FAULT_CODE: &str = "interactive-job.preview-budget";

/// 🪟️ Refuses an evaluation that requires a mounted preview window.
pub const MOUNTED_PREVIEW_REQUIRED_FAULT_CODE: &str = "channel.mounted-preview-required";

/// 🎯️ The fault a verb answers when it names no targets and the agent lane holds no selection to take them from — the
/// agent must pass the ids the verb declares.
pub const COMMAND_TARGETS_REQUIRED_FAULT_CODE: &str = "app.command.targets-required";

/// 👁️ The fault an edit answers on a hub session whose principal only reads: the hub holds it as a spectator of its
/// space (its delegation's audience is `read`). Refused before any guest runs.
pub const VIEWER_READ_ONLY_FAULT_CODE: &str = "viewer.read-only";

/// 🔭️ The preview notice of a live shell run that will replace the whole document: it is approved as such, once.
pub const LIVE_REPLACEMENT_WARNING: &str = "notice: this run replaces the whole document and its history for good";

/// 🌐️ The fault of a whole-document replacement asked for a document that is shared through a hub.
pub const HUB_REPLACEMENT_FAULT_CODE: &str = "document.hub-replacement";

/// 🩹️ What a caller can do instead of replacing a hub-shared document, in English and German.
pub const HUB_REPLACEMENT_REMEDY: (&str, &str) = (
    "A document shared through a hub keeps its shared history and cannot be replaced as a whole. Run this in a local workspace (a folder without a hub), or make the change with the editor's individual edit actions.",
    "Ein über einen Hub geteiltes Dokument behält seinen gemeinsamen Verlauf und kann nicht als Ganzes ersetzt werden. Führen Sie dies in einem lokalen Arbeitsbereich (einem Ordner ohne Hub) aus, oder nehmen Sie die Änderung mit den einzelnen Bearbeitungsaktionen des Editors vor.",
);

/// 🗣️ What the agent tells its human about a [`VIEWER_READ_ONLY_FAULT_CODE`] refusal, `(en, de)`.
pub const VIEWER_READ_ONLY_REMEDY: (&str, &str) = (
    "This session may only read this space; ask your human for an edit delegation.",
    "Diese Sitzung darf diesen Space nur lesen; bitte deinen Menschen um eine Delegation zum Bearbeiten.",
);

/// 🧷️ The fault an edit answers on a hub session that holds no live hub document for the verb's plugin: nothing it
/// authored could reach the hub, so it never runs (a hub session never edits a plugin's own genesis document).
pub const HUB_EDIT_UNBOUND_FAULT_CODE: &str = "hub.edit-unbound";

/// 📮️ The fault a committed edit answers when its hub document did not acknowledge it in time; the edit is reverted in
/// the session, so the agent retries instead of believing a write the hub may never hold.
pub const HUB_RELAY_UNACKNOWLEDGED_FAULT_CODE: &str = "hub.relay-unacknowledged";

/// 🧾️ Fault code of a reopened guest that does not hold the last saved history; nothing was run or written.
pub const DOCUMENT_REOPEN_FAULT_CODE: &str = "document.reopen-mismatch";

/// 📏️ Fault code of a save the store refused because it held history the guest no longer carries; nothing was written.
pub const HISTORY_SHORTENED_FAULT_CODE: &str = "document.history-shortened";
/// ⚠️ A save that found the guest's history to differ from the stored one: nothing stored changed, the guest's version lies beside it.
pub const HISTORY_MISMATCH_FAULT_CODE: &str = "document.history-mismatch";

/// 🚦️ What the channel says when its one pending command slot is really taken.
const PENDING_SLOT_TAKEN: &str = "fixed pending command authority is saturated or collided";

/// 🤝️ The guest and host versions of an app-channel refusal, read from the handshake's own sentence wherever it travelled.
fn channel_versions(message: &str) -> Option<(u32, u32)> {
    let number = |text: &str| text.chars().take_while(char::is_ascii_digit).collect::<String>().parse::<u32>().ok();
    let (_, versions) = message.split_once("the guest speaks app channel ")?;
    Some((number(versions)?, number(versions.split_once("the host app channel ")?.1)?))
}

/// 🧩️ A plugin model built for another app channel than this gateway: which side is older, both versions and what to do.
fn channel_mismatch_error(fault: &Fault, guest: u32, host: u32) -> GatewayError {
    let (en, de) = if guest < host { ("too old", "zu alt") } else { ("too new", "zu neu") };
    GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("the plugin model is {en}: it speaks app channel {guest}, this gateway app channel {host}")).with_details(serde_json::json!({
        "faultCode": "plugin.channel-mismatch",
        "guestChannelVersion": guest,
        "hostChannelVersion": host,
        "cause": fault.message,
        "summary": { "en": format!("The plugin model is {en} for this gateway (model {guest}, gateway {host})."), "de": format!("Das Plugin-Modell ist {de} für dieses Gateway (Modell {guest}, Gateway {host}).") },
        "remedy": { "en": "Build the plugin model and the gateway from the same state, then start the gateway again.", "de": "Plugin-Modell und Gateway aus demselben Stand bauen und das Gateway neu starten." },
    }))
}

/// 🧱️ Fault code of a document whose load failed repeatedly and is refused for a while.
pub const DOCUMENT_NOT_LOADABLE_FAULT_CODE: &str = "document.not-loadable";

/// 🚧️ Fault code of a job the guest spawned and this headless gateway cannot run; repeating the call fails the same way.
pub const JOB_UNRUNNABLE_FAULT_CODE: &str = "guest.job-unrunnable";

/// 🫥️ Fault code of a command whose guest instance was closed under it; the next call opens and seeds a fresh one.
pub const INSTANCE_LOST_FAULT_CODE: &str = "guest.instance-lost";

/// 🗣️ What the agent tells its human about a [`COMMAND_NO_EFFECT_FAULT_CODE`] refusal, `(en, de)`.
pub const COMMAND_NO_EFFECT_REMEDY: (&str, &str) = (
    "Nothing changed: the document is not in a state this action acts on; check what it needs and the app's notice.",
    "Nichts geändert: Das Dokument ist nicht in einem Zustand, in dem diese Aktion wirkt; prüfe, was sie braucht, und den Hinweis der App.",
);

/// 🧱️ The fault a plugin guest answers when it refuses its own turn (a guest input, execution or output refusal): its `message` names the poll phase and the typed cause, so a refusal is never an unnamed internal error.
pub const GUEST_REFUSED_FAULT_CODE: &str = "guest.refused";

/// 🚧️ The fault code a plugin guest's inference gateway refuses a routed request with (`semio.infer` job failure).
pub const INFERENCE_GATEWAY_REFUSAL_FAULT_CODE: &str = "inference.gateway.refusal";

/// 🗣️ What the agent tells its human about an [`INFERENCE_GATEWAY_REFUSAL_FAULT_CODE`] refusal, `(en, de)`.
pub const INFERENCE_GATEWAY_REFUSAL_REMEDY: (&str, &str) = (
    "The plugin guest refused the routed inference request; the message names the cause. Check that the artifact's kind declares this inference service, then retry.",
    "Der Plugin-Gast hat die weitergeleitete Inferenzanfrage abgelehnt; die Meldung nennt die Ursache. Prüfe, ob die Art des Artefakts diesen Inferenzdienst deklariert, und versuche es erneut.",
);

/// 🗣️ What the agent tells its human about a [`GUEST_REFUSED_FAULT_CODE`] refusal, `(en, de)`.
pub const GUEST_REFUSED_REMEDY: (&str, &str) = (
    "The plugin guest refused its turn; the message names the phase and the cause. Retry once, and report it to the plugin's maintainers if it repeats.",
    "Der Plugin-Gast hat seinen Zug abgelehnt; die Meldung nennt Phase und Ursache. Versuche es einmal erneut und melde es den Betreuern des Plugins, falls es sich wiederholt.",
);

/// 🗣️ What the agent tells its human about an [`AGENT_LANE_UNCARRIED_FAULT_CODE`] refusal, `(en, de)`.
pub const AGENT_LANE_UNCARRIED_REMEDY: (&str, &str) = (
    "This action runs only in the semio shell; ask your human to run it there.",
    "Diese Aktion läuft nur in der semio-Oberfläche; bitte deinen Menschen, sie dort auszuführen.",
);

/// 📏️ A guest answer larger than one host answer may be ([`semio_framework::kernel::COMMAND_MAXIMUM_BYTES`]); a document
/// whose snapshot pack, or pack and event log together, pass it cannot be read from its program.
pub const ANSWER_TOO_LARGE_FAULT_CODE: &str = "channel.answer-too-large";

/// 🔁️ A chunked read whose value changed during every attempt.
pub const READ_KEPT_CHANGING_FAULT_CODE: &str = "channel.read-kept-changing";

/// 🧯️ `Fault.code` → `GatewayErrorCode` — `📋️master.md` §3.3's Fault code table, plus this crate's [Design notes](README.md#source-notes-437).
pub fn map_fault(fault: &Fault) -> GatewayError {
    if fault.message.contains(PENDING_SLOT_TAKEN) {
        return GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": "gateway.busy", "remedy": { "en": "Another command still holds this editor's one command slot; nothing was run. Call again.", "de": "Ein anderer Befehl belegt noch den einen Befehlsplatz dieses Editors; nichts wurde ausgeführt. Erneut aufrufen." } }))
            .retryable();
    }
    if let Some((guest, host)) = channel_versions(&fault.message) {
        return channel_mismatch_error(fault, guest, host);
    }
    match fault.code.as_str() {
        REPLACEMENT_APPROVAL_FAULT_CODE => GatewayError::new(GatewayErrorCode::ApprovalRequired, fault.message.clone()),
        HUB_REPLACEMENT_FAULT_CODE => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": HUB_REPLACEMENT_REMEDY.0, "de": HUB_REPLACEMENT_REMEDY.1 } })),
        VIEWER_READ_ONLY_FAULT_CODE => GatewayError::new(GatewayErrorCode::PermissionDenied, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": VIEWER_READ_ONLY_REMEDY.0, "de": VIEWER_READ_ONLY_REMEDY.1 } })),
        "capability-denied" => GatewayError::new(GatewayErrorCode::PermissionDenied, fault.message.clone()),
        "action.address-unknown" => GatewayError::new(GatewayErrorCode::NotFound, fault.message.clone()).with_details(serde_json::json!({ "faultCode": fault.code })),
        HUB_EDIT_UNBOUND_FAULT_CODE => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone()),
        MOUNTED_PREVIEW_REQUIRED_FAULT_CODE => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "requirement": "mounted-preview-window" })),
        HUB_RELAY_UNACKNOWLEDGED_FAULT_CODE => GatewayError::new(GatewayErrorCode::PluginUnavailable, fault.message.clone()).with_details(serde_json::json!({ "faultCode": fault.code })).retryable(),
        "app.command.rejected" => GatewayError::new(GatewayErrorCode::SideEffectRejected, fault.message.clone()),
        "transaction.member-rejected" => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone()),
        "interactive-job.not-ui-safe" => GatewayError::new(GatewayErrorCode::PluginUnavailable, fault.message.clone()),
        "interactive-job.preview-output" | "input.invalid" => GatewayError::new(GatewayErrorCode::InputInvalid, fault.message.clone()),
        COMMAND_TARGETS_REQUIRED_FAULT_CODE => GatewayError::new(GatewayErrorCode::InputInvalid, fault.message.clone()),
        COMMAND_NO_EFFECT_FAULT_CODE => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": COMMAND_NO_EFFECT_REMEDY.0, "de": COMMAND_NO_EFFECT_REMEDY.1 } })),
        AGENT_LANE_UNCARRIED_FAULT_CODE | AGENT_LANE_PREVIEW_BUDGET_FAULT_CODE => GatewayError::new(GatewayErrorCode::PluginUnavailable, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": AGENT_LANE_UNCARRIED_REMEDY.0, "de": AGENT_LANE_UNCARRIED_REMEDY.1 } })),
        GUEST_REFUSED_FAULT_CODE => GatewayError::new(GatewayErrorCode::PluginUnavailable, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": GUEST_REFUSED_REMEDY.0, "de": GUEST_REFUSED_REMEDY.1 } })),
        INFERENCE_GATEWAY_REFUSAL_FAULT_CODE if fault.message.starts_with(semio_framework::INFERENCE_MEMBER_TOO_LARGE) => GatewayError::new(GatewayErrorCode::BudgetExceeded, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": "The named member of the document is larger than one guest turn may hold, so this inference cannot run on it.", "de": "Der genannte Teil des Dokuments ist größer als das, was ein Gast-Schritt halten darf; diese Berechnung kann darauf nicht laufen." } })),
        INFERENCE_GATEWAY_REFUSAL_FAULT_CODE => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": INFERENCE_GATEWAY_REFUSAL_REMEDY.0, "de": INFERENCE_GATEWAY_REFUSAL_REMEDY.1 } })),
        "transaction.generation-mismatch" => GatewayError::new(GatewayErrorCode::RevisionConflict, fault.message.clone()),
        DOCUMENT_REOPEN_FAULT_CODE => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": "The saved document was left as it is. Call again; if it fails again, report it and do not write.", "de": "Das gespeicherte Dokument wurde nicht verändert. Erneut aufrufen; schlägt es wieder fehl, melden und nichts schreiben." } })),
        HISTORY_SHORTENED_FAULT_CODE | HISTORY_MISMATCH_FAULT_CODE => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": "Nothing was written and the saved history is intact. Read the document and its history again, then repeat the change on what they show. Replacing the document, which needs a human's approval, is the only way to drop entries.", "de": "Es wurde nichts geschrieben, der gespeicherte Verlauf ist vollständig. Dokument und Verlauf erneut lesen und die Änderung auf diesem Stand wiederholen. Einträge entfallen nur beim Ersetzen des Dokuments, das die Zustimmung eines Menschen braucht." } })),
        JOB_UNRUNNABLE_FAULT_CODE => GatewayError::new(GatewayErrorCode::PluginUnavailable, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": "The gateway cannot run this editor job, so repeating the call does not help. To take back or restore your own action, call history_undo or history_redo with the undoToken it returned.", "de": "Das Gateway kann diesen Editor-Auftrag nicht ausführen, ein erneuter Aufruf hilft nicht. Um die eigene Aktion zurückzunehmen oder wiederherzustellen, history_undo oder history_redo mit dem gelieferten undoToken aufrufen." } })),
        DOCUMENT_NOT_LOADABLE_FAULT_CODE => GatewayError::new(GatewayErrorCode::PluginUnavailable, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": "Loading this document failed several times, so it is refused for a minute instead of being tried again. Nothing was run or written, other documents keep working. Retry after a minute; if it fails again, report it and do not write.", "de": "Das Laden dieses Dokuments ist mehrmals fehlgeschlagen; es wird daher eine Minute lang abgewiesen statt erneut versucht. Nichts wurde ausgeführt oder geschrieben, andere Dokumente funktionieren weiter. Nach einer Minute erneut versuchen; schlägt es wieder fehl, melden und nichts schreiben." } }))
            .retryable(),
        INSTANCE_LOST_FAULT_CODE => GatewayError::new(GatewayErrorCode::PluginUnavailable, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": "The editor's instance was closed. Call again: the gateway opens a fresh one on the saved document; read its history first if the call was a write.", "de": "Die Editor-Instanz wurde geschlossen. Erneut aufrufen: Das Gateway öffnet eine neue auf dem gespeicherten Dokument; nach einem Schreibaufruf zuerst den Verlauf lesen." } }))
            .retryable(),
        "transaction.instance-busy" => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone()).retryable(),
        ANSWER_TOO_LARGE_FAULT_CODE => GatewayError::new(GatewayErrorCode::BudgetExceeded, fault.message.clone()).with_details(serde_json::json!({
            "faultCode": fault.code,
            "limitBytes": semio_framework::kernel::COMMAND_MAXIMUM_BYTES,
            "remedy": {
                "en": "A program can hand over at most 8 MiB of one document at a time; this document is larger.",
                "de": "Ein Programm kann höchstens 8 MiB eines Dokuments auf einmal übergeben; dieses Dokument ist größer.",
            },
        })),
        READ_KEPT_CHANGING_FAULT_CODE => GatewayError::new(GatewayErrorCode::RevisionConflict, fault.message.clone()).with_details(serde_json::json!({
            "faultCode": fault.code,
            "remedy": { "en": "The document was edited while it was being read; read it again.", "de": "Das Dokument wurde während des Lesens bearbeitet; erneut lesen." },
        })).retryable(),
        "budget.exceeded" => GatewayError::new(GatewayErrorCode::BudgetExceeded, fault.message.clone()).retryable(),
        "capability.not-found" => GatewayError::new(GatewayErrorCode::NotFound, fault.message.clone()),
        "mutation.target-missing" => GatewayError::new(GatewayErrorCode::NotFound, fault.message.clone()).with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": "Read the document and name an id it holds.", "de": "Das Dokument lesen und eine darin vorhandene Kennung angeben." } })),
        "app.command.invalid-args" | "app.command.invalid-payload" => GatewayError::new(GatewayErrorCode::InputInvalid, fault.message.clone()).with_details(serde_json::json!({ "faultCode": fault.code })),
        MODEL_MISSING_FAULT_CODE => match serde_json::from_str::<serde_json::Value>(&fault.message) {
            Ok(details) => GatewayError::new(GatewayErrorCode::PluginUnavailable, details["summary"]["en"].as_str().unwrap_or("the plugin has no component model yet").to_string()).with_details(details).retryable(),
            Err(_) => GatewayError::new(GatewayErrorCode::PluginUnavailable, fault.message.clone()).retryable(),
        },
        "plugin.unavailable" | "workspace.unbound" => GatewayError::new(GatewayErrorCode::PluginUnavailable, fault.message.clone()).retryable(),
        ACTIVATION_CANCELLED_FAULT_CODE => GatewayError::new(GatewayErrorCode::Cancelled, fault.message.clone()),
        code if code == store::sync::DocumentLinkStatus::AccessRevoked.code() => GatewayError::new(GatewayErrorCode::PermissionDenied, fault.message.clone()),
        code if code == store::sync::DocumentLinkStatus::LinkExpired.code() => GatewayError::new(GatewayErrorCode::PluginUnavailable, fault.message.clone()),
        "app.message" => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone()).with_details(serde_json::json!({ "faultCode": fault.code })),
        code if code.ends_with(".unknown") => GatewayError::new(GatewayErrorCode::NotFound, fault.message.clone()).with_details(serde_json::json!({ "faultCode": fault.code })),
        _ => GatewayError::new(GatewayErrorCode::Internal, fault.message.clone()),
    }
}

/// 🧮️ The input an action runs with: the caller's own values, plus the declared `default` of every argument the caller [Design notes](README.md#source-notes-482).
pub fn declared_effective_input(capability: &CapabilityDefinition, input: serde_json::Value) -> serde_json::Value {
    let mut given = match input {
        serde_json::Value::Object(given) => given,
        other => return other,
    };
    let definitions = capability.presentation.args.iter().filter_map(|arg| arg.definition.clone()).collect::<Vec<_>>();
    if definitions.is_empty() {
        return serde_json::Value::Object(given);
    }
    let effective = semio_framework::manifest::effective_action_args(&definitions, &semio_framework_value::DslValue::from(&serde_json::Value::Object(given.clone())), None);
    for (key, value) in effective.as_object().unwrap_or_default() {
        if !given.contains_key(key) {
            given.insert(key.clone(), serde_json::Value::from(value.clone()));
        }
    }
    serde_json::Value::Object(given)
}

/// 📮️ The error a commit answers when its hub document did not acknowledge it: the refusal the link reported, or
/// [`HUB_RELAY_UNACKNOWLEDGED_FAULT_CODE`] when the hub stayed silent. The caller has already reverted the edit.
pub fn unacknowledged_relay_error(edit_id: &str, relay: &HubRelayOutcome) -> GatewayError {
    match &relay.refused {
        Some(code) => map_fault(&Fault { code: code.clone(), message: if code.starts_with("document.") || code.starts_with("folder.") { format!("edit {edit_id} was not saved ({})", relay.detail) } else { format!("the hub refused edit {edit_id} ({}); it was reverted in this session", relay.detail) } }),
        None => map_fault(&Fault { code: HUB_RELAY_UNACKNOWLEDGED_FAULT_CODE.to_string(), message: format!("the hub did not acknowledge edit {edit_id} in time ({}); it was reverted in this session — retry once the hub answers", relay.detail) }),
    }
}

/// 🕳️ Fault code of a plugin whose retained component model is not published yet; its `message` is the exact `MissingModelDetails` JSON of `📡️stdio/📦️component-models/🔣️.json`, so the typed refusal survives the channel boundary.
pub const MODEL_MISSING_FAULT_CODE: &str = "plugin.model-missing";

/// 🕳️ Carries a typed missing-model refusal through the channel as a [`Fault`]; `None` for every other error.
pub fn model_missing_fault(error: &GatewayError) -> Option<Fault> {
    semio_os_mcp_catalog::plugin_paths_and_descriptor::missing_model_details(error).map(|details| Fault { code: MODEL_MISSING_FAULT_CODE.to_string(), message: details.to_string() })
}

//#endregion 🔖️Port

//#region 🔖️UnboundArtifactChannel

/// 🚫️ The channel a gateway with NO `--folder`/`--hub` binding runs on: every command answers the [Design notes](README.md#source-notes-518).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnboundArtifactChannel;

/// 🏷️ The fault code every unbound exchange carries — mapped by [`map_fault`] onto a retryable
/// `PLUGIN_UNAVAILABLE`, the same shape `🗿️artifact`'s own tier-1 gate already answers with.
pub const WORKSPACE_UNBOUND_FAULT_CODE: &str = "workspace.unbound";

/// 📝️ The one message every unbound surface repeats verbatim — one sentence, naming both bindings.
pub const WORKSPACE_UNBOUND_MESSAGE: &str =
    "no workspace is bound to this session — start the gateway with --folder <dir> or --hub <url> --space <id> before invoking a capability";

impl UnboundArtifactChannel {
    pub fn fault() -> Fault {
        Fault { code: WORKSPACE_UNBOUND_FAULT_CODE.to_string(), message: WORKSPACE_UNBOUND_MESSAGE.to_string() }
    }
}

impl ArtifactChannel for UnboundArtifactChannel {
    async fn exchange(&mut self, _instance: u32, _commands: Vec<AppCommand>) -> Result<Vec<AppFrame>, Fault> {
        Err(Self::fault())
    }

    fn activate(&mut self, _instance: u32, _scope: &ActivationScope) -> Result<(), Fault> {
        Err(Self::fault())
    }
}

//#endregion 🔖️UnboundArtifactChannel

//#region 🔖️MockArtifactChannel

#[cfg(any(test, feature = "testkit"))]
struct MockInstanceState {
    pub artifact_id: String,
    pub generation: u64,
    pub head_edit_id: u64,
    pub pending: Option<String>,
    prepared: BTreeMap<String, (PreparedOps, u64)>,
    pub force_budget_exceeded: bool,
    pub force_commit_fault: Option<Fault>,
    pub force_relay: Option<HubRelayOutcome>,
    pub force_undo_fails: bool,
    empty_preview: bool,
    child_preview: Option<Vec<u8>>,
    preview_output: Option<serde_json::Value>,
    commit_output: Option<serde_json::Value>,
    view_only: bool,
    view_run_fails: bool,
    replacing_preview: bool,
    live_replacing_preview: bool,
    follow_up: Option<std::collections::VecDeque<String>>,
    shell_replaces: bool,
    replacement_approved: bool,
}

#[cfg(any(test, feature = "testkit"))]
impl MockInstanceState {
    fn new(instance: u32) -> Self {
        Self { view_only: false, view_run_fails: false, replacing_preview: false, live_replacing_preview: false, follow_up: None, shell_replaces: false, replacement_approved: false, artifact_id: format!("mock-artifact-{instance}"), generation: 0, head_edit_id: 0, pending: None, prepared: BTreeMap::new(), force_budget_exceeded: false, force_commit_fault: None, force_relay: None, force_undo_fails: false, empty_preview: false, child_preview: None, preview_output: None, commit_output: None }
    }

    pub fn revision(&self) -> RevisionStamp {
        RevisionStamp { artifact_id: self.artifact_id.clone(), head_edit_id: format!("edit-{}", self.head_edit_id), cursor: format!("gen-{}", self.generation), line: None }
    }

    /// 💡️ Scripted exactly like every other arm of this in-memory store: an inference on an [Design notes](README.md#source-notes-582).
    pub fn handle(&mut self, command: AppCommand) -> AppFrame {
        match command {
            AppCommand::ReadHistory => AppFrame::HistorySnapshot(self.revision()),
            AppCommand::FrameworkHistory { .. } => {
                self.generation += 1;
                AppFrame::HistorySnapshot(self.revision())
            }
            AppCommand::ReplaceDocument { .. } => {
                self.generation += 1;
                AppFrame::DocumentReplaced
            }
            AppCommand::ApproveReplacement { txn_id } => {
                self.replacement_approved = true;
                AppFrame::TransactionPrepared { txn_id }
            }
            AppCommand::TransactionCommit { .. } if self.shell_replaces && !self.replacement_approved => AppFrame::Error(Fault { code: REPLACEMENT_APPROVAL_FAULT_CODE.into(), message: "this run replaces the document; nothing was applied".into() }),
            AppCommand::PureCommand { .. } if self.replacing_preview => AppFrame::Replacement { ops: PreparedOps::default(), replacement: DocumentReplacement { pack: b"pack".to_vec(), spr: b"spr".to_vec() }, warnings: Vec::new(), output: None },
            AppCommand::ReadDecodedState { ref query } if self.follow_up.is_some() && query.get("followUp").is_some() => {
                let states = self.follow_up.as_mut().expect("scripted follow-up states");
                let state = if states.len() > 1 { states.pop_front() } else { states.front().cloned() };
                AppFrame::State(serde_json::json!({ "state": state }))
            }
            AppCommand::PureCommand { .. } if self.live_replacing_preview => AppFrame::Emit { ops: PreparedOps { document: vec![b"plan".to_vec()], ..PreparedOps::default() }, warnings: vec![LIVE_REPLACEMENT_WARNING.to_string()], output: None },
            AppCommand::PureCommand { .. } if self.view_only => AppFrame::Emit { ops: PreparedOps::default(), warnings: vec![VIEW_SESSION_WARNING.to_string()], output: self.preview_output.clone() },
            AppCommand::View(ViewRequest::Run { .. }) if self.view_run_fails => AppFrame::Error(Fault { code: "app.command.rejected".into(), message: "the view run was refused".into() }),
            AppCommand::View(ViewRequest::Run { .. }) if self.view_only => AppFrame::View(ViewReply::Ran { output: self.commit_output.clone(), mutations: 1, diagnostics: Vec::new() }),
            AppCommand::PureCommand { .. } if self.empty_preview => AppFrame::Emit { ops: PreparedOps::default(), warnings: Vec::new(), output: self.preview_output.clone() },
            AppCommand::PureCommand { .. } if self.child_preview.is_some() => AppFrame::Emit { ops: PreparedOps { children: self.child_preview.clone().unwrap_or_default(), ..PreparedOps::default() }, warnings: Vec::new(), output: self.preview_output.clone() },
            AppCommand::PureCommand { capability_id, input, .. } => {
                let payload = serde_json::to_vec(&serde_json::json!({ "capabilityId": capability_id, "input": input })).unwrap_or_default();
                AppFrame::Emit { ops: PreparedOps { document: vec![payload], config: Vec::new(), draft: Vec::new(), children: Vec::new() }, warnings: Vec::new(), output: self.preview_output.clone() }
            }
            AppCommand::TransactionPrepare { txn_id, ops, .. } => {
                if self.force_budget_exceeded {
                    self.force_budget_exceeded = false;
                    return AppFrame::Error(Fault { code: "budget.exceeded".into(), message: "capability budget exhausted".into() });
                }
                if self.pending.is_some() {
                    return AppFrame::Error(Fault { code: "transaction.instance-busy".into(), message: "already has a pending transaction".into() });
                }
                self.pending = Some(txn_id.clone());
                self.prepared.insert(txn_id.clone(), (ops, self.generation));
                AppFrame::TransactionPrepared { txn_id }
            }
            AppCommand::TransactionCommit { txn_id } => {
                self.replacement_approved = false;
                if let Some(fault) = self.force_commit_fault.take() {
                    self.pending = None;
                    self.prepared.remove(&txn_id);
                    return AppFrame::Error(fault);
                }
                match self.prepared.get(&txn_id).map(|(_, base_generation)| *base_generation) {
                    None => AppFrame::Error(Fault { code: "transaction.generation-mismatch".into(), message: format!("no prepared transaction {txn_id}") }),
                    Some(base_generation) => {
                        if base_generation != self.generation {
                            self.prepared.remove(&txn_id);
                            self.pending = None;
                            AppFrame::Error(Fault { code: "transaction.generation-mismatch".into(), message: format!("base generation {base_generation} no longer matches current generation {}", self.generation) })
                        } else {
                            self.generation += 1;
                            self.head_edit_id += 1;
                            let edit_id = format!("edit-{}", self.head_edit_id);
                            self.prepared.remove(&txn_id);
                            self.pending = None;
                            AppFrame::TransactionCommitted { txn_id, edit_id, relay: self.force_relay.take(), output: self.commit_output.clone(), follow_up: self.follow_up.is_some() }
                        }
                    }
                }
            }
            AppCommand::TransactionRollback { txn_id } => {
                self.prepared.remove(&txn_id);
                if self.pending.as_deref() == Some(txn_id.as_str()) {
                    self.pending = None;
                }
                AppFrame::TransactionRolledBack { txn_id }
            }
            AppCommand::TransactionUndo { group_id } => {
                if self.force_undo_fails {
                    self.force_undo_fails = false;
                    return AppFrame::Error(Fault { code: "app.command.rejected".into(), message: "undo rejected".into() });
                }
                self.generation += 1;
                AppFrame::TransactionUndone { group_id }
            }
            AppCommand::TransactionRedo { group_id } => {
                self.generation += 1;
                AppFrame::TransactionRedone { group_id }
            }
            AppCommand::Infer(command) => {
                if command.document_generation != self.generation {
                    return AppFrame::Error(Fault { code: "transaction.generation-mismatch".into(), message: format!("inference base generation {} no longer matches current generation {}", command.document_generation, self.generation) });
                }
                AppFrame::Inferred { inference_schema: command.inference_schema, complete: true, payload: Some(command.canonical_payload) }
            }
            AppCommand::ExportMedia { port, .. } => AppFrame::Error(Fault { code: "plugin.unavailable".into(), message: format!("the scripted in-memory channel has no guest to read media port `{port}` from — bind a workspace with --folder/--hub") }),
            AppCommand::View(_) => AppFrame::Error(Fault { code: "plugin.unavailable".into(), message: "the scripted in-memory channel has no guest view session — bind a workspace with --folder/--hub".into() }),
            AppCommand::ReadChildHeads => AppFrame::ChildHeads(Vec::new()),
            AppCommand::ReadArtifact => AppFrame::Error(Fault { code: "plugin.unavailable".into(), message: "the scripted in-memory channel has no guest to read a genesis document from — bind a workspace with --folder/--hub".into() }),
            AppCommand::ReadHistoryPatch | AppCommand::HistoryVerb { .. } | AppCommand::ReadConfigState | AppCommand::ReadDraftState | AppCommand::ReadDecodedState { .. } | AppCommand::ReadSnapshotPack { .. } | AppCommand::ReadWindowConfigState | AppCommand::ReadConflictState | AppCommand::ResolveConflict { .. } | AppCommand::SetMergePolicy { .. } => AppFrame::Error(Fault { code: "plugin.unavailable".into(), message: "the scripted in-memory channel holds no history or state — bind a workspace with --folder/--hub".into() }),
        }
    }
}

#[cfg(any(test, feature = "testkit"))]
struct MockChannelState {
    pub instances: BTreeMap<u32, MockInstanceState>,
    pub log: Vec<(u32, AppCommand)>,
    pub guests: BTreeMap<String, (String, String)>,
    pub blocking_inference: bool,
    pub after_exchange: Option<Arc<dyn Fn(&AppCommand) + Send + Sync>>,
    pub before_scoped_exchange: Option<Arc<dyn Fn(&AppCommand) + Send + Sync>>,
    pub before_scoped_target: Option<Arc<dyn Fn() + Send + Sync>>,
}

/// 🧪️ A fully-scripted in-memory artifact store — every generation/revision/prepared-transaction [Design notes](README.md#source-notes-673).
#[cfg(any(test, feature = "testkit"))]
#[derive(Clone)]
pub struct MockArtifactChannel {
    pub state: Arc<Mutex<MockChannelState>>,
}

#[cfg(any(test, feature = "testkit"))]
impl MockArtifactChannel {
    pub fn new() -> Self {
        Self { state: Arc::new(Mutex::new(MockChannelState { instances: BTreeMap::new(), log: Vec::new(), guests: BTreeMap::new(), blocking_inference: false, after_exchange: None, before_scoped_exchange: None, before_scoped_target: None })) }
    }

    pub fn after_exchange(&self, callback: impl Fn(&AppCommand) + Send + Sync + 'static) {
        self.state.lock().expect("mock channel lock poisoned").after_exchange = Some(Arc::new(callback));
    }

    pub fn before_scoped_target(&self, callback: impl Fn() + Send + Sync + 'static) {
        self.state.lock().expect("mock channel lock poisoned").before_scoped_target = Some(Arc::new(callback));
    }

    pub fn before_scoped_exchange(&self, callback: impl Fn(&AppCommand) + Send + Sync + 'static) {
        self.state.lock().expect("mock channel lock poisoned").before_scoped_exchange = Some(Arc::new(callback));
    }

    /// ⏳️ Every later inference runs until its cancel token fires, as a long guest run only the token can stop.
    pub fn block_inference_until_cancelled(&self) {
        self.state.lock().expect("mock channel lock poisoned").blocking_inference = true;
    }

    /// 📜️ Every command sent, in order, tagged with its target instance — the "assert on the recorded
    /// frame log, not just the error" tool the brief's §4 requires.
    pub fn frame_log(&self) -> Vec<(u32, AppCommand)> {
        self.state.lock().expect("mock channel lock poisoned").log.clone()
    }

    /// 🪪️ Registers the guest (`plugin_id`, `app_id`) that owns `artifact_ref`, so `select_target` resolves any target naming it to that one guest identity.
    pub fn register_artifact(&self, artifact_ref: &str, plugin_id: &str, app_id: &str) {
        self.state.lock().expect("mock channel lock poisoned").guests.insert(artifact_ref.to_string(), (plugin_id.to_string(), app_id.to_string()));
    }

    fn with_instance(&self, instance: u32, mutate: impl FnOnce(&mut MockInstanceState)) {
        let mut state = self.state.lock().expect("mock channel lock poisoned");
        let instance_state = state.instances.entry(instance).or_insert_with(|| MockInstanceState::new(instance));
        mutate(instance_state);
    }

    /// 🏃️ Simulates a concurrent edit landing on `instance` between this adapter's own prepare and
    /// commit — the next `TransactionCommit` against a transaction prepared before this call now sees
    /// a stale `base_generation` and returns `transaction.generation-mismatch`.
    pub fn bump_generation(&self, instance: u32) {
        self.with_instance(instance, |state| state.generation += 1);
    }

    pub fn force_budget_exceeded(&self, instance: u32) {
        self.with_instance(instance, |state| state.force_budget_exceeded = true);
    }

    pub fn force_commit_fault(&self, instance: u32, fault: Fault) {
        self.with_instance(instance, |state| state.force_commit_fault = Some(fault));
    }

    /// 📮️ The next commit on `instance` answers as a hub-bound commit whose relay ended with `outcome`.
    pub fn force_relay(&self, instance: u32, outcome: HubRelayOutcome) {
        self.with_instance(instance, |state| state.force_relay = Some(outcome));
    }

    pub fn force_undo_fails(&self, instance: u32) {
        self.with_instance(instance, |state| state.force_undo_fails = true);
    }

    /// 📭️ Every later preview on `instance` produces no operation, as a guest verb that changes nothing does.
    pub fn force_empty_preview(&self, instance: u32) {
        self.with_instance(instance, |state| state.empty_preview = true);
    }

    /// 🎥️ Every later verb on `instance` changes only view state: it previews no operation and runs in the view session.
    pub fn force_view_only(&self, instance: u32) {
        self.with_instance(instance, |state| state.view_only = true);
    }

    /// 💥️ Every later view run on `instance` is refused.
    /// 📄️ Scripts `instance`'s previews to replace the document.
    pub fn force_replacing_preview(&self, instance: u32) {
        self.with_instance(instance, |state| state.replacing_preview = true);
    }

    /// 🧵️ Makes `instance` answer its commits as still open and then report `states` in order, the last one from then on.
    pub fn force_follow_up(&self, instance: u32, states: &[&str]) {
        self.with_instance(instance, |state| state.follow_up = Some(states.iter().map(|state| state.to_string()).collect()));
    }

    /// 🔭️ Makes `instance` behave as a live shell that previews the replacement before it runs it.
    pub fn force_live_replacing_preview(&self, instance: u32) {
        self.with_instance(instance, |state| {
            state.live_replacing_preview = true;
            state.shell_replaces = true;
        });
    }

    /// 🐚️ Scripts `instance` as a shell whose live run replaces the document: its commit is refused until approved.
    pub fn force_shell_replacement(&self, instance: u32) {
        self.with_instance(instance, |state| state.shell_replaces = true);
    }

    pub fn force_view_run_fails(&self, instance: u32) {
        self.with_instance(instance, |state| state.view_run_fails = true);
    }

    /// 🧩️ Every later preview on `instance` edits only owned children, carrying `children` as the guest's child groups.
    pub fn force_child_preview(&self, instance: u32, children: Vec<u8>) {
        self.with_instance(instance, |state| state.child_preview = Some(children));
    }

    /// 📦️ Scripts actual port reply data for dispatch result-envelope tests.
    pub fn force_result_output(&self, instance: u32, preview: Option<serde_json::Value>, committed: Option<serde_json::Value>) {
        self.with_instance(instance, |state| { state.preview_output = preview; state.commit_output = committed; });
    }
}

#[cfg(any(test, feature = "testkit"))]
impl Default for MockArtifactChannel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(any(test, feature = "testkit"))]
impl ArtifactChannel for MockArtifactChannel {
    fn select_target(&mut self, _instance: u32, _capability_id: &str, target: &ActionTarget) -> Result<ActionTarget, Fault> {
        let state = self.state.lock().expect("mock channel lock poisoned");
        let artifact_ref = target.artifact_ref.clone().ok_or_else(|| Fault { code: "plugin.unavailable".to_string(), message: "mock target names no artifact".to_string() })?;
        let (plugin_id, app_id) = state.guests.get(&artifact_ref).cloned().ok_or_else(|| Fault { code: "plugin.unavailable".to_string(), message: format!("mock artifact `{artifact_ref}` has no guest") })?;
        Ok(ActionTarget { instance_id: None, plugin_id: Some(plugin_id), app_id: Some(app_id), artifact_ref: Some(artifact_ref), window_id: target.window_id.clone(), mode_id: target.mode_id.clone() })
    }

    fn select_target_scoped(&mut self, instance: u32, capability_id: &str, target: &ActionTarget, scope: &ActivationScope) -> Result<ActionTarget, Fault> {
        let callback = self.state.lock().expect("mock channel lock poisoned").before_scoped_target.clone();
        if let Some(callback) = callback { callback(); }
        scope.checkpoint()?;
        self.select_target(instance, capability_id, target)
    }

    async fn exchange(&mut self, instance: u32, commands: Vec<AppCommand>) -> Result<Vec<AppFrame>, Fault> {
        if let Some(AppCommand::Infer(command)) = commands.first() {
            let blocked = {
                let mut state = self.state.lock().expect("mock channel lock poisoned");
                let blocked = state.blocking_inference;
                if blocked {
                    state.log.push((instance, commands[0].clone()));
                }
                blocked
            };
            if blocked {
                while !command.cancel.activation().cancel().is_cancelled_now() {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                return Err(Fault { code: ACTIVATION_CANCELLED_FAULT_CODE.to_string(), message: "the caller cancelled the running inference".to_string() });
            }
        }
        let mut state = self.state.lock().expect("mock channel lock poisoned");
        let mut frames = Vec::with_capacity(commands.len());
        for command in commands {
            state.log.push((instance, command.clone()));
            let callback = state.after_exchange.clone();
            let observed = command.clone();
            let instance_state = state.instances.entry(instance).or_insert_with(|| MockInstanceState::new(instance));
            frames.push(instance_state.handle(command));
            if let Some(callback) = callback { callback(&observed); }
        }
        Ok(frames)
    }

    async fn exchange_scoped(&mut self, instance: u32, commands: Vec<AppCommand>, scope: &ActivationScope) -> Result<Vec<AppFrame>, Fault> {
        let callback = self.state.lock().expect("mock channel lock poisoned").before_scoped_exchange.clone();
        if let (Some(callback), Some(command)) = (callback, commands.first()) { callback(command); }
        scope.checkpoint()?;
        let frames = self.exchange(instance, commands).await?;
        scope.checkpoint()?;
        Ok(frames)
    }

    fn activate(&mut self, _instance: u32, scope: &ActivationScope) -> Result<(), Fault> {
        scope.checkpoint()
    }
}

//#endregion 🔖️MockArtifactChannel

//#region 🔖️InternalRecords

/// 🎫️ The `prep_` handle payload — everything `invoke`/`transaction.begin` need to resume a prepared
/// action without re-running prepare/preview.
#[derive(Clone, Debug, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct PreparedActionRecord {
    /// 🎥️ The view context of a verb whose whole effect is view state: invoke runs it in the headless view session.
    pub session_run: Option<OwnedViewModel>,
    /// 🚦️ Whether this invocation waits for a human approval, which only a single `action_invoke` can ask for.
    pub approval_gated: bool,
    /// 📣️ The notices the previewed verb publishes, reported again by the invocation that commits it.
    pub notices: Vec<String>,
    pub capability_id: String,
    #[value(serialize_with = "json_value_to_dsl", deserialize_with = "dsl_to_json_value")]
    pub input: serde_json::Value,
    pub instance: u32,
    pub baseline: RevisionStamp,
    pub ops: PreparedOps,
    /// 📄️ Set when the previewed verb replaces the document, which always waits for a human.
    pub replacement: Option<DocumentReplacement>,
    pub deferred: Option<DeferredAction>,
    pub principal_id: String,
    #[value(serialize_with = "json_value_to_dsl", deserialize_with = "dsl_to_json_value")]
    pub untrusted: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct DeferredAction {
    pub context: Option<OwnedViewModel>,
}

/// 🎫️ The `txn_` (saga) handle payload — an ordered list of already-prepared members bound together
/// by `transaction.begin`.
#[derive(Clone, Debug, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct SagaMember {
    pub prepared_handle: String,
    pub capability_id: String,
    pub instance: u32,
    pub ops: PreparedOps,
    /// 📌️ The head the member was previewed against; the saga commits only while it still is the head.
    pub baseline: RevisionStamp,
    /// 🎥️ The stateful run of the one view-only member a saga may hold; it is the last step, after every document member
    /// committed, so a failed or rolled back saga leaves no view change behind.
    pub view_run: Option<SagaViewRun>,
}

/// 🎥️ What a view-only saga member runs with: the previewed input and the caller's view.
#[derive(Clone, Debug, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct SagaViewRun {
    #[value(serialize_with = "json_value_to_dsl", deserialize_with = "dsl_to_json_value")]
    pub input: serde_json::Value,
    pub view_state: OwnedViewModel,
}

#[derive(Clone, Debug, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct SagaRecord {
    pub members: Vec<SagaMember>,
}

/// 🎫️ The `undo_` handle payload — every low-level channel `txn_id` (paired with its instance) a
/// committed invocation or saga touched; `history.undo`/`history.redo` fan `TransactionUndo`/
/// `TransactionRedo` out to every member, best-effort, exactly like the real
/// `HostTransactionCoordinator::undo_group`/`redo_group` (`📓️luna-channel-audit.md` §6).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "member", rename_all = "kebab-case", deny_unknown_fields)]
pub enum UndoMember {
    LocalGuestTransaction { instance: u32, transaction_id: String },
    HubInferenceApproval(HubInferenceApprovalUndoMemberV1),
}

/// 🌐 Exact server-owned remote history member; it carries a locator/frontier, never inverse bytes.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HubInferenceApprovalUndoMemberV1 {
    pub hub_origin: String,
    pub route: String,
    pub space_id: String,
    pub document_id: String,
    pub idempotency_key: String,
    #[serde(with="dsl_json")]
    pub payload:semio_framework_value::DslValue,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UndoRecord {
    pub members: Vec<UndoMember>,
    /// ↩️ Whether the members are withdrawn now, so a repeated undo or redo is refused instead of run twice.
    pub undone: bool,
}

//#endregion 🔖️InternalRecords

//#region 🔖️RevisionGuard

/// 🏷️ The typed refusal of a one-shot invoke that omits a revision argument and names no `expectedRevision`.
pub const REVISION_GUARD_REQUIRED_FAULT_CODE: &str = "revision.guard-required";

/// 🔐️ The revision arguments `capability` declares (`x-semio-format` `documentRevision` / `targetRevision`) that `input` omits.
/// The plugin's agent lane admits each against the token its rendered binding carries at admission — only behind a
/// document-level stale-write guard: a prepared handle (its prepare-time baseline is re-checked at invoke) or an explicit
/// `expectedRevision` (ticket 26/09/23, G12 session 14c).
pub fn omitted_revision_arguments(capability: &CapabilityDefinition, input: &serde_json::Value) -> Vec<String> {
    capability
        .input_schema
        .get("properties")
        .and_then(serde_json::Value::as_object)
        .map(|properties| {
            properties
                .iter()
                .filter(|(name, schema)| matches!(schema.get("x-semio-format").and_then(serde_json::Value::as_str), Some("documentRevision" | "targetRevision")) && input.get(name.as_str()).is_none())
                .map(|(name, _)| name.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// 🚫️ Nothing would guard such a write against a document that moved since the agent read it, so it is refused by name.
pub fn revision_guard_required(capability_id: &str, omitted: &[String]) -> GatewayError {
    GatewayError::new(GatewayErrorCode::PreconditionFailed, format!("capability {capability_id} omits its revision argument(s) {} and names no expectedRevision — nothing would guard this write against a document that moved since it was read", omitted.join(", "))).with_details(serde_json::json!({
        "faultCode": REVISION_GUARD_REQUIRED_FAULT_CODE,
        "omitted": omitted,
        "remedy": {
            "en": "Prepare the action first (action_prepare, then action_invoke with its handle) or pass the document's expectedRevision.",
            "de": "Bereite die Aktion zuerst vor (action_prepare, dann action_invoke mit ihrem Handle) oder gib die expectedRevision des Dokuments mit.",
        },
    }))
}

//#endregion 🔖️RevisionGuard

//#region 🔖️PublicReports

/// 📨️ `action.invoke`'s combined input — `preparedActionHandle` XOR `(capabilityId, input)`, an
/// optional caller-asserted `expectedRevision` (defaults to the baseline `prepare` captured),
/// `idempotencyKey`, and an `approvalHandle` resuming a previously-required approval gate.
#[derive(Clone, Debug, Default)]
pub struct InvokeRequest {
    pub prepared_handle: Option<String>,
    pub capability_id: Option<String>,
    pub input: Option<serde_json::Value>,
    pub expected_revision: Option<RevisionStamp>,
    pub idempotency_key: Option<String>,
    pub approval_handle: Option<String>,
    pub context: Option<OwnedViewModel>,
}

#[derive(Clone, Debug, PartialEq, Serialize, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct SagaMemberResult {
    pub prepared_handle: String,
    pub capability_id: String,
    /// ✏️ Empty for a view-only member, which commits no edit.
    pub edit_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct SagaReport {
    pub transaction_handle: String,
    pub members: Vec<SagaMemberResult>,
    pub undo_token: String,
    /// 🗿️ Every artifact a member committed to, so a caller knows what to read again.
    pub artifact_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct UndoRedoReport {
    pub undo_token: String,
    pub members: usize,
    pub warnings: Vec<String>,
    /// 🗿️ Every artifact whose history this call moved.
    pub artifact_ids: Vec<String>,
}

//#endregion 🔖️PublicReports

#[cfg(test)]
mod framework_history_input_tests {
    use super::*;

    #[test]
    fn checkpoint_message_is_preserved_and_non_text_is_refused() {
        assert_eq!(FrameworkHistoryAction::from_request("framework.commitCheckpoint", &serde_json::json!({"message":"Review α"})).unwrap(), Some(FrameworkHistoryAction::CommitCheckpoint { message: Some("Review α".into()) }));
        assert_eq!(FrameworkHistoryAction::from_request("framework.commitCheckpoint", &serde_json::json!({})).unwrap(), Some(FrameworkHistoryAction::CommitCheckpoint { message: None }));
        assert!(FrameworkHistoryAction::from_request("framework.commitCheckpoint", &serde_json::json!({"message":9})).is_err());
    }
}

#[cfg(test)]
mod guest_refusal_code_tests {
    use super::*;

    #[test]
    fn typed_guest_refusals_are_not_internal() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("guest-refusal-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let code = row["faultCode"].as_str().unwrap().to_string();
            let error = map_fault(&Fault { code, message: "refused".to_string() });
            assert_eq!(serde_json::to_value(&error.code).unwrap(), row["code"], "{}", row["faultCode"]);
        }
    }
}
