#!/usr/bin/env python3
"""🎫️ The MCP job handle for long tool calls, staged: applies its hunks under a root (the live tree by default, or the build
copy), so that no build sees half of it before it compiles. job-handle.py [--check|--revert] [<root>]; usable more than once."""
import os, sys
flags = [a for a in sys.argv[1:] if a.startswith('--')]
root = next((a for a in sys.argv[1:] if not a.startswith('--')), '/Users/ueli/Documents/semio')
M = os.path.join(root, '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/')
HUNKS = []
def hunk(path, old, new):
    HUNKS.append((path, old, new))
def run():
    texts = {}
    reverting = '--revert' in flags
    for index in (reversed(range(len(HUNKS))) if reverting else range(len(HUNKS))):
        path, old, new = HUNKS[index]
        text = texts.setdefault(path, open(M + path, encoding='utf8').read())
        final = new
        for later_path, later_old, later_new in HUNKS[index + 1:]:
            if later_path == path and later_old in final:
                final = final.replace(later_old, later_new)
        if reverting:
            old, new = new, old
            if new in text and old not in text:
                continue
        elif new in text or final in text:
            continue
        assert text.count(old) == 1 or (path.startswith("🧬️schema/") and text.count(old) > 0), (path, old[:80], text.count(old))
        texts[path] = text.replace(old, new)
    for path, text in texts.items():
        if text != open(M + path, encoding='utf8').read():
            print('reverted' if '--revert' in flags else 'applied', path)
            if '--check' not in flags:
                open(M + path, 'w', encoding='utf8').write(text)
N = '📣️notify/🦀️.rs'
hunk(N, '''    static ACTIVE_REQUEST: RefCell<Option<String>> = const { RefCell::new(None) };
}''', '''    static ACTIVE_REQUEST: RefCell<Option<String>> = const { RefCell::new(None) };
    static ACTIVE_DEFERRAL: RefCell<Option<Arc<CallDeferral>>> = const { RefCell::new(None) };
}''')
hunk(N, '''pub fn publish_call_progress(progress: f64, message: &str) -> bool {
    let Some(binding)''', '''pub fn publish_call_progress(progress: f64, message: &str) -> bool {
    if let Some(job) = ACTIVE_DEFERRAL.with(|active| active.borrow().as_ref().and_then(|deferral| deferral.job())) {
        return job_registry().report_progress(&job, progress, Some(message.to_string()));
    }
    let Some(binding)''')
hunk(N, '''//#endregion 🔖️Progress
''', '''//#endregion 🔖️Progress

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
''')
A = '🛡️policy/🙋️approval-coordinator/🦀️.rs'
hunk(A, '''    pub fn resolve(&self, request: &ApprovalRequest<'_>) -> ApprovalResolution {
''', '''    pub fn resolve(&self, request: &ApprovalRequest<'_>) -> ApprovalResolution {
        let _human = await_human();
''')
hunk(A, 'use semio_os_mcp_wire::notify::active_request_cancel_requested;', 'use semio_os_mcp_wire::notify::{active_request_cancel_requested, await_human};')
S = '🧬️schema/📐️tool-shapes/🦀️.rs'
hunk(S, '''/// 🧯️ Widens one tool's `outputSchema`''', '''/// ⏳️ The answer of a call that outlived its wait: the job it became, read with `job_get` and stopped with `job_cancel`.
pub fn deferred_call_shape() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "description": "The call is still running as a job: read its result with job_get, stop it with job_cancel.",
        "properties": { "status": { "const": "RUNNING" }, "jobHandle": { "type": "string" }, "tool": { "type": "string" } },
        "required": ["status", "jobHandle", "tool"],
        "additionalProperties": false,
    })
}

/// 🧯️ Widens one tool's `outputSchema`''')
U = '🖥️ui/🦀️.rs'
hunk(U, '''use semio_os_mcp_wire::job_registry::{job_registry, no_such_job_error};''', '''use semio_os_mcp_wire::job_registry::{job_registry, no_such_job_error};
use semio_os_mcp_wire::notify::{CallDeferral, capture_call_context};
use semio_os_mcp_wire::tool_shapes::deferred_call_shape;''')
hunk(U, '''/// 🖥️ Registers UI actions and job tools, using the gateway-owned handle table for job access.''', '''/// ⏳️ How long a deferrable call is waited for before it is answered with its job handle.
pub const DEFERRABLE_CALL_WAIT: std::time::Duration = std::time::Duration::from_secs(20);

/// 🎫️ Lets the calls of `tools` outlive their answer: one that is not done after `wait`, and is not waiting for a human,
/// answers with a job handle and keeps running under the same request; `job_get` reads its result and `job_cancel` stops
/// it through the cancellation the call already polls.
pub fn defer_long_calls(registry: &mut InMemoryToolRegistry, jobs: &JobAccess, tools: &[&str], wait: std::time::Duration) {
    for &name in tools {
        let Some(handler) = registry.handlers.get(name).cloned() else { continue };
        if let Some(branches) = registry.tools.get_mut(name).and_then(|tool| tool.output_schema.as_mut()).and_then(|schema| schema.get_mut("anyOf")).and_then(serde_json::Value::as_array_mut) {
            branches.push(deferred_call_shape());
        }
        let (access, tool) = (jobs.clone(), name.to_string());
        let run: Arc<dyn Fn(serde_json::Value) -> CallToolResult + Send + Sync> = Arc::new(move |arguments| run_deferrable(&access, &tool, Arc::clone(&handler), arguments, wait));
        registry.handlers.insert(name.to_string(), run);
    }
}

#[cfg(target_arch = "wasm32")]
fn run_deferrable(_access: &JobAccess, _tool: &str, handler: Arc<dyn Fn(serde_json::Value) -> CallToolResult + Send + Sync>, arguments: serde_json::Value, _wait: std::time::Duration) -> CallToolResult {
    handler(arguments)
}

#[cfg(not(target_arch = "wasm32"))]
fn run_deferrable(access: &JobAccess, tool: &str, handler: Arc<dyn Fn(serde_json::Value) -> CallToolResult + Send + Sync>, arguments: serde_json::Value, wait: std::time::Duration) -> CallToolResult {
    let internal = |message: String| CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::Internal, message));
    let deferral = Arc::new(CallDeferral::default());
    let context = capture_call_context(Arc::clone(&deferral));
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    let (shared, handles) = (Arc::clone(&deferral), Arc::clone(&access.handles));
    let spawned = std::thread::Builder::new().name(format!("mcp-{tool}")).spawn(move || {
        context.bind();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handler(arguments))).unwrap_or_else(|_| CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::Internal, "the call ended without an answer")));
        let slot = shared.job_slot();
        match slot.as_deref() {
            Some(job_id) => {
                settle_deferred(job_id, result);
                handles.renew_job(job_id, job_now_ms());
            }
            None => {
                let _ = sender.send(result);
            }
        }
    });
    if let Err(error) = spawned {
        return internal(format!("could not start the call: {error}"));
    }
    loop {
        match receiver.recv_timeout(wait) {
            Ok(result) => return result,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return internal("the call ended without an answer".to_string()),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                let mut slot = deferral.job_slot();
                if let Ok(result) = receiver.try_recv() {
                    return result;
                }
                if deferral.awaiting_human() {
                    continue;
                }
                let job_id = job_registry().begin_worker_owned("tool.call");
                job_registry().report_progress(&job_id, 0.0, Some(format!("`{tool}` is running")));
                let handle = access.handles.mint(HandleKind::Job, access.session.clone(), Attachment::Capability { capability_id: tool.to_string() }, serde_json::json!({ "version": 1, "kind": "follow-up", "jobId": job_id }), job_now_ms());
                *slot = Some(job_id);
                return CallToolResult::ok(vec![ContentBlock::Text { text: format!("{tool} is still running — read it with job_get, stop it with job_cancel") }], Some(serde_json::json!({ "status": "RUNNING", "jobHandle": handle, "tool": tool })));
            }
        }
    }
}

/// 🏁️ Records the answer of a deferred call on its job: its data, the caller's cancel, or its typed error.
#[cfg(not(target_arch = "wasm32"))]
fn settle_deferred(job_id: &str, result: CallToolResult) {
    let jobs = job_registry();
    if !result.is_error {
        jobs.succeed(job_id, result.structured_content.unwrap_or(serde_json::Value::Null));
    } else if jobs.is_cancel_requested(job_id) {
        jobs.mark_cancelled(job_id);
    } else {
        let error = result.structured_content.and_then(|payload| serde_json::from_value(payload).ok()).unwrap_or_else(|| GatewayError::new(GatewayErrorCode::Internal, "the call failed without a typed error"));
        jobs.fail(job_id, error);
    }
}

/// 🖥️ Registers UI actions and job tools, using the gateway-owned handle table for job access.''')
G = '🦀️.rs'
hunk(G, '''use semio_os_mcp_tools_gateway::ui::{register_conversation_tools, register_ui_tools, JobAccess};''', '''use semio_os_mcp_tools_gateway::ui::{DEFERRABLE_CALL_WAIT, defer_long_calls, register_conversation_tools, register_ui_tools, JobAccess};''')
hunk(G, '''    register_ui_tools(&mut registry, bridge, workspace, principal, JobAccess::new(actions.handles().clone(), default_session()), actions, default_session());
''', '''    let jobs = JobAccess::new(actions.handles().clone(), default_session());
    register_ui_tools(&mut registry, bridge, workspace, principal, jobs.clone(), actions, default_session());
    defer_long_calls(&mut registry, &jobs, &["action_invoke", "history_apply", "view_apply"], DEFERRABLE_CALL_WAIT);
''')
Q = '🖥️ui/🧪️tests/🔬️quick/🦀️.rs'
hunk(Q, '''fn open_dialog_cases_text() -> &'static str {''', '''#[test]
fn a_call_that_outlives_its_wait_becomes_a_job_and_keeps_its_answer_and_cancel() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../🧫️fixtures/⏳️deferred-call/🔣️.json")).unwrap();
    for (ordinal, case) in law["cases"].as_array().unwrap().iter().enumerate() {
        let handles = Arc::new(HandleTable::new());
        let session = SessionHandle::new("deferred");
        let mut registry = semio_os_mcp_wire::protocol::InMemoryToolRegistry::new();
        let (delay, answer) = (Duration::from_millis(case["delayMs"].as_u64().unwrap()), case["answer"].as_str().unwrap().to_string());
        registry.register(semio_os_mcp_wire::protocol::Tool::new("slow", serde_json::json!({ "type": "object" })), move |_| {
            let started = Instant::now();
            while started.elapsed() < delay {
                if semio_os_mcp_wire::notify::active_request_cancel_requested() {
                    return semio_os_mcp_wire::protocol::CallToolResult::tool_error(&semio_os_mcp_foundation::errors::GatewayError::new(GatewayErrorCode::Cancelled, "cancelled"));
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            match answer.as_str() {
                "error" => semio_os_mcp_wire::protocol::CallToolResult::tool_error(&semio_os_mcp_foundation::errors::GatewayError::new(GatewayErrorCode::PreconditionFailed, "refused")),
                _ => semio_os_mcp_wire::protocol::CallToolResult::ok(Vec::new(), Some(serde_json::json!({ "done": true }))),
            }
        }).unwrap();
        crate::ui::defer_long_calls(&mut registry, &JobAccess::new(handles.clone(), session.clone()), &["slow"], Duration::from_millis(case["waitMs"].as_u64().unwrap()));
        let request = serde_json::json!(format!("deferred-{ordinal}"));
        let _scope = semio_os_mcp_wire::notify::enter_request_scope(Some(&request));
        let reply = semio_os_mcp_wire::protocol::ToolRegistry::call(&registry, "slow", serde_json::json!({})).unwrap();
        let body = reply.structured_content.unwrap();
        if case["jobStatus"].is_null() {
            assert_eq!(body["done"], true, "{}", case["name"]);
            continue;
        }
        assert_eq!(body["status"], "RUNNING", "{}", case["name"]);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        let job_id = handles.resolve_job(body["jobHandle"].as_str().unwrap(), &session, now).unwrap().payload["jobId"].as_str().unwrap().to_string();
        if case["cancel"].as_bool().unwrap() {
            job_registry().request_cancel(&job_id).unwrap();
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        let settled = loop {
            let snapshot = job_registry().snapshot(&job_id).unwrap().to_json();
            if !matches!(snapshot["status"].as_str(), Some("pending" | "running" | "PENDING" | "RUNNING")) {
                break snapshot;
            }
            assert!(Instant::now() < deadline, "{}", case["name"]);
            std::thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(settled["status"].as_str().unwrap().to_lowercase(), case["jobStatus"].as_str().unwrap(), "{}", case["name"]);
    }
}

fn open_dialog_cases_text() -> &'static str {''')
H = '🏠️workspace/🕰️artifact-history/🦀️.rs'
hunk(H, '''        static WRITES: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _writes = WRITES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
''', '''        static WRITES: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _writes = WRITES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        // a cancel is answered before the verb is sent (not done) or ignored after it (done): nothing is cut off midway
        let (asked, quiet) = (caller.scope, ActivationScope::detached());
        let caller = &HistoryCaller { principal: caller.principal, session: caller.session, scope: &quiet, now_ms: caller.now_ms };
''')
hunk(H, '''        caller.scope.checkpoint().map_err(|_| cancelled())?;
        let refused = match subject {''', '''        asked.checkpoint().map_err(|_| cancelled())?;
        let refused = match subject {''')
D = '🔀️dispatch/🦀️.rs'
hunk(D, '''                        let after = match self.exchange_one(record.instance, AppCommand::ReadHistory) {
                            Ok(AppFrame::HistorySnapshot(revision)) => revision,
                            _ => current.clone(),
                        };
''', '''                        let after = match self.exchange_one(record.instance, AppCommand::ReadHistory) {
                            Ok(AppFrame::HistorySnapshot(revision)) => revision,
                            _ => current.clone(),
                        };
                        // the log grew while the applied head stayed: the edit was recorded on a line that does not show it
                        if !record.ops.document.is_empty() && after.head_edit_id == current.head_edit_id && after.cursor != current.cursor {
                            return Err(edit_not_applied_error(&edit_id));
                        }
''')
hunk(D, '''/// 🧾️ The warnings the gateway itself wrote stay plain;''', '''/// 🕳️ A committed edit the applied history does not show: the call must not answer that it succeeded. The edit is kept in
/// the log; a checked-out checkpoint is the known way there, and a new alternative makes later edits apply again.
fn edit_not_applied_error(edit_id: &str) -> GatewayError {
    GatewayError::new(GatewayErrorCode::PreconditionFailed, format!("edit {edit_id} was recorded but is not applied to the document")).with_details(serde_json::json!({
        "reason": "editNotApplied",
        "editId": edit_id,
        "remedy": {
            "en": "The history views a checked-out checkpoint: create an alternative (history_apply createAlternative), then repeat the edit.",
            "de": "Die Historie zeigt einen ausgecheckten Prüfpunkt: eine Alternative anlegen (history_apply createAlternative), dann die Änderung wiederholen.",
        },
    }))
}

/// 🧾️ The warnings the gateway itself wrote stay plain;''')
R = '🧬️schema/📋️reports/🦀️.rs'
hunk(R, '''#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct RevisionStamp {
    pub artifact_id: String,
    pub head_edit_id: String,
    pub cursor: String,
}''', '''#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct RevisionStamp {
    pub artifact_id: String,
    pub head_edit_id: String,
    pub cursor: String,
    /// 🌿️ The line the head is on when it is not the trunk, so an edit that started a new line names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
}

/// ⚖️ A stamp names a position; `line` only names the line that position is on and never makes a stamp stale.
impl PartialEq for RevisionStamp {
    fn eq(&self, other: &Self) -> bool {
        (&self.artifact_id, &self.head_edit_id, &self.cursor) == (&other.artifact_id, &other.head_edit_id, &other.cursor)
    }
}

impl Eq for RevisionStamp {}''')
hunk('🔀️dispatch/🔌️channel-port/🦀️.rs', 'cursor: format!("gen-{}", self.generation) }', 'cursor: format!("gen-{}", self.generation), line: None }')
hunk('🐚️channel/🦀️.rs', 'cursor: field_str(value, "cursor")? })),', 'cursor: field_str(value, "cursor")?, line: value["line"].as_str().map(str::to_string) })),')
AH = '🏠️workspace/🕰️artifact-history/🦀️.rs'
hunk(AH, 'head_edit_id: head, cursor: cursor.to_string() },', 'head_edit_id: head, cursor: cursor.to_string(), line: None },')
hunk(AH, 'cursor: applied_count.to_string() },', 'cursor: applied_count.to_string(), line: None },')
hunk('🏠️workspace/🛂️gateway-backend/🔬️probe-documents/🦀️.rs', 'cursor: ids.len().to_string() }', 'cursor: ids.len().to_string(), line: None }')
AF = '🏠️workspace/🧩️artifact-app-frames/🦀️.rs'
hunk(AF, '''        let (head_edit_id, cursor) = revision_of(&bytes)''', '''        let (head_edit_id, cursor, line) = revision_of(&bytes)''')
hunk(AF, '''Ok(RevisionStamp { artifact_id: self.stamped_artifact_id(), head_edit_id, cursor })''', '''Ok(RevisionStamp { artifact_id: self.stamped_artifact_id(), head_edit_id, cursor, line })''')
hunk(AF, '''fn revision_of(bytes: &[u8]) -> Option<(String, String)> {''', '''fn revision_of(bytes: &[u8]) -> Option<(String, String, Option<String>)> {''')
hunk(AF, '''value["cursor"].as_u64()?.to_string()))''', '''value["cursor"].as_u64()?.to_string(), value["line"].as_str().map(str::to_string)))''')
OLD = '"headEditId": { "type": "string" }, "cursor": { "type": "string" }'
NEW = OLD + ', "line": { "type": "string" }'
for shapes in ('🧬️schema/🧭️core-and-mutation-tool-schemas/🦀️.rs', '🧬️schema/🕰️history-tool-schemas/🦀️.rs'):
    hunk(shapes, OLD, NEW)
for test, literals in (('🐚️channel/🧪️tests/🔬️quick/🦀️.rs', ['cursor: "7".to_string() }']), ('🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs', ['cursor: "gen-0".into() }']), ('🧬️schema/🧪️tests/🔬️quick/🦀️.rs', ['head_edit_id: "edit-7".into(), cursor: "c0".into() }', 'head_edit_id: "edit-6".into(), cursor: "c0".into() }', 'head_edit_id: "edit-7".into(), cursor: "c1".into() }'])):
    for literal in literals:
        hunk(test, literal, literal[:-2] + ', line: None }')
V = '🔀️dispatch/🦀️.rs'
hunk(V, '''            other => return Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from ReadHistory: {other:?}"))),
        };
        let untrusted = untrusted_capability_output(serde_json::json!({ "output": output, "diagnostics": diagnostics }), Some(&after), artifact_kind);''', '''            other => return Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from ReadHistory: {other:?}"))),
        };
        if mutations > 0 && after.head_edit_id == before.head_edit_id && after.cursor != before.cursor {
            return Err(edit_not_applied_error(invocation_id));
        }
        let untrusted = untrusted_capability_output(serde_json::json!({ "output": output, "diagnostics": diagnostics }), Some(&after), artifact_kind);''')
# artifact_create answers as a job too, and a call that may outlive its answer opens its guest under the job's bound
hunk(G, '''&["action_invoke", "history_apply", "view_apply"]''', '''&["action_invoke", "history_apply", "view_apply", "artifact_create"]''')
CP = '🔀️dispatch/🔌️channel-port/🦀️.rs'
hunk(CP, '''pub const ACTIVATION_CANCELLED_FAULT_CODE: &str = "job.cancelled";
''', '''pub const ACTIVATION_CANCELLED_FAULT_CODE: &str = "job.cancelled";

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
''')
hunk(U, '''        context.bind();
''', '''        context.bind();
        semio_os_mcp_port::channel_port::mark_call_deferrable();
''')
BU = '🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits/🦀️.rs'
hunk(BU, '''pub(super) const INSTANCE_OPEN_WALL_BUDGET: std::time::Duration = std::time::Duration::from_secs(210);
''', '''pub(super) const INSTANCE_OPEN_WALL_BUDGET: std::time::Duration = std::time::Duration::from_secs(210);

/// ⏱️ The same bound for a call that is answered with a job handle: no client waits on it, its progress is readable and
/// it can be cancelled, so a slow open is not an error before the job's own bound.
#[cfg(not(target_arch = "wasm32"))]
pub(super) const DEFERRED_OPEN_WALL_BUDGET: std::time::Duration = std::time::Duration::from_secs(600);
''')
IN = '🏠️workspace/📨️plugin-artifact-channel/🧩️instances/🦀️.rs'
hunk(IN, '''        let deadline = scope.clamp_before(std::time::Instant::now() + INSTANCE_OPEN_WALL_BUDGET, std::time::Duration::ZERO);''', '''        let budget = if semio_os_mcp_port::channel_port::call_is_deferrable() { DEFERRED_OPEN_WALL_BUDGET } else { INSTANCE_OPEN_WALL_BUDGET };
        let deadline = scope.clamp_before(std::time::Instant::now() + budget, std::time::Duration::ZERO);''')
AR = '🗿️artifact/🦀️.rs'
hunk(AR, '''        jobs.bind_cancel(&job_id, move || hook.cancel_now());
        let base = serde_json::json!({ "jobId": job_id, "artifactId": artifact_id, "kind": kind, "pluginId": declared.plugin_id, "appId": declared.app_id });
        let reporter = job_id.clone();
        let scope = ActivationScope::new(cancel, move |phase, fraction| {
            job_registry().report_progress(&reporter, ARTIFACT_CREATE_ACTIVATION_START + ARTIFACT_CREATE_ACTIVATION_SPAN * phase.at(fraction), Some(format!("creating: {}", phase.id())));
        });''', '''        jobs.bind_cancel(&job_id, move || hook.cancel_now());
        let base = serde_json::json!({ "jobId": job_id, "artifactId": artifact_id, "kind": kind, "pluginId": declared.plugin_id, "appId": declared.app_id });
        let reporter = job_id.clone();
        let call = cancel.clone();
        let scope = ActivationScope::new(cancel, move |phase, fraction| {
            let (progress, message) = (ARTIFACT_CREATE_ACTIVATION_START + ARTIFACT_CREATE_ACTIVATION_SPAN * phase.at(fraction), format!("creating: {}", phase.id()));
            // the job handle of a deferred call carries the progress and the cancel the caller sees
            publish_call_progress(progress, &message);
            if active_request_cancel_requested() {
                call.cancel_now();
            }
            job_registry().report_progress(&reporter, progress, Some(message));
        });''')
hunk(AR, '''            Err(_) if jobs.is_cancel_requested(&job_id) => {''', '''            Err(_) if jobs.is_cancel_requested(&job_id) || active_request_cancel_requested() => {''')
hunk(AR, '''use semio_os_mcp_wire::job_registry::{job_registry, JobRegistry};''', '''use semio_os_mcp_wire::job_registry::{job_registry, JobRegistry};
use semio_os_mcp_wire::notify::{active_request_cancel_requested, publish_call_progress};''')
hunk(Q, '''        registry.register(semio_os_mcp_wire::protocol::Tool::new("slow", serde_json::json!({ "type": "object" })), move |_| {
''', '''        registry.register(semio_os_mcp_wire::protocol::Tool::new("slow", serde_json::json!({ "type": "object" })), move |_| {
            assert_eq!(semio_os_mcp_port::channel_port::call_is_deferrable(), true, "a deferrable call knows it may outlive its answer");
''')
# the revision part's law reads the line too
AFT = '🏠️workspace/🧩️artifact-app-frames/🧪️tests/🧫️fixtures/revision-part.json'
hunk(AF, '''read.map(|(head, cursor)| serde_json::json!({ "headEditId": head, "cursor": cursor }))''', '''read.map(|(head, cursor, line)| {
                let mut stamp = serde_json::json!({ "headEditId": head, "cursor": cursor });
                if let Some(line) = line {
                    stamp["line"] = line.into();
                }
                stamp
            })''')
hunk(AFT, '''  { "id": "not-a-revision",''', '''  { "id": "a-document-on-another-line", "part": { "headEditId": "edit-b1220b54cc0eaa6e", "cursor": 4, "canUndo": true, "canRedo": false, "line": "alternative-17a206218f40f2ef" }, "stamp": { "headEditId": "edit-b1220b54cc0eaa6e", "cursor": "4", "line": "alternative-17a206218f40f2ef" } },
  { "id": "not-a-revision",''')
run()
