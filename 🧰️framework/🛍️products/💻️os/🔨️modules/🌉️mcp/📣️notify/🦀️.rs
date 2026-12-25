//! 📣️ Server→client notifications — the one lane every unprompted MCP message leaves this process [Design notes](README.md#source-notes-1).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use std::sync::OnceLock;
use std::sync::Weak;
use crate::job_registry::job_registry;
use crate::protocol::{JsonRpcNotification, NOTIFICATION_RESOURCES_LIST_CHANGED, NOTIFICATION_RESOURCES_UPDATED};

//#region 🔖️NotificationSink

/// 📤️ One connection's server→client notification lane. The transport that owns the descriptors
/// implements it; nothing else in this crate ever writes to a client socket.
pub trait NotificationSink: Send + Sync {
    fn publish(&self, notification: JsonRpcNotification);
}

/// 🕳️ The late-filled, cloneable handle a transport publishes its sink into — same one-shot shape as
/// `BridgeSlot`/`ElicitationSlot`, so "no sink bound" stays an ordinary tier and never an error.
pub type NotificationSlot = Arc<OnceLock<Arc<dyn NotificationSink>>>;

/// 🆕️ A fresh, unfilled slot.
pub fn notification_slot() -> NotificationSlot {
    Arc::new(OnceLock::new())
}

/// 📤️ Publishes through `slot` when one is bound and filled — `false` means nobody was listening,
/// which is the ordinary headless/test tier and never a failure.
pub fn publish(slot: Option<&NotificationSlot>, notification: JsonRpcNotification) -> bool {
    match slot.and_then(|slot| slot.get()) {
        Some(sink) => {
            sink.publish(notification);
            true
        }
        None => false,
    }
}

/// 🧪️ A sink that keeps every notification in memory — the one a test asserts against, and the exact
/// same type the in-memory transport tests use, so nothing is proven against a bespoke double.
#[derive(Default)]
pub struct RecordingSink {
    pub published: Mutex<Vec<JsonRpcNotification>>,
}

impl RecordingSink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn taken(&self) -> Vec<JsonRpcNotification> {
        std::mem::take(&mut *self.published.lock().expect("recording sink lock poisoned"))
    }

    pub fn seen(&self) -> Vec<JsonRpcNotification> {
        self.published.lock().expect("recording sink lock poisoned").clone()
    }
}

impl NotificationSink for RecordingSink {
    fn publish(&self, notification: JsonRpcNotification) {
        self.published.lock().expect("recording sink lock poisoned").push(notification);
    }
}

//#endregion 🔖️NotificationSink

//#region 🔖️ResourceSubscriptions

/// 🔔️ What changed about one resource — `Updated` is a content change at a URI a client may be
/// subscribed to, `ListChanged` is a change to WHICH resources exist at all (the roster itself).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResourceChange {
    Updated { uri: String },
    /// 🌿️ A content change under every URI that starts with `prefix`, such as one window or one inference field.
    Family { prefix: String },
    ListChanged,
}

/// 🔔️ One connection's live `resources/subscribe` set and the sink its notifications go to. The
/// set is authoritative: a `notifications/resources/updated` is published for a URI if and only if
/// THIS connection subscribed to it and has not unsubscribed, which is exactly what the
/// `"resources": {"subscribe": true}` capability promises.
pub struct ResourceSubscriptions {
    pub uris: Mutex<BTreeSet<String>>,
    pub sink: Mutex<Option<NotificationSlot>>,
}

impl Default for ResourceSubscriptions {
    fn default() -> Self {
        Self::new()
    }
}

impl ResourceSubscriptions {
    pub fn new() -> Self {
        Self { uris: Mutex::new(BTreeSet::new()), sink: Mutex::new(None) }
    }

    /// 🆕️ A fresh set already registered with the process-wide broker, so it starts receiving
    /// fan-out the moment it exists. The broker keeps only a `Weak`, so dropping the returned `Arc`
    /// (a closed connection) removes it.
    pub fn registered() -> Arc<Self> {
        let subscriptions = Arc::new(Self::new());
        resource_update_broker().register(&subscriptions);
        subscriptions
    }

    pub fn bind_sink(&self, slot: NotificationSlot) {
        *self.sink.lock().expect("subscription sink lock poisoned") = Some(slot);
    }

    /// ➕️ Records a subscription — `true` when it was not already held (the spec allows a repeat
    /// subscribe, and a repeat must not produce two notifications per change).
    pub fn subscribe(&self, uri: &str) -> bool {
        self.uris.lock().expect("subscription set lock poisoned").insert(uri.to_string())
    }

    /// ➖️ Drops a subscription — `false` when this connection did not hold it.
    pub fn unsubscribe(&self, uri: &str) -> bool {
        self.uris.lock().expect("subscription set lock poisoned").remove(uri)
    }

    pub fn is_subscribed(&self, uri: &str) -> bool {
        self.uris.lock().expect("subscription set lock poisoned").contains(uri)
    }

    pub fn subscribed(&self) -> Vec<String> {
        self.uris.lock().expect("subscription set lock poisoned").iter().cloned().collect()
    }

    pub fn slot(&self) -> Option<NotificationSlot> {
        self.sink.lock().expect("subscription sink lock poisoned").clone()
    }

    /// 📤️ Delivers one change to THIS connection if it is interested — `true` when a notification
    /// was actually written. `ListChanged` always goes out (the roster is not something a client
    /// subscribes to per-URI; `listChanged: true` is a blanket capability).
    pub fn deliver(&self, change: &ResourceChange) -> bool {
        let slot = self.slot();
        match change {
            ResourceChange::Updated { uri } => {
                if !self.is_subscribed(uri) {
                    return false;
                }
                publish(slot.as_ref(), updated_notification(uri))
            }
            ResourceChange::Family { prefix } => self.subscribed().iter().filter(|uri| uri.starts_with(prefix.as_str())).fold(false, |sent, uri| publish(slot.as_ref(), updated_notification(uri)) || sent),
            ResourceChange::ListChanged => publish(slot.as_ref(), JsonRpcNotification::new(NOTIFICATION_RESOURCES_LIST_CHANGED, None)),
        }
    }
}

fn updated_notification(uri: &str) -> JsonRpcNotification {
    JsonRpcNotification::new(NOTIFICATION_RESOURCES_UPDATED, Some(serde_json::json!({ "uri": uri })))
}

/// 🌍️ The one process-wide fan-out point every artifact change passes through. Weak references
/// only: a connection that closed is pruned on the next fan-out rather than kept alive by the
/// broker that merely wants to notify it.
#[derive(Default)]
pub struct ResourceUpdateBroker {
    subscribers: Mutex<Vec<Weak<ResourceSubscriptions>>>,
}

impl ResourceUpdateBroker {
    pub fn register(&self, subscriptions: &Arc<ResourceSubscriptions>) {
        self.subscribers.lock().expect("resource broker lock poisoned").push(Arc::downgrade(subscriptions));
    }

    /// 📢️ Fans one change out to every live connection, returning how many notifications were
    /// actually written (not how many connections exist) — the number a test asserts on.
    pub fn broadcast(&self, change: &ResourceChange) -> usize {
        let mut subscribers = self.subscribers.lock().expect("resource broker lock poisoned");
        subscribers.retain(|weak| weak.strong_count() > 0);
        let live: Vec<Arc<ResourceSubscriptions>> = subscribers.iter().filter_map(Weak::upgrade).collect();
        drop(subscribers);
        live.iter().filter(|subscriptions| subscriptions.deliver(change)).count()
    }

    pub fn live_connections(&self) -> usize {
        let mut subscribers = self.subscribers.lock().expect("resource broker lock poisoned");
        subscribers.retain(|weak| weak.strong_count() > 0);
        subscribers.len()
    }
}

static RESOURCE_UPDATE_BROKER: OnceLock<ResourceUpdateBroker> = OnceLock::new();

pub fn resource_update_broker() -> &'static ResourceUpdateBroker {
    RESOURCE_UPDATE_BROKER.get_or_init(ResourceUpdateBroker::default)
}

/// 🗿️ One artifact's content changed (a committed mutation, an undo, a redo, a rollback, an edit
/// that arrived through the workspace) — every URI that projects that artifact is updated, because a
/// client watching `semio://artifact/{id}/history` is watching the same change as one watching
/// `semio://artifact/{id}`.
pub fn artifact_changed(artifact_id: &str) -> usize {
    broadcast(&artifact_changes(artifact_id))
}

/// 🪟️ The shell's chrome changed (a command on the headless state, or a state the attached shell published), so every
/// window, context and selection projection is updated.
pub fn shell_state_changed() -> usize {
    broadcast(&shell_changes())
}

fn broadcast(changes: &[ResourceChange]) -> usize {
    changes.iter().map(|change| resource_update_broker().broadcast(change)).sum()
}

fn artifact_changes(artifact_id: &str) -> Vec<ResourceChange> {
    let mut changes: Vec<ResourceChange> = artifact_resource_uris(artifact_id).into_iter().map(|uri| ResourceChange::Updated { uri }).collect();
    changes.push(ResourceChange::Family { prefix: format!("semio://artifact/{artifact_id}/inference/") });
    changes
}

fn shell_changes() -> Vec<ResourceChange> {
    let mut changes: Vec<ResourceChange> = ["semio://window", "semio://ui/active-context", "semio://ui/selection"].into_iter().map(|uri| ResourceChange::Updated { uri: uri.to_string() }).collect();
    changes.extend(["semio://window/", "semio://ui/selection/"].into_iter().map(|prefix| ResourceChange::Family { prefix: prefix.to_string() }));
    changes
}

/// 🗿️ The resource roster itself changed (an artifact was created or removed) — every connection
/// gets `notifications/resources/list_changed`, and the workspace projections are `updated` too.
pub fn artifact_roster_changed() -> usize {
    resource_update_broker().broadcast(&ResourceChange::ListChanged)
        + resource_update_broker().broadcast(&ResourceChange::Updated { uri: "semio://workspace".to_string() })
        + resource_update_broker().broadcast(&ResourceChange::Updated { uri: "semio://workspace/artifacts".to_string() })
}

//#region 💬️AgentMessages

/// 💬️ A human typed a turn at the agent in the shell's chat panel and it landed in this gateway's
/// inbox. Every connection subscribed to `semio://ui/agent-messages` is told at once, so an MCP
/// client learns of the question the moment it is asked instead of only when it next happens to
/// poll — the push half of the channel `conversation_reply` answers on.
pub fn agent_messages_changed() -> usize {
    resource_update_broker().broadcast(&ResourceChange::Updated { uri: "semio://ui/agent-messages".to_string() })
}

//#endregion 💬️AgentMessages

/// 🔗️ Every resource URI this crate projects for one artifact id, in the order `resources/list` and
/// `📇️registry`'s templates declare them.
pub fn artifact_resource_uris(artifact_id: &str) -> Vec<String> {
    vec![
        format!("semio://artifact/{artifact_id}"),
        format!("semio://artifact/{artifact_id}/history"),
        format!("semio://artifact/{artifact_id}/validation"),
        format!("semio://artifact/{artifact_id}/inference"),
    ]
}

//#endregion 🔖️ResourceSubscriptions

//#region 🔖️ToolResultChanges

/// 🔁️ The DECLARED table of which tool result changes which resource — never inferred from a
/// result's shape. Each row names the tool and where in its own `structuredContent` the affected
/// artifact ids live (one id or a list), so a new mutation tool must add a row here rather than silently going quiet.
/// `changed_at` names a boolean that says whether anything changed at all, `roster` marks the tools that change WHICH
/// artifacts exist, `shell` the tools that change the shell's chrome.
struct ToolResourceEffect {
    pub tool: &'static str,
    artifact_ids_at: &'static [&'static str],
    changed_at: Option<&'static str>,
    pub roster: bool,
    shell: bool,
}

const fn artifact_effect(tool: &'static str, artifact_ids_at: &'static [&'static str]) -> ToolResourceEffect {
    ToolResourceEffect { tool, artifact_ids_at, changed_at: None, roster: false, shell: false }
}

const fn roster_effect(tool: &'static str) -> ToolResourceEffect {
    ToolResourceEffect { tool, artifact_ids_at: &["artifactId"], changed_at: None, roster: true, shell: false }
}

const fn shell_effect(tool: &'static str) -> ToolResourceEffect {
    ToolResourceEffect { tool, artifact_ids_at: &[], changed_at: None, roster: false, shell: true }
}

const TOOL_RESOURCE_EFFECTS: &[ToolResourceEffect] = &[
    artifact_effect("action_invoke", &["revisionAfter/artifactId", "revisionBefore/artifactId"]),
    artifact_effect("view_apply", &["invocation/revisionAfter/artifactId"]),
    artifact_effect("transaction_commit", &["artifactIds"]),
    artifact_effect("history_undo", &["artifactIds"]),
    artifact_effect("history_redo", &["artifactIds"]),
    ToolResourceEffect { tool: "history_apply", artifact_ids_at: &["artifactRef"], changed_at: Some("changed"), roster: false, shell: false },
    artifact_effect("conflict_resolve", &["artifactRef"]),
    roster_effect("artifact_create"),
    roster_effect("artifact_open"),
    shell_effect("ui_command"),
    shell_effect("ui_focus"),
    shell_effect("ui_reveal"),
    shell_effect("ui_dialog_open"),
];

fn pointer_lookup<'a>(value: &'a serde_json::Value, path: &str) -> Option<&'a serde_json::Value> {
    path.split('/').try_fold(value, |cursor, segment| cursor.get(segment))
}

fn affected_artifacts<'a>(structured: &'a serde_json::Value, paths: &[&str]) -> Vec<&'a str> {
    paths
        .iter()
        .find_map(|path| match pointer_lookup(structured, path)? {
            serde_json::Value::String(id) => Some(vec![id.as_str()]),
            serde_json::Value::Array(ids) => Some(ids.iter().filter_map(serde_json::Value::as_str).collect()),
            _ => None,
        })
        .unwrap_or_default()
}

/// 🔁️ What one completed `tools/call` changed, per the declared table above. An `isError` result and
/// a tool with no row change nothing — the empty vec is the common case and costs one table scan.
pub fn changes_from_tool_result(tool: &str, is_error: bool, structured: Option<&serde_json::Value>) -> Vec<ResourceChange> {
    if is_error {
        return Vec::new();
    }
    let Some(effect) = TOOL_RESOURCE_EFFECTS.iter().find(|effect| effect.tool == tool) else {
        return Vec::new();
    };
    let Some(structured) = structured else {
        return Vec::new();
    };
    if effect.changed_at.is_some_and(|path| pointer_lookup(structured, path) != Some(&serde_json::Value::Bool(true))) {
        return Vec::new();
    }
    if effect.shell {
        return shell_changes();
    }
    let artifacts = affected_artifacts(structured, effect.artifact_ids_at);
    let mut changes: Vec<ResourceChange> = artifacts.iter().flat_map(|artifact_id| artifact_changes(artifact_id)).collect();
    if effect.roster && !artifacts.is_empty() {
        changes.push(ResourceChange::ListChanged);
        changes.push(ResourceChange::Updated { uri: "semio://workspace".to_string() });
        changes.push(ResourceChange::Updated { uri: "semio://workspace/artifacts".to_string() });
    }
    changes
}

/// 📢️ Applies [`changes_from_tool_result`] to the process-wide broker — the single call
/// `McpServer::handle_tools_call` makes after every tool call, returning how many notifications
/// actually reached a subscribed client.
pub fn broadcast_tool_result_changes(tool: &str, is_error: bool, structured: Option<&serde_json::Value>) -> usize {
    broadcast(&changes_from_tool_result(tool, is_error, structured))
}

//#endregion 🔖️ToolResultChanges

//#region 🔖️Progress

pub const NOTIFICATION_PROGRESS: &str = "notifications/progress";

/// 🚦️ The progress lifecycle of ONE call, shared by its binding and by every job minted under it. Declared in `🧬️schema/🔣️.json`.
pub struct ProgressGate {
    answered: AtomicBool,
    last_published: Mutex<Option<Instant>>,
}

const LIFECYCLE: &str = include_str!("🧬️schema/🔣️.json");

fn minimum_gap() -> Duration {
    static GAP: OnceLock<Duration> = OnceLock::new();
    *GAP.get_or_init(|| {
        let schema: serde_json::Value = serde_json::from_str(LIFECYCLE).expect("progress lifecycle schema is valid JSON");
        Duration::from_millis(schema["definitions"]["Lifecycle"]["const"]["minimumGapMilliseconds"].as_u64().expect("progress lifecycle schema names minimumGapMilliseconds"))
    })
}

impl ProgressGate {
    fn new() -> Self {
        Self { answered: AtomicBool::new(false), last_published: Mutex::new(None) }
    }

    fn push(&self, slot: &NotificationSlot, params: serde_json::Value) -> bool {
        let mut last = self.last_published.lock().expect("progress gate lock poisoned");
        if self.answered.load(Ordering::Acquire) {
            return false;
        }
        let sent = publish(Some(slot), JsonRpcNotification::new(NOTIFICATION_PROGRESS, Some(params)));
        if sent {
            *last = Some(Instant::now());
        }
        sent
    }

    /// 🔒️ Closes the call: waits until the last pushed row is old enough not to share a read with the response, then refuses every later row.
    fn answer(&self) {
        let mut last = self.last_published.lock().expect("progress gate lock poisoned");
        if let Some(sent) = *last {
            std::thread::sleep(minimum_gap().saturating_sub(sent.elapsed()));
        }
        self.answered.store(true, Ordering::Release);
        *last = None;
    }
}

/// 📈️ What the `tools/call` running on this thread asked to be told about: the client's own opaque
/// `_meta.progressToken` and the connection to push it down. Both are needed — a token with no sink
/// has nowhere to go, and a sink with no token has nothing the client could correlate.
#[derive(Clone)]
pub struct ProgressBinding {
    pub token: serde_json::Value,
    pub slot: NotificationSlot,
    gate: Arc<ProgressGate>,
}

impl ProgressBinding {
    pub fn new(token: serde_json::Value, slot: NotificationSlot) -> Self {
        Self { token, slot, gate: Arc::new(ProgressGate::new()) }
    }
}

/// 🧭️ Admission and cancellation state belonging to one transport owner.
#[derive(Clone, Default)]
pub struct RequestAdmissions(Arc<Mutex<AdmissionState>>);

#[derive(Default)]
struct AdmissionState {
    next: u64,
    closed: bool,
    activity_active: u64,
    activity_epoch: u64,
    activity_invalid: bool,
    requests: BTreeMap<String, (u64, bool, Vec<String>, Option<ProgressBinding>)>,
    cancellation_wakers: BTreeMap<(String, u64), Vec<Weak<Mutex<Option<std::task::Waker>>>>>,
}

/// 📊️ Request leases retained by one transport owner; this does not assert process-wide idleness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestActivitySnapshot {
    pub active: u64,
    pub epoch: u64,
    pub closed: bool,
}

/// 🎟️ One admitted request generation. Dropping it retires only that generation.
pub struct RequestAdmission {
    owner: RequestAdmissions,
    key: String,
    generation: u64,
}

impl RequestAdmissions {
    pub fn admit(&self, id: &serde_json::Value) -> Option<RequestAdmission> {
        let key = request_key(id);
        let mut state = self.0.lock().expect("request admission lock poisoned");
        if state.closed || state.activity_invalid || state.requests.contains_key(&key) { return None; }
        let Some(generation) = state.next.checked_add(1) else { state.activity_invalid = true; return None };
        let Some(active) = state.activity_active.checked_add(1) else { state.activity_invalid = true; return None };
        let Some(epoch) = state.activity_epoch.checked_add(1) else { state.activity_invalid = true; return None };
        state.next = generation;
        state.activity_active = active;
        state.activity_epoch = epoch;
        state.requests.insert(key.clone(), (generation, false, Vec::new(), None));
        Some(RequestAdmission { owner: self.clone(), key, generation })
    }

    /// 🔎️ Observes only admitted request leases, not jobs, bridge work or other methods.
    pub fn request_activity(&self) -> Option<RequestActivitySnapshot> {
        let state = self.0.lock().expect("request admission lock poisoned");
        (!state.activity_invalid).then_some(RequestActivitySnapshot { active: state.activity_active, epoch: state.activity_epoch, closed: state.closed })
    }

    pub fn cancel(&self, id: &serde_json::Value) -> bool {
        let (jobs, wakers) = {
            let mut state = self.0.lock().expect("request admission lock poisoned");
            let key = request_key(id);
            let Some((generation, cancelled, jobs, _)) = state.requests.get_mut(&key) else { return false };
            *cancelled = true;
            let generation = *generation;
            let jobs = jobs.clone();
            let wakers = state.cancellation_wakers.remove(&(key, generation)).unwrap_or_default();
            (jobs, wakers)
        };
        wake_cancellation(wakers);
        for job in jobs { let _ = job_registry().request_cancel(&job); }
        true
    }

    pub fn close(&self) {
        let (jobs, mut gates, wakers) = {
            let mut state = self.0.lock().expect("request admission lock poisoned");
            if !state.closed {
                match state.activity_epoch.checked_add(1) { Some(epoch) => state.activity_epoch = epoch, None => state.activity_invalid = true }
                state.closed = true;
            }
            let mut jobs = Vec::new();
            let mut gates = Vec::new();
            for (_, _, owned_jobs, progress) in std::mem::take(&mut state.requests).into_values() {
                jobs.extend(owned_jobs);
                gates.extend(progress);
            }
            let wakers = std::mem::take(&mut state.cancellation_wakers).into_values().flatten().collect();
            (jobs, gates, wakers)
        };
        wake_cancellation(wakers);
        let job_gates = {
            let mut bindings = progress_bindings().lock().expect("progress binding lock poisoned");
            jobs.iter().filter_map(|job| {
                bindings.admitted_by_job.remove(job);
                bindings.by_job.remove(job)
            }).collect::<Vec<_>>()
        };
        gates.extend(job_gates);
        for binding in gates { binding.gate.answer(); }
        for job in jobs { let _ = job_registry().request_cancel(&job); }
    }
}

impl RequestAdmission {
    pub fn cancelled(&self) -> bool {
        let state = self.owner.0.lock().expect("request admission lock poisoned");
        state.closed || state.requests.get(&self.key).is_some_and(|(generation, cancelled, _, _)| *generation == self.generation && *cancelled)
    }
}

impl RequestAdmission {
    fn bind_job(&self, job: &str) -> Option<bool> {
        let mut state = self.owner.0.lock().expect("request admission lock poisoned");
        let (generation, cancelled, jobs, _) = state.requests.get_mut(&self.key)?;
        if *generation != self.generation { return None; }
        jobs.push(job.to_owned());
        Some(*cancelled)
    }

    fn bind_progress(&self, binding: &ProgressBinding) -> bool {
        let mut state = self.owner.0.lock().expect("request admission lock poisoned");
        let Some((generation, _, _, progress)) = state.requests.get_mut(&self.key) else { return false };
        if *generation != self.generation { return false; }
        *progress = Some(binding.clone());
        true
    }

    fn jobs(&self) -> Vec<String> {
        let state = self.owner.0.lock().expect("request admission lock poisoned");
        state.requests.get(&self.key).filter(|(generation, _, _, _)| *generation == self.generation).map(|(_, _, jobs, _)| jobs.clone()).unwrap_or_default()
    }
}

/// 🎟️ Holds the reader's admitted generation during dispatch.
pub struct AdmittedRequestScope(Option<Arc<RequestAdmission>>);

pub fn enter_admitted_request_scope(admission: RequestAdmission) -> AdmittedRequestScope {
    AdmittedRequestScope(ACTIVE_ADMISSION.with(|active| active.replace(Some(Arc::new(admission)))))
}

impl Drop for AdmittedRequestScope {
    fn drop(&mut self) {
        ACTIVE_ADMISSION.with(|active| { active.replace(self.0.take()); });
    }
}

impl Drop for RequestAdmission {
    fn drop(&mut self) {
        let (jobs, progress, wakers) = {
            let mut state = self.owner.0.lock().expect("request admission lock poisoned");
            let (jobs, progress) = if state.requests.get(&self.key).is_some_and(|(generation, _, _, _)| *generation == self.generation) {
                state.requests.remove(&self.key).map(|(_, _, jobs, progress)| (jobs, progress)).unwrap_or_default()
            } else { (Vec::new(), None) };
            let wakers = state.cancellation_wakers.remove(&(self.key.clone(), self.generation)).unwrap_or_default();
            (jobs, progress, wakers)
        };
        wake_cancellation(wakers);
        if let Some(binding) = progress { binding.gate.answer(); }
        let mut bindings = progress_bindings().lock().expect("progress binding lock poisoned");
        for job in jobs {
            bindings.by_job.remove(&job);
            bindings.admitted_by_job.remove(&job);
        }
        drop(bindings);
        let mut state = self.owner.0.lock().expect("request admission lock poisoned");
        match (state.activity_active.checked_sub(1), state.activity_epoch.checked_add(1)) {
            (Some(active), Some(epoch)) => { state.activity_active = active; state.activity_epoch = epoch; }
            _ => state.activity_invalid = true,
        }
    }
}

thread_local! {
    static ACTIVE_ADMISSION: RefCell<Option<Arc<RequestAdmission>>> = const { RefCell::new(None) };
    static ACTIVE_PROGRESS: RefCell<Option<ProgressBinding>> = const { RefCell::new(None) };
    static ACTIVE_REQUEST: RefCell<Option<String>> = const { RefCell::new(None) };
    static ACTIVE_DEFERRAL: RefCell<Option<Arc<CallDeferral>>> = const { RefCell::new(None) };
}

/// 🧷️ RAII guard naming the JSON-RPC request whose `tools/call` runs on this thread — with or
/// without a progress token — so every job it mints is cancellable by `notifications/cancelled`.
/// Dropping it forgets a cancel that named this request.
pub struct RequestScope {
    pub previous: Option<String>,
    pub key: Option<String>,
}

impl Drop for RequestScope {
    fn drop(&mut self) {
        let previous = self.previous.take();
        ACTIVE_REQUEST.with(|active| *active.borrow_mut() = previous);
        if let Some(key) = self.key.take() {
            progress_bindings().lock().expect("progress binding lock poisoned").cancelled_requests.retain(|cancelled| cancelled != &key);
        }
    }
}

/// 🆔️ Enters the request scope for one `tools/call`; `None` (a notification) binds nothing.
pub fn enter_request_scope(request_id: Option<&serde_json::Value>) -> RequestScope {
    let key = if ACTIVE_ADMISSION.with(|active| active.borrow().is_some()) { None } else { request_id.map(request_key) };
    let previous = ACTIVE_REQUEST.with(|active| std::mem::replace(&mut *active.borrow_mut(), key.clone()));
    RequestScope { previous, key }
}

/// 🧷️ RAII guard for the thread-local binding — restoring the previous value on drop rather than
/// clearing it, so a nested call can never silence its caller's progress.
pub struct ProgressScope {
    pub previous: Option<ProgressBinding>,
}

impl Drop for ProgressScope {
    fn drop(&mut self) {
        let previous = self.previous.take();
        ACTIVE_PROGRESS.with(|active| *active.borrow_mut() = previous);
    }
}

/// 📈️ Enters the progress scope for one `tools/call`. `binding` is `None` for the ordinary call that
/// carried no `_meta.progressToken`, and the guard still restores correctly.
pub fn enter_progress_scope(binding: Option<ProgressBinding>) -> ProgressScope {
    if let Some(binding) = binding.as_ref() {
        let admission = ACTIVE_ADMISSION.with(|active| active.borrow().clone());
        if admission.as_ref().is_some_and(|admission| !admission.bind_progress(binding)) { binding.gate.answer(); }
    }
    let previous = ACTIVE_PROGRESS.with(|active| std::mem::replace(&mut *active.borrow_mut(), binding));
    ProgressScope { previous }
}

pub fn active_progress_binding() -> Option<ProgressBinding> {
    ACTIVE_PROGRESS.with(|active| active.borrow().clone())
}

/// 🔗️ Job id → the progress binding of the `tools/call` that minted it, plus request id → the job
/// ids minted under it. Both are process-wide because the job registry itself is, and because an
/// incoming `notifications/cancelled` arrives on the transport thread, not the tool's thread.
#[derive(Default)]
struct ProgressBindings {
    by_job: BTreeMap<String, ProgressBinding>,
    admitted_by_job: BTreeMap<String, (Weak<Mutex<AdmissionState>>, String, u64)>,
    jobs_by_request: BTreeMap<String, Vec<String>>,
    cancelled_requests: VecDeque<String>,
}

/// 🛑️ How many cancels for requests that have not minted a job yet are remembered — the stdio reader
/// runs ahead of dispatch by at most the client's pipelined requests, and a cancel for a request that
/// already finished must not accumulate forever.
const CANCELLED_REQUEST_MEMORY: usize = 256;

static PROGRESS_BINDINGS: OnceLock<Mutex<ProgressBindings>> = OnceLock::new();

fn progress_bindings() -> &'static Mutex<ProgressBindings> {
    PROGRESS_BINDINGS.get_or_init(|| Mutex::new(ProgressBindings::default()))
}

fn request_key(request_id: &serde_json::Value) -> String {
    request_id.to_string()
}

/// 🔗️ Binds a freshly-minted job id to whatever progress scope this thread is in — called by
/// `JobRegistry::begin_with_id`, so EVERY job producer in the crate is covered by construction
/// rather than each one remembering to opt in. Outside a scope this is a no-op.
pub fn bind_job_to_active_scope(job_id: &str) {
    let admission = ACTIVE_ADMISSION.with(|active| active.borrow().clone());
    let request = ACTIVE_REQUEST.with(|active| active.borrow().clone());
    let progress = active_progress_binding();
    let cancelled = {
        let mut bindings = progress_bindings().lock().expect("progress binding lock poisoned");
        if let Some(key) = request.as_ref() {
            bindings.jobs_by_request.entry(key.clone()).or_default().push(job_id.to_string());
        }
        if let Some(binding) = progress {
            bindings.by_job.insert(job_id.to_string(), binding);
        }
        let admitted_cancelled = admission.as_ref().is_some_and(|admission| {
            if let Some(cancelled) = admission.bind_job(job_id) {
                bindings.admitted_by_job.insert(job_id.to_owned(), (Arc::downgrade(&admission.owner.0), admission.key.clone(), admission.generation));
                cancelled
            } else {
                bindings.by_job.remove(job_id);
                true
            }
        });
        admitted_cancelled || request.as_ref().is_some_and(|key| bindings.cancelled_requests.contains(key))
    };
    if cancelled {
        let _ = job_registry().request_cancel(job_id);
    }
}

/// 🛑️ `notifications/cancelled`'s effect: every job minted under `request_id` is asked to stop
/// through the job registry (which fires each producer's bound interrupt), and a request that has
/// not minted its job yet is remembered so the job is cancelled the moment it is minted.
pub fn cancel_request(request_id: &serde_json::Value) {
    let key = request_key(request_id);
    let jobs = {
        let mut bindings = progress_bindings().lock().expect("progress binding lock poisoned");
        if !bindings.cancelled_requests.contains(&key) {
            if bindings.cancelled_requests.len() == CANCELLED_REQUEST_MEMORY {
                bindings.cancelled_requests.pop_front();
            }
            bindings.cancelled_requests.push_back(key.clone());
        }
        bindings.jobs_by_request.get(&key).cloned().unwrap_or_default()
    };
    for job_id in jobs {
        let _ = job_registry().request_cancel(&job_id);
    }
}

/// 📈️ Publishes one in-flight `notifications/progress` for `job_id` if it was minted under a progress token
/// whose call is still unanswered — called by `JobRegistry::report_progress`; a terminal transition pushes no row.
pub fn job_progress_changed(job_id: &str, progress: f64, message: Option<&str>) -> bool {
    let binding = {
        let bindings = progress_bindings().lock().expect("progress binding lock poisoned");
        bindings.by_job.get(job_id).cloned()
    };
    let Some(binding) = binding else { return false };
    let mut params = serde_json::json!({ "progressToken": binding.token, "progress": progress.clamp(0.0, 1.0), "total": 1.0 });
    if let Some(message) = message {
        if let Some(object) = params.as_object_mut() {
            object.insert("message".to_string(), serde_json::json!(message));
        }
    }
    binding.gate.push(&binding.slot, params)
}

/// 📈️ Publishes one `notifications/progress` for the `tools/call` running on this thread while it waits on work no job
/// of its own carries — an authority refresh of the hub binding, a network byte budget refill — so a client that sent a
/// `_meta.progressToken` hears what the call waits for instead of silence. Outside a progress scope nothing is published.
pub fn publish_call_progress(progress: f64, message: &str) -> bool {
    if let Some(job) = ACTIVE_DEFERRAL.with(|active| active.borrow().as_ref().and_then(|deferral| deferral.job())) {
        return job_registry().report_progress(&job, progress, Some(message.to_string()));
    }
    let Some(binding) = active_progress_binding() else { return false };
    let params = serde_json::json!({ "progressToken": binding.token, "progress": progress.clamp(0.0, 1.0), "total": 1.0, "message": message });
    binding.gate.push(&binding.slot, params)
}

/// 🔒️ Answers the `tools/call` running on this thread: its progress token stops accepting rows and every job bound under it forgets the token, so a job that outlives the call pushes nothing under an answered token. Call it right before the response is returned.
pub fn answer_active_call() {
    if let Some(binding) = active_progress_binding() {
        binding.gate.answer();
    }
    if let Some(admission) = ACTIVE_ADMISSION.with(|active| active.borrow().clone()) {
        let jobs = admission.jobs();
        let mut bindings = progress_bindings().lock().expect("progress binding lock poisoned");
        for job in jobs { bindings.by_job.remove(&job); }
        return;
    }
    let Some(key) = ACTIVE_REQUEST.with(|active| active.borrow().clone()) else { return };
    let mut bindings = progress_bindings().lock().expect("progress binding lock poisoned");
    let jobs = bindings.jobs_by_request.get(&key).cloned().unwrap_or_default();
    for job in jobs {
        bindings.by_job.remove(&job);
    }
}

/// 🧹️ Forgets a terminal job's binding — a long-lived stdio process must not accumulate one entry
/// per job it ever ran.
pub fn release_job_binding(job_id: &str) {
    let mut bindings = progress_bindings().lock().expect("progress binding lock poisoned");
    bindings.by_job.remove(job_id);
    if let Some((owner, key, generation)) = bindings.admitted_by_job.remove(job_id) {
        if let Some(owner) = owner.upgrade() {
            let mut state = owner.lock().expect("request admission lock poisoned");
            if let Some((current, _, jobs, _)) = state.requests.get_mut(&key) {
                if *current == generation { jobs.retain(|candidate| candidate != job_id); }
            }
        }
    }
    for jobs in bindings.jobs_by_request.values_mut() {
        jobs.retain(|candidate| candidate != job_id);
    }
    bindings.jobs_by_request.retain(|_, jobs| !jobs.is_empty());
}

/// 🛑️ Every job id minted under `request_id` — what `notifications/cancelled` maps onto.
pub fn jobs_for_request(request_id: &serde_json::Value) -> Vec<String> {
    let bindings = progress_bindings().lock().expect("progress binding lock poisoned");
    bindings.jobs_by_request.get(&request_key(request_id)).cloned().unwrap_or_default()
}

fn wake_cancellation(wakers: Vec<Weak<Mutex<Option<std::task::Waker>>>>) {
    for cell in wakers.into_iter().filter_map(|cell| cell.upgrade()) {
        let waker = cell.lock().expect("request cancellation waker lock poisoned").take();
        if let Some(waker) = waker { waker.wake(); }
    }
}

/// 🛑️ A non-owning cancellation signal for the exact admitted request generation.
pub struct RequestCancellationWatch {
    owner: Weak<Mutex<AdmissionState>>,
    key: String,
    generation: u64,
    waker: Arc<Mutex<Option<std::task::Waker>>>,
}
impl std::future::Future for RequestCancellationWatch {
    type Output = ();
    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<()> {
        let Some(owner) = self.owner.upgrade() else { return std::task::Poll::Ready(()) };
        let state = owner.lock().expect("request admission lock poisoned");
        if state.closed || !state.requests.get(&self.key).is_some_and(|(generation, cancelled, _, _)| *generation == self.generation && !*cancelled) {
            return std::task::Poll::Ready(())
        }
        *self.waker.lock().expect("request cancellation waker lock poisoned") = Some(cx.waker().clone());
        std::task::Poll::Pending
    }
}

/// 👁️ Captures a wakeable observer without extending the active admission's lifetime.
pub fn active_request_cancellation_watch() -> Option<RequestCancellationWatch> {
    let admission = ACTIVE_ADMISSION.with(|active| active.borrow().clone())?;
    let waker = Arc::new(Mutex::new(None));
    let mut state = admission.owner.0.lock().expect("request admission lock poisoned");
    let watchers = state.cancellation_wakers.entry((admission.key.clone(), admission.generation)).or_default();
    watchers.retain(|watcher| watcher.strong_count() != 0);
    watchers.push(Arc::downgrade(&waker));
    Some(RequestCancellationWatch { owner: Arc::downgrade(&admission.owner.0), key: admission.key.clone(), generation: admission.generation, waker })
}

/// 🛑️ Whether the `tools/call` running on this thread was asked to stop — by `notifications/cancelled`
/// naming its request, or by a cancel of any job minted under it (the shell's `AgentCancel` flips the
/// tool call's own job). A call that blocks on a human (a parked approval) polls this, so a stop ends
/// the wait instead of its deadline. Outside a request scope nothing can name the call: `false`.
pub fn active_request_cancel_requested() -> bool {
    if let Some(admission) = ACTIVE_ADMISSION.with(|active| active.borrow().clone()) {
        return admission.cancelled() || admission.jobs().iter().any(|job| job_registry().is_cancel_requested(job));
    }
    let Some(key) = ACTIVE_REQUEST.with(|active| active.borrow().clone()) else { return false };
    let jobs = {
        let bindings = progress_bindings().lock().expect("progress binding lock poisoned");
        if bindings.cancelled_requests.contains(&key) {
            return true;
        }
        bindings.jobs_by_request.get(&key).cloned().unwrap_or_default()
    };
    jobs.iter().any(|job_id| job_registry().is_cancel_requested(job_id))
}

//#endregion 🔖️Progress

//#region 🔖️Deferral

/// ⏳️ What the two threads of one deferrable `tools/call` share: the job it became once it was answered with a handle,
/// and whether it is waiting for a human, during which it is never deferred.
#[derive(Default)]
pub struct CallDeferral {
    job: Mutex<Option<String>>,
    awaiting_human: std::sync::atomic::AtomicUsize,
}

impl CallDeferral {
    /// 🎫️ The job this call became, once deferred.
    pub fn job(&self) -> Option<String> {
        self.job.lock().expect("call deferral lock poisoned").clone()
    }

    /// 🔒️ The job slot, held while either side decides whether the call is answered directly or by handle.
    pub fn job_slot(&self) -> std::sync::MutexGuard<'_, Option<String>> {
        self.job.lock().expect("call deferral lock poisoned")
    }

    /// 🙋️ Whether the call is waiting for a human's decision.
    pub fn awaiting_human(&self) -> bool {
        self.awaiting_human.load(std::sync::atomic::Ordering::Acquire) > 0
    }
}

/// 🙋️ Marks the running call as waiting for a human until dropped.
pub struct HumanWait(Option<Arc<CallDeferral>>);

impl Drop for HumanWait {
    fn drop(&mut self) {
        if let Some(deferral) = &self.0 {
            deferral.awaiting_human.fetch_sub(1, std::sync::atomic::Ordering::Release);
        }
    }
}

/// 🙋️ Enters a human wait of the call on this thread.
pub fn await_human() -> HumanWait {
    let deferral = ACTIVE_DEFERRAL.with(|active| active.borrow().clone());
    if let Some(deferral) = &deferral {
        deferral.awaiting_human.fetch_add(1, std::sync::atomic::Ordering::Release);
    }
    HumanWait(deferral)
}

/// 🧳️ Everything a `tools/call` thread knows about its request, carried to the worker thread that runs the call, so its
/// cancellation, progress and jobs stay the request's own.
pub struct CallContext {
    admission: Option<Arc<RequestAdmission>>,
    progress: Option<ProgressBinding>,
    request: Option<String>,
    deferral: Arc<CallDeferral>,
}

/// 📸️ Captures this thread's request for a worker of the call `deferral` tracks.
pub fn capture_call_context(deferral: Arc<CallDeferral>) -> CallContext {
    CallContext { admission: ACTIVE_ADMISSION.with(|active| active.borrow().clone()), progress: active_progress_binding(), request: ACTIVE_REQUEST.with(|active| active.borrow().clone()), deferral }
}

impl CallContext {
    /// 🧵️ Binds the captured request to this fresh worker thread for the rest of its life.
    pub fn bind(self) {
        ACTIVE_ADMISSION.with(|active| *active.borrow_mut() = self.admission);
        ACTIVE_PROGRESS.with(|active| *active.borrow_mut() = self.progress);
        ACTIVE_REQUEST.with(|active| *active.borrow_mut() = self.request);
        ACTIVE_DEFERRAL.with(|active| *active.borrow_mut() = Some(self.deferral));
    }
}

//#endregion 🔖️Deferral

//#region 🔖️Pagination

/// 📄️ The default page every `*/list` method serves when the client names no `cursor`. Large enough
/// that today's 29 tools and small resource roster are one page (no client sees a behaviour change),
/// small enough that a spec-strict client's paging code is genuinely exercised by a grown catalog.
pub const DEFAULT_PAGE_SIZE: usize = 100;

/// 📄️ An opaque cursor. It is opaque to the CLIENT (the spec's requirement) but not magic: it is the
/// zero-padded next offset behind a fixed prefix, so a malformed or foreign cursor is a loud
/// `INVALID_PARAMS` rather than a silently-wrong page.
const CURSOR_PREFIX: &str = "semio.page.";

pub fn encode_cursor(next_offset: usize) -> String {
    format!("{CURSOR_PREFIX}{next_offset:08}")
}

pub fn decode_cursor(cursor: &str) -> Option<usize> {
    cursor.strip_prefix(CURSOR_PREFIX)?.parse::<usize>().ok()
}

/// 📄️ One page of an already-stably-ordered list, plus the cursor that continues it. An offset past
/// the end is an empty final page, never an error — a client that keeps a cursor across a shrinking
/// list must be able to finish its walk.
pub struct Page<T> {
    pub items: Vec<T>,
    pub next_cursor: Option<String>,
}

pub fn paginate<T>(items: Vec<T>, offset: usize, page_size: usize) -> Page<T> {
    let page_size = page_size.max(1);
    let total = items.len();
    if offset >= total {
        return Page { items: Vec::new(), next_cursor: None };
    }
    let end = offset.saturating_add(page_size).min(total);
    let items: Vec<T> = items.into_iter().skip(offset).take(end - offset).collect();
    let next_cursor = if end < total { Some(encode_cursor(end)) } else { None };
    Page { items, next_cursor }
}

//#endregion 🔖️Pagination

//#region 🧪️Tests
//#endregion 🧪️Tests
