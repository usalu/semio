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
    for path, old, new in HUNKS:
        text = texts.setdefault(path, open(M + path, encoding='utf8').read())
        if '--revert' in flags:
            old, new = new, old
            if new in text and old not in text:
                continue
        elif new in text:
            continue
        assert text.count(old) == 1, (path, old[:80], text.count(old))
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
run()
