//! 🔨 Executes planned MCP build operations through the repository's public executable.

use super::{process::Process, BuildInvocation, BuildPolicy, BuildSurface, BuildTool, CallToolParams, CallToolResult, Content, Context, Error, HandlerError, Progress, Server};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

#[derive(Clone)]
struct Agent {
    name: String,
    session: String,
    lane: String,
    address: String,
}

struct Runtime {
    binary: PathBuf,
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
        let process = Process { root: &root, binary: &self.binary, policy };
        let mut hint = String::new();
        let client = progress.session.lock().client_name.clone();
        let agent = self.agent(&process, context, &plan, &client).unwrap_or_else(|e| {
            hint = format!("agent session not opened ({e}); the command attaches to its own session");
            Agent { name: "unattached".into(), session: String::new(), lane: String::new(), address: String::new() }
        });
        if !agent.address.is_empty() { plan.environment.insert(policy.identity.environment.session.clone(), agent.address); }
        let mut command = vec!["repo".to_owned()];
        command.extend_from_slice(&plan.argv);
        let mut events = 0;
        let mut report = |message: &str| { events += 1; let _ = progress.report(context, events as f64, None, message); };
        report(&format!("started: {}", command.join(" ")));
        let result = process.run(&plan.argv, &plan.environment, context, None, &mut report);
        if context.is_cancelled() { return Err(HandlerError::tool("request cancelled")); }
        let outcome = result.unwrap_or_else(|e| {
            hint = format!("The repo executable could not be run: {e}");
            super::process::Outcome { code: -1, ..Default::default() }
        });
        report(&format!("finished: exit {}", outcome.code));
        let ok = outcome.code == 0 && !outcome.cancelled;
        let mut value = json!({
            "version":1,"tool":tool.schema.name,"operation":tool.operation,"ok":ok,"exitCode":outcome.code,
            "cancelled":outcome.cancelled,"durationMs":outcome.elapsed.as_millis() as u64,"command":command,
            "agent":{"id":agent.name,"session":agent.session,"lane":agent.lane},"stdout":outcome.stdout.text(),"stderr":outcome.stderr.text(),
            "truncated":{"stdout":outcome.stdout.truncated(),"stderr":outcome.stderr.truncated()},"progressEvents":outcome.events
        });
        if !tool.subcommand.is_empty() { value["subcommand"] = json!(tool.subcommand); }
        if !plan.build_tool.is_empty() { value["buildTool"] = json!(plan.build_tool); }
        if outcome.stdout.total == outcome.stdout.head.len() {
            if let Ok(data @ (Value::Object(_) | Value::Array(_))) = serde_json::from_slice::<Value>(&outcome.stdout.head) {
                let size = data.to_string().len();
                if size <= policy.limits.data_bytes {
                    value["data"] = data;
                    value["stdout"] = json!("");
                    value["truncated"]["stdout"] = json!(false);
                } else {
                    value["dataOmitted"] = json!(size);
                    hint.push_str(" The result is larger than the data limit; pass file to write the report to a file.");
                }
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
    register_build_tools_root(server, binary, move |_| Ok(root.clone()))
}

pub(super) fn register_build_tools_root(server: &mut Server, binary: PathBuf, root: impl Fn(&Context) -> Result<PathBuf, HandlerError> + Send + Sync + 'static) -> Result<(), Error> {
    let runtime = Runtime { binary, root: Box::new(root), sessions: Mutex::new(BTreeMap::new()), running: Mutex::new(0), available: Condvar::new() };
    BuildSurface::embedded()?.register(server, move |tool, policy, context, params, progress| runtime.call(tool, policy, context, params, progress))
}
