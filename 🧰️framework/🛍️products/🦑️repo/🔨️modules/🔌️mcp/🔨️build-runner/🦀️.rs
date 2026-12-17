//! 🔨 Executes planned MCP build operations: operations the catalogue declares native-owned run through the installed native repo executable, the same one a shell call uses.

use super::{process::Process, BuildInvocation, BuildPolicy, BuildSurface, BuildTool, CallToolParams, CallToolResult, Content, Context, Error, HandlerError, Progress, Server};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

mod action_receipt;
mod agent_sessions;
mod pressure_history;
mod remote_cache_status;
mod structured_result;
mod result_preview;
mod task_plan;

#[derive(Clone)]
struct Agent {
    name: String,
    session: String,
    lane: String,
    address: String,
}

/// 👁️ A task lifecycle that a repository frontend can display without taking ownership.
#[derive(Clone, Debug)]
pub struct BuildActivity {
    pub id: String,
    pub tool: String,
    pub agent: String,
    pub sequence: u64,
    pub updates: u64,
    pub outcome: BuildActivityOutcome,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildActivityOutcome { Running, Finished(i32), Cancelled, FailedToStart, OutcomeUnavailable }

pub type BuildObserver = std::sync::Arc<dyn Fn(&Path, BuildActivity) + Send + Sync>;

static NEXT_ACTIVITY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

struct Runtime {
    observer: Option<BuildObserver>,
    binary: PathBuf,
    native: PathBuf,
    root: Box<dyn Fn(&Context) -> Result<PathBuf, HandlerError> + Send + Sync>,
    sessions: agent_sessions::Sessions,
    running: Mutex<usize>,
    available: Condvar,
}

struct Permit<'a>(&'a Runtime);

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        let mut running = self.0.running.lock().unwrap_or_else(|e| e.into_inner());
        *running -= 1;
        self.0.available.notify_one();
    }
}

fn bounded(text: &str, limit: usize) -> &str {
    let mut end = limit.min(text.len());
    while !text.is_char_boundary(end) { end -= 1; }
    &text[..end]
}

/// 🧭 The executable that serves a tool: the installed native entry for a native-owned operation, else this server's own executable.
pub(super) fn executable<'a>(tool: &BuildTool, own: &'a Path, native: &'a Path) -> &'a Path { if tool.native { native } else { own } }

impl Runtime {
    fn acquire(&self, limit: usize, context: &Context, progress: &Progress<'_>) -> Result<Permit<'_>, HandlerError> {
        let mut running = self.running.lock().unwrap_or_else(|e| e.into_inner());
        if *running >= limit {
            drop(running);
            let _ = progress.report(context, 0.0, None, &format!("waiting for a free slot ({limit} running)"));
            running = self.running.lock().unwrap_or_else(|e| e.into_inner());
        }
        while *running >= limit {
            if context.is_cancelled() { return Err(HandlerError::tool("request cancelled")); }
            running = self.available.wait_timeout(running, Duration::from_millis(100)).unwrap_or_else(|e| e.into_inner()).0;
        }
        *running += 1;
        Ok(Permit(self))
    }

    fn agent(&self, process: &Process<'_>, context: &Context, invocation: &BuildInvocation, client: &str) -> Result<Agent, String> {
        let mut args = vec!["session".into(), "open".into(), "--json".into()];
        if invocation.agent.is_empty() {
            args.push(format!("--client={client}"));
            args.push(format!("--owner-pid={}", std::process::id()));
        } else {
            args.push(format!("--agent={}", invocation.agent));
        }
        self.sessions.open(process.root, &args, || context.is_cancelled(), || {
            let outcome = process.run(&args, &BTreeMap::new(), context, Some(Duration::from_secs(60)), |_| {}).map_err(|e| e.to_string())?;
            if outcome.code != 0 || outcome.cancelled { return Err(format!("session open exited {} {}", outcome.code, bounded(&outcome.stderr.text(), 512))); }
            let value: Value = serde_json::from_slice(&outcome.stdout.head).map_err(|e| e.to_string())?;
            let get = |path| value.pointer(path).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string).ok_or_else(|| format!("session response missing {path}"));
            Ok(Agent { name: get("/session/agent/id")?, session: get("/session/id")?, lane: get("/session/resources/cargo/lane").unwrap_or_default(), address: get("/address")? })
        })
    }

    fn call(&self, tool: &BuildTool, policy: &BuildPolicy, context: &Context, params: &CallToolParams, progress: &Progress<'_>) -> Result<CallToolResult, HandlerError> {
        let invalid = |error: &str| Ok(CallToolResult { content: vec![Content::text(&format!("Invalid arguments / Ungültige Argumente: {error}"))], is_error: true, ..Default::default() });
        let mut plan = match tool.plan(&params.arguments, policy) {
            Ok(plan) => plan,
            Err(error) => return invalid(&error),
        };
        let receipt = if tool.supports_action_receipt() {
            match action_receipt::ReceiptRequest::bind(&params.arguments) {
                Ok(receipt) => receipt,
                Err(error) => return invalid(error),
            }
        } else { None };
        let _permit = self.acquire(policy.limits.concurrent, context, progress)?;
        let root = (self.root)(context)?;
        let session = Process { root: &root, binary: &self.native, policy };
        let process = Process { root: &root, binary: executable(tool, &self.binary, &self.native), policy };
        let mut hint = String::new();
        let unattached=||Agent {name:"unattached".into(),session:String::new(),lane:String::new(),address:String::new()};
        let agent = if plan.pressure_history&&plan.agent.is_empty(){unattached()}else{
            let client = progress.session.lock().client_name.clone();
            self.agent(&session, context, &plan, &client).unwrap_or_else(|e| {
                hint = format!("agent session not opened ({e}); the command attaches to its own session");
                unattached()
            })
        };
        if context.is_cancelled() { return Err(HandlerError::tool("request cancelled")); }
        if !agent.address.is_empty() { plan.environment.insert(policy.identity.environment.session.clone(), agent.address.clone()); }
        let mut command = vec!["repo".to_owned()];
        command.extend_from_slice(&plan.argv);
        let observer = self.observer.as_ref().filter(|_| tool.kind == "execute" || tool.remote.is_some());
        let mut activity = observer.map(|_| {
            let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
            let serial = NEXT_ACTIVITY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            BuildActivity {
                id: format!("a-{:x}-{time:x}-{serial:x}", std::process::id()), tool: tool.schema.name.clone(), agent: agent.name.clone(),
                sequence: 0, updates: 0, outcome: BuildActivityOutcome::Running,
            }
        });
        let mut publish = |outcome, updates| {
            if let Some((observe, activity)) = observer.zip(activity.as_mut()) {
                activity.sequence += 1;
                activity.outcome = outcome;
                activity.updates = updates;
                observe(&root, activity.clone());
            }
        };
        let mut events = 0u64;
        let mut started = false;
        let mut last = std::time::Instant::now();
        let _ = progress.report(context, 0.0, None, &format!("starting: {}", command.join(" ")));
        let result = process.run(&plan.argv, &plan.environment, context, None, |message| {
            match message {
                None => { started = true; publish(BuildActivityOutcome::Running, events); }
                Some(message) => {
                    events += 1;
                    let _ = progress.report(context, events as f64, None, message);
                    if last.elapsed() >= Duration::from_millis(policy.limits.progress_interval_ms) {
                        publish(BuildActivityOutcome::Running, events);
                        last = std::time::Instant::now();
                    }
                }
            }
        });
        let stopped = context.is_cancelled();
        let observed = match &result {
            Ok(outcome) if outcome.cancelled || stopped => BuildActivityOutcome::Cancelled,
            Ok(outcome) if outcome.code >= 0 => BuildActivityOutcome::Finished(outcome.code),
            Err(_) if stopped => BuildActivityOutcome::Cancelled,
            _ if started => BuildActivityOutcome::OutcomeUnavailable,
            _ => BuildActivityOutcome::FailedToStart,
        };
        publish(observed, events);
        if context.is_cancelled() { return Err(HandlerError::tool("request cancelled")); }
        let outcome = result.unwrap_or_else(|e| {
            hint = format!("The repo executable could not be run: {e}");
            super::process::Outcome { code: -1, ..Default::default() }
        });
        let _ = progress.report(context, (events + 1) as f64, None, &format!("finished: exit {}", outcome.code));
        let mut ok = outcome.code == 0 && !outcome.cancelled;
        let typed_plan = tool.returns_plan();
        let typed_result = tool.returns_remote_cache_status() || receipt.is_some();
        let complete = outcome.stdout.total == outcome.stdout.head.len();
        let mut omitted_output = None;
        let mut result_code = None;
        let data = if typed_result {
            if ok {
                let stdout = &outcome.stdout;
                let limit = policy.limits.data_bytes;
                let cancelled = || context.is_cancelled();
                let decoded = match &receipt {
                    Some(receipt) => receipt.decode(&stdout.head, stdout.total, limit, &cancelled),
                    None => remote_cache_status::decode(&stdout.head, stdout.total, limit, &cancelled),
                };
                match decoded {
                    Ok(report) => Some(report),
                    Err(error) => {
                        let Some(diagnostic) = error.diagnostic() else { return Err(HandlerError::tool("request cancelled")); };
                        ok = false;
                        result_code = Some(diagnostic.code);
                        omitted_output = diagnostic.omitted_bytes;
                        hint.push(' ');
                        hint.push_str(diagnostic.message);
                        None
                    }
                }
            } else { None }
        } else if typed_plan {
            if ok {
                let mut reject=|message:&str| {
                    ok=false;
                    hint.push_str(message);
                    None
                };
                match task_plan::decode(&outcome.stdout.head,complete,policy.limits.data_bytes,||context.is_cancelled()) {
                    Ok(report)=>Some(report),
                    Err(task_plan::Error::Cancelled)=>return Err(HandlerError::tool("request cancelled")),
                    Err(task_plan::Error::Incomplete)=>reject(" The repo executable returned an incomplete task plan. / Das repo-Programm gab einen unvollständigen Taskplan zurück."),
                    Err(task_plan::Error::Invalid)=>reject(" The repo executable returned an invalid task plan. / Das repo-Programm gab einen ungültigen Taskplan zurück."),
                    Err(task_plan::Error::TooLarge(bytes))=>{
                        omitted_output=Some(bytes);
                        reject(" The task plan exceeds the MCP data limit. / Der Taskplan überschreitet das MCP-Datenlimit.")
                    }
                }
            }else{None}
        }else{
            let report=if plan.pressure_history {
                let report=ok.then(||pressure_history::decode(&outcome.stdout.head,complete,policy.limits.data_bytes)).flatten();
                if report.is_none(){
                    ok=false;
                    hint.push_str(" Native Warden pressure history is unavailable. / Der native Wächter-Speicherdruckverlauf ist nicht verfügbar.");
                }
                Some(report.unwrap_or_else(pressure_history::unavailable))
            }else if complete {
                match serde_json::from_slice::<Value>(&outcome.stdout.head) {
                    Ok(data @ (Value::Object(_) | Value::Array(_)))=>Some(data),
                    _=>None,
                }
            }else{None};
            report.map(|report|{
                let bytes=result_preview::compact_bytes(&report);
                (report,bytes)
            })
        };
        if context.is_cancelled() { return Err(HandlerError::tool("request cancelled")); }
        let include_data = data.as_ref().is_some_and(|(_, bytes)| *bytes <= policy.limits.data_bytes);
        let mut value = json!({
            "version":1,"tool":tool.schema.name,"operation":tool.operation,"ok":ok,"exitCode":outcome.code,
            "cancelled":outcome.cancelled,"durationMs":outcome.elapsed.as_millis() as u64,"command":command,
            "agent":{"id":agent.name,"session":agent.session,"lane":agent.lane},
            "stdout":if include_data || ((typed_plan || typed_result) && outcome.code==0) { String::new() } else { outcome.stdout.text() },"stderr":outcome.stderr.text(),
            "truncated":{"stdout":!include_data && outcome.stdout.truncated(),"stderr":outcome.stderr.truncated()},"progressEvents":outcome.events
        });
        if !tool.subcommand.is_empty() { value["subcommand"] = json!(tool.subcommand); }
        if !plan.build_tool.is_empty() { value["buildTool"] = json!(plan.build_tool); }
        if let Some(bytes) = omitted_output { value["dataOmitted"] = json!(bytes); }
        if let Some(code) = result_code { value["resultCode"] = json!(code); }
        if let Some((data, bytes)) = data {
            if include_data {
                value["data"] = data;
            } else {
                value["dataOmitted"] = json!(bytes);
                hint.push_str(" The result is larger than the data limit; pass file to write the report to a file.");
            }
        }
        if !hint.is_empty() { value["hint"] = json!(hint.trim()); }
        let status = if ok { "OK" } else { "FAILED" };
        let mut text = format!("{status} {} (exit {}, {}ms)\nagent: {}", command.join(" "), outcome.code, outcome.elapsed.as_millis(), agent.name);
        if !hint.is_empty() { text.push_str(&format!("\nhint: {}", hint.trim())); }
        let preview_limit = policy.limits.text_bytes * 3 / 4;
        if let Some(data) = value.get("data") {
            text.push_str("\n\n");
            text.push_str(&result_preview::pretty_prefix(data, preview_limit));
        } else if let Some(stdout) = value["stdout"].as_str().filter(|stdout| !stdout.is_empty()) {
            text.push_str("\n\n");
            text.push_str(bounded(stdout, preview_limit));
        }
        if let Some(stderr) = value["stderr"].as_str().filter(|stderr| !stderr.is_empty()) {
            text.push_str("\n\n--- stderr ---\n");
            text.push_str(bounded(stderr, policy.limits.text_bytes / 4));
        }
        Ok(CallToolResult { content: vec![Content::text(bounded(&text, policy.limits.text_bytes))], structured_content: Some(value.to_string()), output_schema_declared: true, is_error: !ok })
    }
}

/// 🚪 Mounts native build tools on a repository server using the caller's resolved scope.
pub fn register_build_tools(server: &mut Server, binary: PathBuf, root: PathBuf) -> Result<(), Error> {
    register_build_tools_root(server, binary, None, move |_| Ok(root.clone()), None)
}

pub(super) fn register_build_tools_root(server: &mut Server, binary: PathBuf, native: Option<PathBuf>, root: impl Fn(&Context) -> Result<PathBuf, HandlerError> + Send + Sync + 'static, observer: Option<BuildObserver>) -> Result<(), Error> {
    let runtime = Runtime { observer, native: native.unwrap_or_else(|| binary.clone()), binary, root: Box::new(root), sessions: agent_sessions::Sessions::default(), running: Mutex::new(0), available: Condvar::new() };
    BuildSurface::embedded()?.register(server, move |tool, policy, context, params, progress| runtime.call(tool, policy, context, params, progress))
}
