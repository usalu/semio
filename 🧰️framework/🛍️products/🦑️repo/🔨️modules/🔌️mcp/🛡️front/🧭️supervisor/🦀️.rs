//! 🧭️ The supervisor: one client session served across any number of backend lives. It answers the handshake itself, binds the backend lazily, replays the handshake into every new backend, holds requests that arrive while the backend is down (with progress, bounded) and restarts the backend when it dies or when a watched generation record changes.

use crate::scan::{classify, decode_string, member, quote, Kind};
use crate::texts::{fault_response, waiting_message, Fault};
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const INIT_ID: &str = "\"semio-front-init\"";
const TOOLS_ID: &str = "\"semio-front-tools\"";
const TAIL_BYTES: usize = 4096;
const DETAIL_CHARS: usize = 600;
const RETIRE_GRACE: Duration = Duration::from_secs(3);

/// 🏭️ Builds the command of one backend life; asked again for every life so a replaced generation is picked up.
pub type Spawner = Arc<dyn Fn() -> std::io::Result<Command> + Send + Sync>;

/// ⚙️ Everything one front needs; the durations are the bounds the front promises.
#[derive(Clone)]
pub struct Config {
    pub name: String,
    pub server: String,
    pub backend: Spawner,
    pub watch: Vec<PathBuf>,
    pub cache: Option<PathBuf>,
    pub wait: Duration,
    pub handshake: Duration,
    pub progress_every: Duration,
    pub tick: Duration,
    pub backoff_first: Duration,
    pub backoff_max: Duration,
    pub drain: Duration,
}

impl Config {
    /// 🆕️ A configuration with the production bounds: 120 s wait, 90 s handshake, progress every 2 s, backoff 5 s to 60 s.
    pub fn new(name: impl Into<String>, backend: Spawner) -> Self {
        Config {
            server: String::new(), name: name.into(), backend, watch: Vec::new(), cache: None,
            wait: Duration::from_secs(120), handshake: Duration::from_secs(90), progress_every: Duration::from_secs(2),
            tick: Duration::from_millis(100), backoff_first: Duration::from_secs(5), backoff_max: Duration::from_secs(60),
            drain: Duration::from_secs(600),
        }
    }
}

enum Event {
    Client(String),
    ClientClosed,
    Backend(u64, String),
    Exited(u64, String),
}

struct Backend {
    epoch: u64,
    input: Option<Sender<String>>,
    child: Arc<Mutex<Child>>,
    tail: Arc<Mutex<Vec<u8>>>,
    handshake_sent: bool,
    handshake_since: Instant,
    ready: bool,
    ready_since: Option<Instant>,
    initialized_sent: bool,
}

struct Waiting {
    line: String,
    id: String,
    token: Option<String>,
    since: Instant,
    last_progress: Instant,
}

struct Pending {
    line: String,
    replayable: bool,
}

#[derive(Default)]
struct Snapshot {
    initialize: Option<String>,
    tools: Option<String>,
}

fn replayable(method: &str) -> bool {
    method.ends_with("/list") || matches!(method, "resources/read" | "prompts/get" | "ping")
}

fn retry_delay(first: Duration, maximum: Duration, attempts: u32) -> Duration {
    let exponent = attempts.saturating_sub(1).min(16);
    first.saturating_mul(1u32 << exponent).min(maximum)
}

fn stable_ready(now: Instant, since: Option<Instant>, bound: Duration) -> bool {
    since.is_some_and(|at| now.duration_since(at) >= bound)
}

fn trimmed(text: &str) -> String { text.chars().take(DETAIL_CHARS).collect() }

fn retire(backend: &mut Backend) {
    backend.input = None;
    let child = Arc::clone(&backend.child);
    std::thread::spawn(move || {
        let end = Instant::now() + RETIRE_GRACE;
        loop {
            if child.lock().map(|mut guard| guard.try_wait().ok().flatten().is_some()).unwrap_or(true) { return; }
            if Instant::now() >= end { break; }
            std::thread::sleep(Duration::from_millis(20));
        }
        if let Ok(mut guard) = child.lock() { let _ = guard.kill(); let _ = guard.wait(); }
    });
}

fn read_all(paths: &[PathBuf]) -> Vec<Option<Vec<u8>>> { paths.iter().map(|path| std::fs::read(path).ok()).collect() }

struct Front {
    config: Config,
    out: Box<dyn Write + Send>,
    events: Sender<Event>,
    backend: Option<Backend>,
    epoch: u64,
    client_init: Option<String>,
    client_initialized: bool,
    closing: bool,
    gone: bool,
    queue: VecDeque<Waiting>,
    inflight: HashMap<String, Pending>,
    cache: Snapshot,
    served_tools: Option<String>,
    failures: u32,
    unstable_restarts: u32,
    restarts: u64,
    last_error: String,
    retry_at: Instant,
    stale: bool,
    watch_seen: Vec<Option<Vec<u8>>>,
    next_watch: Instant,
    watch_retry_at: Option<Instant>,
    closed_at: Option<Instant>,
}

impl Front {
    fn send(&mut self, line: &str) {
        let result = self.out.write_all(line.as_bytes()).and_then(|()| self.out.write_all(b"\n")).and_then(|()| self.out.flush());
        if result.is_err() { self.gone = true; }
    }

    fn respond(&mut self, id: &str, result: &str) {
        self.send(&format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{result}}}"));
    }

    fn fail(&mut self, id: &str, fault: Fault, detail: &str) {
        let line = fault_response(id, fault, detail);
        self.send(&line);
    }

    fn persist(&self) {
        let Some(path) = &self.config.cache else { return };
        let initialize = self.cache.initialize.as_deref().unwrap_or("null");
        let tools = self.cache.tools.as_deref().unwrap_or("null");
        let text = format!("{{\"initialize\":{initialize},\"tools\":{tools}}}");
        if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
        let staged = path.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&staged, text).and_then(|()| std::fs::rename(&staged, path)).is_err() { let _ = std::fs::remove_file(&staged); }
    }

    fn load(&mut self) {
        let Some(text) = self.config.cache.as_ref().and_then(|path| std::fs::read_to_string(path).ok()) else { return };
        let keep = |raw: &str| (raw != "null" && crate::scan::members(raw).is_some()).then(|| raw.to_owned());
        self.cache = Snapshot {
            initialize: member(&text, "initialize").and_then(keep),
            tools: member(&text, "tools").and_then(keep),
        };
    }

    fn backoff(&self) -> Duration {
        retry_delay(self.config.backoff_first, self.config.backoff_max, self.unstable_restarts)
    }

    fn broken(&mut self, detail: String) {
        self.last_error = trimmed(&detail);
        self.failures = self.failures.saturating_add(1);
        self.unstable_restarts = self.unstable_restarts.saturating_add(1);
        self.retry_at = Instant::now() + self.backoff();
    }

    fn state(&self) -> &'static str {
        match &self.backend {
            Some(backend) if backend.ready => "ready",
            Some(_) => "starting",
            None if Instant::now() < self.retry_at => "backoff",
            None => "down",
        }
    }

    fn health(&self) -> String {
        format!(
            "{{\"name\":{},\"state\":{},\"ready\":{},\"restarts\":{},\"failures\":{},\"queued\":{},\"inflight\":{},\"stale\":{},\"cachedTools\":{},\"lastError\":{}}}",
            quote(&self.config.name), quote(self.state()), self.state() == "ready", self.restarts, self.failures,
            self.queue.len(), self.inflight.len(), self.stale, self.cache.tools.is_some(), quote(&self.last_error),
        )
    }

    fn spawn(&mut self) {
        self.watch_seen = read_all(&self.config.watch);
        self.stale = false;
        self.watch_retry_at = None;
        let mut command = match (self.config.backend)() {
            Ok(command) => command,
            Err(error) => return self.broken(format!("resolve: {error}")),
        };
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).env("SEMIO_MCP_FRONT", "1");
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => return self.broken(format!("spawn: {error}")),
        };
        let (Some(stdin), Some(stdout), Some(stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take()) else {
            let _ = child.kill();
            return self.broken("spawn: no pipes".into());
        };
        self.epoch += 1;
        let epoch = self.epoch;
        let child = Arc::new(Mutex::new(child));
        let tail = Arc::new(Mutex::new(Vec::new()));
        let (input, lines) = mpsc::channel::<String>();
        std::thread::spawn(move || {
            let mut stdin = stdin;
            for line in lines {
                if stdin.write_all(line.as_bytes()).and_then(|()| stdin.write_all(b"\n")).and_then(|()| stdin.flush()).is_err() { break; }
            }
        });
        let events = self.events.clone();
        let waiter = Arc::clone(&child);
        let (drained, drained_signal) = mpsc::channel::<()>();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut buffer = Vec::new();
            loop {
                buffer.clear();
                match reader.read_until(b'\n', &mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let text = String::from_utf8_lossy(&buffer);
                        let line = text.trim_end_matches(['\n', '\r']);
                        if !line.is_empty() && events.send(Event::Backend(epoch, line.to_owned())).is_err() { return; }
                    }
                }
            }
            let end = Instant::now() + RETIRE_GRACE;
            let detail = loop {
                match waiter.lock().map(|mut guard| guard.try_wait()) {
                    Ok(Ok(Some(status))) => break format!("exited with {status}"),
                    Ok(Err(error)) => break format!("wait failed: {error}"),
                    Err(_) => break "wait failed".into(),
                    Ok(Ok(None)) if Instant::now() >= end => {
                        if let Ok(mut guard) = waiter.lock() { let _ = guard.kill(); let _ = guard.wait(); }
                        break "closed its output and was stopped".into();
                    }
                    Ok(Ok(None)) => std::thread::sleep(Duration::from_millis(10)),
                }
            };
            let _ = drained_signal.recv_timeout(Duration::from_millis(500));
            let _ = events.send(Event::Exited(epoch, detail));
        });
        let captured = Arc::clone(&tail);
        std::thread::spawn(move || {
            let mut stderr = stderr;
            let mut chunk = [0u8; 4096];
            while let Ok(count) = stderr.read(&mut chunk) {
                if count == 0 { break; }
                let _ = std::io::stderr().write_all(&chunk[..count]);
                if let Ok(mut guard) = captured.lock() {
                    guard.extend_from_slice(&chunk[..count]);
                    let excess = guard.len().saturating_sub(TAIL_BYTES);
                    guard.drain(..excess);
                }
            }
            let _ = drained.send(());
        });
        self.backend = Some(Backend { epoch, input: Some(input), child, tail, handshake_sent: false, handshake_since: Instant::now(), ready: false, ready_since: None, initialized_sent: false });
        self.try_handshake();
    }

    fn write(&mut self, line: String) {
        if let Some(input) = self.backend.as_ref().and_then(|backend| backend.input.as_ref()) { let _ = input.send(line); }
    }

    fn try_handshake(&mut self) {
        let Some(params) = self.client_init.clone() else { return };
        let Some(backend) = self.backend.as_mut().filter(|backend| !backend.handshake_sent) else { return };
        backend.handshake_sent = true;
        backend.handshake_since = Instant::now();
        self.write(format!("{{\"jsonrpc\":\"2.0\",\"id\":{INIT_ID},\"method\":\"initialize\",\"params\":{params}}}"));
    }

    fn ready(&self) -> bool { self.backend.as_ref().is_some_and(|backend| backend.ready) }

    fn kill(&mut self, detail: &str) {
        if let Some(backend) = self.backend.as_mut() {
            backend.input = None;
            if let Ok(mut guard) = backend.child.lock() { let _ = guard.kill(); }
        }
        self.last_error = trimmed(detail);
    }

    fn initialize(&mut self, id: &str, params: Option<&str>) {
        let params = params.unwrap_or("{}");
        let requested = member(params, "protocolVersion").and_then(decode_string).unwrap_or_else(|| "2025-06-18".into());
        let result = self.cache.initialize.clone().unwrap_or_else(|| format!(
            "{{\"protocolVersion\":{},\"capabilities\":{{\"tools\":{{\"listChanged\":true}}}},\"serverInfo\":{{\"name\":{},\"version\":\"front\"}}}}",
            quote(&requested), quote(if self.config.server.is_empty() { &self.config.name } else { &self.config.server }),
        ));
        self.respond(id, &result);
        self.client_init = Some(params.to_owned());
        self.try_handshake();
    }

    fn request(&mut self, line: &str, id: &str, method: &str, params: Option<&str>) {
        match method {
            "initialize" => self.initialize(id, params),
            "ping" => self.respond(id, "{}"),
            "semio/front/health" => { let health = self.health(); self.respond(id, &health); }
            "tools/list" if !self.ready() && self.cache.tools.is_some() && params.and_then(|raw| member(raw, "cursor")).is_none() => {
                let tools = self.cache.tools.clone().unwrap_or_default();
                self.served_tools = Some(tools.clone());
                self.respond(id, &tools);
            }
            _ => {
                let token = params.and_then(|raw| member(raw, "_meta")).and_then(|meta| member(meta, "progressToken")).map(str::to_owned);
                if self.ready() {
                    self.inflight.insert(id.to_owned(), Pending { line: line.to_owned(), replayable: replayable(method) });
                    self.write(line.to_owned());
                } else {
                    let now = Instant::now();
                    self.queue.push_back(Waiting { line: line.to_owned(), id: id.to_owned(), token, since: now, last_progress: now });
                }
            }
        }
    }

    fn notification(&mut self, line: &str, method: &str, params: Option<&str>) {
        match method {
            "notifications/initialized" => {
                self.client_initialized = true;
                self.announce_initialized();
            }
            "notifications/cancelled" => {
                let target = params.and_then(|raw| member(raw, "requestId"));
                if let Some(position) = target.and_then(|id| self.queue.iter().position(|waiting| waiting.id == id)) {
                    self.queue.remove(position);
                } else if self.ready() { self.write(line.to_owned()); }
            }
            _ => if self.ready() { self.write(line.to_owned()); },
        }
    }

    fn announce_initialized(&mut self) {
        if !self.client_initialized { return; }
        if let Some(backend) = self.backend.as_mut().filter(|backend| backend.ready && !backend.initialized_sent) {
            backend.initialized_sent = true;
            self.write("{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}".into());
        }
    }

    fn client(&mut self, line: String) {
        let message = classify(&line);
        match message.kind {
            Kind::Invalid => self.fail("null", Fault::Malformed, ""),
            Kind::Request => {
                let (id, method) = (message.id.unwrap_or("null"), message.method.clone().unwrap_or_default());
                self.request(&line, id, &method, message.params);
            }
            Kind::Notification => { let method = message.method.clone().unwrap_or_default(); self.notification(&line, &method, message.params); }
            Kind::Response => if self.ready() { self.write(line.clone()); },
        }
    }

    fn handshake_done(&mut self, result: Option<&str>, refused: Option<&str>) {
        let Some(result) = result.filter(|_| refused.is_none()) else {
            let detail = format!("backend refused initialize: {}", refused.unwrap_or("no result"));
            self.kill(&detail);
            return;
        };
        self.cache.initialize = Some(result.to_owned());
        self.persist();
        if let Some(backend) = self.backend.as_mut() { backend.ready = true; backend.ready_since = Some(Instant::now()); }
        self.restarts += 1;
        self.last_error.clear();
        self.announce_initialized();
        self.write(format!("{{\"jsonrpc\":\"2.0\",\"id\":{TOOLS_ID},\"method\":\"tools/list\",\"params\":{{}}}}"));
        while let Some(waiting) = self.queue.pop_front() {
            let method = classify(&waiting.line).method.unwrap_or_default();
            self.inflight.insert(waiting.id, Pending { replayable: replayable(&method), line: waiting.line.clone() });
            self.write(waiting.line);
        }
    }

    fn tools_refreshed(&mut self, result: Option<&str>) {
        let Some(tools) = result else { return };
        if self.cache.tools.as_deref() != Some(tools) { self.cache.tools = Some(tools.to_owned()); self.persist(); }
        if self.served_tools.take().is_some_and(|served| served != tools) {
            self.send("{\"jsonrpc\":\"2.0\",\"method\":\"notifications/tools/list_changed\"}");
        }
    }

    fn from_backend(&mut self, epoch: u64, line: String) {
        if self.backend.as_ref().map(|backend| backend.epoch) != Some(epoch) { return; }
        let message = classify(&line);
        if message.kind == Kind::Response {
            match message.id {
                Some(INIT_ID) => return self.handshake_done(message.result, message.error),
                Some(TOOLS_ID) => return self.tools_refreshed(message.result),
                Some(id) => { self.inflight.remove(id); }
                None => {}
            }
        }
        self.send(&line);
    }

    fn exited(&mut self, epoch: u64, detail: String) {
        let Some(backend) = self.backend.take_if(|backend| backend.epoch == epoch) else { return };
        let stderr = backend.tail.lock().map(|tail| String::from_utf8_lossy(&tail).trim().to_owned()).unwrap_or_default();
        let ready = backend.ready;
        let reason = if stderr.is_empty() { detail } else { format!("{detail}; {}", stderr.lines().last().unwrap_or_default()) };
        let now = Instant::now();
        let mut lost: Vec<(String, Pending)> = self.inflight.drain().collect();
        lost.sort_by(|left, right| left.0.cmp(&right.0));
        for (id, pending) in lost {
            if pending.replayable {
                self.queue.push_front(Waiting { line: pending.line, id, token: None, since: now, last_progress: now });
            } else {
                self.fail(&id, Fault::BackendLost, &trimmed(&reason));
            }
        }
        self.last_error = trimmed(&reason);
        if !ready { self.failures = self.failures.saturating_add(1); }
        self.unstable_restarts = self.unstable_restarts.saturating_add(1);
        self.retry_at = now + self.backoff();
    }

    fn check_watch(&mut self) {
        if !self.config.watch.is_empty() && read_all(&self.config.watch) != self.watch_seen { self.stale = true; }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        if self.backend.is_none() && now >= self.retry_at && (!self.closing || !self.queue.is_empty()) { self.spawn(); }
        if stable_ready(now, self.backend.as_ref().and_then(|backend| backend.ready_since), self.config.handshake) { self.failures = 0; self.unstable_restarts = 0; }
        let handshake = self.config.handshake;
        let stuck = self.backend.as_ref().is_some_and(|backend| !backend.ready && backend.handshake_sent && now.duration_since(backend.handshake_since) >= handshake);
        if stuck { self.kill("backend did not answer initialize within the handshake bound"); }
        let (wait, every) = (self.config.wait, self.config.progress_every);
        let unavailable = self.failures > 0;
        let mut expired = Vec::new();
        let mut progress = Vec::new();
        for (index, waiting) in self.queue.iter_mut().enumerate() {
            if now.duration_since(waiting.since) >= wait { expired.push(index); }
            else if waiting.token.is_some() && now.duration_since(waiting.last_progress) >= every {
                waiting.last_progress = now;
                progress.push((waiting.token.clone().unwrap_or_default(), now.duration_since(waiting.since)));
            }
        }
        let detail = self.last_error.clone();
        for (token, elapsed) in progress {
            let message = waiting_message(elapsed.as_millis() as u64, wait.as_millis() as u64, &detail);
            self.send(&format!(
                "{{\"jsonrpc\":\"2.0\",\"method\":\"notifications/progress\",\"params\":{{\"progressToken\":{token},\"progress\":{},\"total\":{},\"message\":{}}}}}",
                elapsed.as_millis(), wait.as_millis(), quote(&message),
            ));
        }
        for index in expired.into_iter().rev() {
            if let Some(waiting) = self.queue.remove(index) {
                let fault = if unavailable && !detail.is_empty() { Fault::BackendUnavailable } else { Fault::WaitExpired };
                self.fail(&waiting.id, fault, &detail);
            }
        }
        if now >= self.next_watch {
            self.next_watch = now + Duration::from_millis(500);
            self.check_watch();
        }
        if self.stale && self.ready() {
            if self.watch_retry_at.is_none() {
                self.unstable_restarts = self.unstable_restarts.saturating_add(1);
                self.watch_retry_at = Some(now + self.backoff());
            }
            if self.inflight.is_empty() && self.watch_retry_at.is_some_and(|at| now >= at) {
                if let Some(mut old) = self.backend.take() { retire(&mut old); }
                self.spawn();
            }
        }
    }

    fn finished(&self) -> bool {
        self.gone || (self.closing && self.queue.is_empty() && self.inflight.is_empty())
            || self.closed_at.is_some_and(|at| at.elapsed() >= self.config.drain)
    }

    fn shutdown(&mut self) {
        if let Some(mut backend) = self.backend.take() {
            backend.input = None;
            let end = Instant::now() + RETIRE_GRACE;
            while Instant::now() < end && backend.child.lock().map(|mut guard| guard.try_wait().ok().flatten().is_none()).unwrap_or(false) {
                std::thread::sleep(Duration::from_millis(20));
            }
            if let Ok(mut guard) = backend.child.lock() { let _ = guard.kill(); let _ = guard.wait(); }
        }
    }
}

/// ▶️ Serves one client over line-delimited JSON-RPC until the client closes its input and every delivered request is answered; always returns 0.
pub fn run(config: Config, input: impl Read + Send + 'static, output: impl Write + Send + 'static) -> i32 {
    let (events, receiver) = mpsc::channel();
    let reader = events.clone();
    std::thread::spawn(move || {
        let mut input = BufReader::new(input);
        let mut buffer = Vec::new();
        loop {
            buffer.clear();
            match input.read_until(b'\n', &mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let text = String::from_utf8_lossy(&buffer);
                    let line = text.trim_end_matches(['\n', '\r']);
                    if !line.is_empty() && reader.send(Event::Client(line.to_owned())).is_err() { return; }
                }
            }
        }
        let _ = reader.send(Event::ClientClosed);
    });
    let now = Instant::now();
    let tick = config.tick;
    let mut front = Front {
        config, out: Box::new(output), events, backend: None, epoch: 0, client_init: None, client_initialized: false, closing: false, gone: false,
        queue: VecDeque::new(), inflight: HashMap::new(), cache: Snapshot::default(), served_tools: None, failures: 0, unstable_restarts: 0, restarts: 0,
        last_error: String::new(), retry_at: now, stale: false, watch_seen: Vec::new(), next_watch: now, watch_retry_at: None, closed_at: None,
    };
    front.load();
    front.watch_seen = read_all(&front.config.watch);
    front.spawn();
    loop {
        match receiver.recv_timeout(tick) {
            Ok(Event::Client(line)) => front.client(line),
            Ok(Event::ClientClosed) => { front.closing = true; front.closed_at = Some(Instant::now()); }
            Ok(Event::Backend(epoch, line)) => front.from_backend(epoch, line),
            Ok(Event::Exited(epoch, detail)) => front.exited(epoch, detail),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        front.tick();
        if front.finished() { break; }
    }
    front.shutdown();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_history_resets_only_after_the_ready_bound() {
        let now = Instant::now();
        let bound = Duration::from_secs(90);
        assert!(!stable_ready(now, None, bound));
        assert!(!stable_ready(now, Some(now - Duration::from_secs(89)), bound));
        assert!(stable_ready(now, Some(now - bound), bound));
    }

    #[test]
    fn retry_delays_follow_neutral_vectors() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("backoff-vectors.json")).unwrap();
        for row in rows {
            let number = |name: &str| row[name].as_u64().unwrap();
            let delay = retry_delay(Duration::from_millis(number("first")), Duration::from_millis(number("maximum")), number("attempts") as u32);
            assert_eq!(delay, Duration::from_millis(number("delay")));
        }
    }
}
