//! 🚪️ Selects which public invocations the front serves, builds the backend command from the installed generation and runs the health probe.

use crate::scan::{array_len, classify, member, quote, Kind};
use crate::supervisor::{run, Config, Spawner};
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// 🧩️ One served invocation: the cache name, the backend arguments and whether only the health probe was asked for.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub name: String,
    pub server: &'static str,
    pub arguments: Vec<OsString>,
    pub health: bool,
}

/// 🏳️ The option that asks for the health probe instead of a session.
pub const HEALTH_OPTION: &str = "--front-health";

/// 🌍️ The variable the front sets for its backend so the backend never fronts itself.
pub const ACTIVE_ENVIRONMENT: &str = "SEMIO_MCP_FRONT";

/// 🧭️ Whether `arguments` start the repo MCP server (`mcp`) or the OS MCP server (`dev mcp stdio os`); help and dry runs stay with the backend.
pub fn plan(arguments: &[OsString], active: bool, client: Option<&str>) -> Option<Plan> {
    if active { return None; }
    let words: Vec<String> = arguments.iter().map(|word| word.to_string_lossy().into_owned()).collect();
    if words.iter().any(|word| matches!(word.as_str(), "-h" | "--help" | "--dry-run")) { return None; }
    let mut at = 0;
    while at < words.len() && words[at].starts_with('-') {
        at += if matches!(words[at].as_str(), "--repo" | "--language" | "--tool") { 2 } else { 1 };
    }
    let (name, server) = match words.get(at..)? {
        [first, ..] if first == "mcp" => (format!("repo-{}", client.filter(|value| !value.is_empty()).unwrap_or("default")), "repo"),
        [first, second, third, fourth, ..] if first == "dev" && second == "mcp" && third == "stdio" && fourth == "os" => ("os".to_owned(), "semio"),
        _ => return None,
    };
    let health = words.iter().any(|word| word == HEALTH_OPTION);
    let arguments = arguments.iter().filter(|word| word.to_str() != Some(HEALTH_OPTION)).cloned().collect();
    Some(Plan { name, server, arguments, health })
}

struct Lines(mpsc::Receiver<Vec<u8>>, Vec<u8>);

impl Read for Lines {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.1.is_empty() { match self.0.recv() { Ok(bytes) => self.1 = bytes, Err(_) => return Ok(0) } }
        let count = self.1.len().min(buffer.len());
        buffer[..count].copy_from_slice(&self.1[..count]);
        self.1.drain(..count);
        Ok(count)
    }
}

struct Sink(mpsc::Sender<Vec<u8>>);

impl Write for Sink {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        self.0.send(buffer.to_vec()).map_err(|_| std::io::ErrorKind::BrokenPipe)?;
        Ok(buffer.len())
    }

    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

/// 🩺️ The outcome of one probe.
#[derive(Debug)]
pub struct Health {
    pub ready: bool,
    pub elapsed_ms: u64,
    pub tools: Option<usize>,
    pub detail: String,
}

impl Health {
    /// 🧾️ One JSON line.
    pub fn json(&self) -> String {
        let tools = self.tools.map_or("null".to_owned(), |count| count.to_string());
        format!("{{\"ready\":{},\"elapsedMs\":{},\"tools\":{tools},\"detail\":{}}}", self.ready, self.elapsed_ms, quote(&self.detail))
    }

    /// 🗣️ The same outcome in English and German.
    pub fn text(&self) -> String {
        let tools = self.tools.unwrap_or(0);
        if self.ready {
            format!("The backend is ready: {tools} tools in {} ms. / Das Backend ist bereit: {tools} Werkzeuge in {} ms.", self.elapsed_ms, self.elapsed_ms)
        } else {
            format!("The backend is not ready: {0} / Das Backend ist nicht bereit: {0}", self.detail)
        }
    }
}

/// 🩺️ Starts one backend with no cache, completes the handshake, lists the tools and reports whether that finished within `bound`.
pub fn probe(config: &Config, bound: Duration) -> Health {
    let start = Instant::now();
    let mut config = config.clone();
    config.cache = None;
    config.wait = bound;
    let (feed, input) = mpsc::channel::<Vec<u8>>();
    let (sink, output) = mpsc::channel::<Vec<u8>>();
    let handle = std::thread::spawn(move || run(config, Lines(input, Vec::new()), Sink(sink)));
    let script = [
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-06-18\",\"capabilities\":{},\"clientInfo\":{\"name\":\"semio-front-probe\",\"version\":\"1\"}}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}\n",
    ];
    for line in script { let _ = feed.send(line.as_bytes().to_vec()); }
    let mut pending = Vec::new();
    let mut outcome = Health { ready: false, elapsed_ms: 0, tools: None, detail: "no answer within the bound".into() };
    'read: while let Some(left) = bound.checked_sub(start.elapsed()) {
        let Ok(bytes) = output.recv_timeout(left.min(Duration::from_secs(1))) else { continue };
        pending.extend(bytes);
        while let Some(end) = pending.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = pending.drain(..=end).collect();
            let text = String::from_utf8_lossy(&line);
            let message = classify(text.trim_end());
            if message.kind != Kind::Response || message.id != Some("2") { continue; }
            match message.result {
                Some(result) => { outcome.ready = true; outcome.tools = member(result, "tools").and_then(array_len); outcome.detail.clear(); }
                None => outcome.detail = message.error.and_then(|error| member(error, "data")).and_then(|data| member(data, "detail")).and_then(crate::scan::decode_string).unwrap_or_else(|| "the backend answered with an error".into()),
            }
            break 'read;
        }
    }
    drop(feed);
    let _ = handle.join();
    outcome.elapsed_ms = start.elapsed().as_millis() as u64;
    outcome
}

fn seconds(name: &str, default: u64) -> Duration {
    Duration::from_secs(std::env::var(name).ok().and_then(|value| value.parse().ok()).filter(|value| *value > 0).unwrap_or(default))
}

/// 🚀️ Serves the plan over stdio (or prints the probe) with the backend resolved anew for every life; `state` is the installation root whose generation records are watched and whose `front` folder holds the tool snapshots. Returns the exit code.
pub fn serve(plan: Plan, resolve: impl Fn() -> std::io::Result<PathBuf> + Send + Sync + 'static, state: Option<PathBuf>) -> i32 {
    let arguments = plan.arguments.clone();
    let backend: Spawner = Arc::new(move || {
        let mut command = Command::new(resolve()?);
        command.args(&arguments);
        Ok(command)
    });
    let mut config = Config::new(plan.name.clone(), backend);
    config.server = plan.server.to_owned();
    config.wait = seconds("SEMIO_MCP_FRONT_WAIT_SECONDS", 120);
    config.handshake = seconds("SEMIO_MCP_FRONT_HANDSHAKE_SECONDS", 90);
    if let Some(root) = state {
        config.watch = vec![root.join("current.json"), root.join("dispatch-native.json")];
        config.cache = Some(root.join("front").join(format!("{}.json", plan.name)));
    }
    if plan.health {
        let health = probe(&config, config.handshake);
        println!("{}", health.json());
        eprintln!("{}", health.text());
        return if health.ready { 0 } else { 3 };
    }
    run(config, std::io::stdin(), std::io::stdout())
}
