//! 🔨 Executes planned MCP build operations: operations the catalogue declares native-owned run through the installed native repo executable, the same one a shell call uses.

use super::{process::Process, BuildInvocation, BuildPolicy, BuildSurface, BuildTool, CallToolParams, CallToolResult, Content, Context, Error, HandlerError, Progress, Server};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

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
    sessions: Mutex<BTreeMap<Vec<String>, Agent>>,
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
        if let Some(agent) = self.sessions.lock().unwrap_or_else(|e| e.into_inner()).get(&args) { return Ok(agent.clone()); }
        let outcome = process.run(&args, &BTreeMap::new(), context, Some(Duration::from_secs(60)), |_| {}).map_err(|e| e.to_string())?;
        if outcome.code != 0 || outcome.cancelled { return Err(format!("session open exited {} {}", outcome.code, bounded(&outcome.stderr.text(), 512))); }
        let value: Value = serde_json::from_slice(&outcome.stdout.head).map_err(|e| e.to_string())?;
        let get = |path| value.pointer(path).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string).ok_or_else(|| format!("session response missing {path}"));
        let agent = Agent { name: get("/session/agent/id")?, session: get("/session/id")?, lane: get("/session/resources/cargo/lane").unwrap_or_default(), address: get("/address")? };
        self.sessions.lock().unwrap_or_else(|e| e.into_inner()).insert(args, agent.clone());
        Ok(agent)
    }

    fn call(&self, tool: &BuildTool, policy: &BuildPolicy, context: &Context, params: &CallToolParams, progress: &Progress<'_>) -> Result<CallToolResult, HandlerError> {
        let mut plan = match tool.plan(&params.arguments, policy) {
            Ok(plan) => plan,
            Err(e) => return Ok(CallToolResult { content: vec![Content::text(&format!("Invalid arguments / Ungültige Argumente: {e}"))], is_error: true, ..Default::default() }),
        };
        let _permit = self.acquire(policy.limits.concurrent, context, progress)?;
        let root = (self.root)(context)?;
        let session = Process { root: &root, binary: &self.native, policy };
        let process = Process { root: &root, binary: executable(tool, &self.binary, &self.native), policy };
        let mut hint = String::new();
        let client = progress.session.lock().client_name.clone();
        let agent = self.agent(&session, context, &plan, &client).unwrap_or_else(|e| {
            hint = format!("agent session not opened ({e}); the command attaches to its own session");
            Agent { name: "unattached".into(), session: String::new(), lane: String::new(), address: String::new() }
        });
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
        let complete = outcome.stdout.total == outcome.stdout.head.len();
        let mut data = if complete && (ok || !typed_plan) {
            match serde_json::from_slice::<Value>(&outcome.stdout.head) {
                Ok(data @ (Value::Object(_) | Value::Array(_))) => {
                    let encoded = data.to_string();
                    Some((data, encoded))
                }
                _ => None,
            }
        } else { None };
        if ok && typed_plan && complete && data.as_ref().is_none_or(|(_, encoded)| {
            encoded.len() <= policy.limits.data_bytes && !super::build_surface::valid_plan(encoded, context)
        }) {
            ok = false;
            data = None;
            hint.push_str(" The repo executable returned an invalid task plan. / Das repo-Programm gab einen ungültigen Taskplan zurück.");
        }
        if context.is_cancelled() { return Err(HandlerError::tool("request cancelled")); }
        let mut value = json!({
            "version":1,"tool":tool.schema.name,"operation":tool.operation,"ok":ok,"exitCode":outcome.code,
            "cancelled":outcome.cancelled,"durationMs":outcome.elapsed.as_millis() as u64,"command":command,
            "agent":{"id":agent.name,"session":agent.session,"lane":agent.lane},"stdout":outcome.stdout.text(),"stderr":outcome.stderr.text(),
            "truncated":{"stdout":outcome.stdout.truncated(),"stderr":outcome.stderr.truncated()},"progressEvents":outcome.events
        });
        if !tool.subcommand.is_empty() { value["subcommand"] = json!(tool.subcommand); }
        if !plan.build_tool.is_empty() { value["buildTool"] = json!(plan.build_tool); }
        if let Some((data, encoded)) = data {
            if encoded.len() <= policy.limits.data_bytes {
                value["data"] = data;
                value["stdout"] = json!("");
                value["truncated"]["stdout"] = json!(false);
            } else {
                value["dataOmitted"] = json!(encoded.len());
                hint.push_str(" The result is larger than the data limit; pass file to write the report to a file.");
            }
        }
        if !hint.is_empty() { value["hint"] = json!(hint.trim()); }
        let status = if ok { "OK" } else { "FAILED" };
        let mut text = format!("{status} {} (exit {}, {}ms)\nagent: {}", command.join(" "), outcome.code, outcome.elapsed.as_millis(), agent.name);
        if !hint.is_empty() { text.push_str(&format!("\nhint: {}", hint.trim())); }
        let body = value.get("data").map(|data| serde_json::to_string_pretty(data).unwrap_or_default()).unwrap_or_else(|| outcome.stdout.text());
        if !body.is_empty() { text.push_str("\n\n"); text.push_str(bounded(&body, policy.limits.text_bytes * 3 / 4)); }
        let stderr = outcome.stderr.text();
        if !stderr.is_empty() { text.push_str("\n\n--- stderr ---\n"); text.push_str(bounded(&stderr, policy.limits.text_bytes / 4)); }
        Ok(CallToolResult { content: vec![Content::text(bounded(&text, policy.limits.text_bytes))], structured_content: Some(value.to_string()), output_schema_declared: true, is_error: !ok })
    }
}

/// 🚪 Mounts native build tools on a repository server using the caller's resolved scope.
pub fn register_build_tools(server: &mut Server, binary: PathBuf, root: PathBuf) -> Result<(), Error> {
    register_build_tools_root(server, binary, None, move |_| Ok(root.clone()), None)
}

pub(super) fn register_build_tools_root(server: &mut Server, binary: PathBuf, native: Option<PathBuf>, root: impl Fn(&Context) -> Result<PathBuf, HandlerError> + Send + Sync + 'static, observer: Option<BuildObserver>) -> Result<(), Error> {
    let runtime = Runtime { observer, native: native.unwrap_or_else(|| binary.clone()), binary, root: Box::new(root), sessions: Mutex::new(BTreeMap::new()), running: Mutex::new(0), available: Condvar::new() };
    BuildSurface::embedded()?.register(server, move |tool, policy, context, params, progress| runtime.call(tool, policy, context, params, progress))
}
