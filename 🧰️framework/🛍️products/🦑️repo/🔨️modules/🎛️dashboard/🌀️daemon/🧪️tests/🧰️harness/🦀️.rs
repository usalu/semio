//! 🧰️ The hermetic daemon harness of the dashboard daemon cases: a daemon served on a thread of the host process over a socket below the
//! work directory, the views and raw connections that talk to it, and the Node child programs it supervises. The cases of the control
//! plane, the supervisor, the control surface and the protocol share it, so every live scenario drives the same real crates.
//!
//! @see https://nodejs.org/api/child_process.html
//! @see ../../../🧪️tests/🧫️fixtures/🌀️control-plane/child.mjs

use semio_framework_repo_dashboard_daemon::lifecycle;
use semio_framework_repo_dashboard_wire::client::{Connection, Message};
use semio_framework_repo_dashboard_wire::ipc::{self, ClientMsg, ServerMsg, SessionCommand, SessionInfo};
use semio_framework_repo_dashboard_wire::transport;
use semio_repo_test_host::{Context, Json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const CHILD: &str = "shared://🌀️control-plane/child.mjs";

/// 🔣️ A projection object from named members.
pub fn object(entries: Vec<(&str, Json)>) -> Json { Json::Object(entries.into_iter().map(|(name, value)| (name.to_string(), value)).collect()) }

pub fn text(value: &str) -> Json { Json::String(value.to_string()) }

pub fn flag(value: bool) -> Json { Json::Bool(value) }

pub fn count(value: usize) -> Json { Json::Number(value as f64) }

pub fn number(value: i64) -> Json { Json::Number(value as f64) }

pub fn list(values: Vec<Json>) -> Json { Json::Array(values) }

/// 🌱️ The variables a view hands the daemon: the few a program needs to run, and what a scenario adds.
pub fn environment(extra: &[(&str, &str)]) -> Vec<(String, String)> {
    const KEPT: [&str; 12] = ["PATH", "Path", "SystemRoot", "SYSTEMROOT", "windir", "TEMP", "TMP", "HOME", "USERPROFILE", "LANG", "ComSpec", "PATHEXT"];
    let mut env: Vec<(String, String)> = std::env::vars().filter(|(key, _)| KEPT.contains(&key.as_str())).collect();
    env.extend(extra.iter().map(|(key, value)| (key.to_string(), value.to_string())));
    env
}

/// 🗂️ A fresh canonical workspace root below the work directory.
pub fn control_root(ctx: &Context<'_>, name: &str) -> PathBuf {
    let root = ctx.work_dir.join(name);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("a workspace root below the work directory");
    ipc::canonical_path(&root)
}

pub fn remove_root(root: &Path) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while std::fs::remove_dir_all(root).is_err() && root.exists() && Instant::now() < deadline { std::thread::sleep(Duration::from_millis(20)); }
}

pub fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").expect("a free port").local_addr().expect("its address").port()
}

/// 🟢️ One Node child program of the shared fixture, started in `root`.
pub fn child_command(ctx: &Context<'_>, mode: &str, args: &[&str], root: &Path) -> SessionCommand {
    let program = ctx.input(CHILD).expect("the child program fixture");
    let mut words = vec![program.display().to_string(), mode.to_string()];
    words.extend(args.iter().map(|argument| argument.to_string()));
    SessionCommand { cmd: "node".into(), args: words, cwd: root.display().to_string(), cols: 100, rows: 30, ..Default::default() }
}

pub struct Daemon {
    pub root: PathBuf,
    running: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<std::io::Result<()>>>,
}

impl Daemon {
    pub fn start(ctx: &Context<'_>, name: &str) -> Self { Self::serve_in(control_root(ctx, name), false) }

    fn serve_in(root: PathBuf, predecessor: bool) -> Self {
        let running = Arc::new(AtomicBool::new(true));
        loop {
            let (served, flag) = (root.clone(), running.clone());
            let mut thread = Some(std::thread::spawn(move || lifecycle::serve(&served, &flag)));
            let ended = loop {
                if Connection::connect(&root).is_ok() { break None; }
                if thread.as_ref().is_some_and(std::thread::JoinHandle::is_finished) { break thread.take().map(|ended| ended.join()); }
                std::thread::sleep(Duration::from_millis(20));
            };
            match ended {
                None => return Self { root, running, thread },
                Some(Ok(Err(error))) if predecessor && error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Some(ended) => panic!("the daemon ended before it served: {ended:?}"),
            }
        }
    }

    pub fn view(&self) -> View { self.view_with(&[]) }

    pub fn view_with(&self, extra: &[(&str, &str)]) -> View { View::new(Connection::connect_with(&self.root, "test", environment(extra)).expect("a view connects")) }

    pub fn stop(&mut self) {
        if let Ok(mut connection) = Connection::connect(&self.root) { let _ = connection.send(&ClientMsg::Shutdown {}); let _ = connection.receive(Duration::from_secs(8)); }
        self.running.store(false, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() { let _ = thread.join(); }
    }

    pub fn restart(mut self) -> Self {
        self.stop();
        let root = self.root.clone();
        std::mem::forget(self);
        Self::serve_in(root, true)
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        self.stop();
        remove_root(&self.root);
    }
}

pub struct View {
    pub connection: Connection,
    pub sessions: BTreeMap<String, SessionInfo>,
    pub output: BTreeMap<String, Vec<u8>>,
    pub control: Vec<ServerMsg>,
}

impl View {
    pub fn new(connection: Connection) -> Self { Self { connection, sessions: BTreeMap::new(), output: BTreeMap::new(), control: Vec::new() } }

    pub fn send(&mut self, message: &ClientMsg) { self.connection.send(message).expect("a message is sent"); }

    pub fn attach(&mut self, id: &str) { self.send(&ClientMsg::Attach { client_id: id.into(), resume: None }); }

    pub fn spawn(&mut self, session_id: &str, command: SessionCommand) { self.send(&ClientMsg::Spawn { session_id: session_id.into(), command: Box::new(command) }); }

    pub fn pump(&mut self, wait: Duration) {
        for message in self.connection.receive(wait).unwrap_or_default() {
            match message {
                Message::Control(ServerMsg::SessionChanged { session }) => { self.sessions.insert(session.session_id.clone(), (*session).clone()); self.control.push(ServerMsg::SessionChanged { session }); }
                Message::Control(ServerMsg::Sessions { sessions, more }) => { for session in &sessions { self.sessions.insert(session.session_id.clone(), session.clone()); } self.control.push(ServerMsg::Sessions { sessions, more }); }
                Message::Control(ServerMsg::SessionRemoved { session_id }) => { self.sessions.remove(&session_id); }
                Message::Control(ServerMsg::ReplayStart { session_id, truncated }) => { self.output.insert(session_id.clone(), Vec::new()); self.control.push(ServerMsg::ReplayStart { session_id, truncated }); }
                Message::Control(other) => self.control.push(other),
                Message::Output { session_id, data } => self.output.entry(session_id).or_default().extend(data),
                Message::Disconnected(_) => {}
            }
        }
    }

    pub fn until(&mut self, timeout: Duration, ready: impl Fn(&View) -> bool) -> bool {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if ready(self) { return true; }
            self.pump(Duration::from_millis(20));
        }
        ready(self)
    }

    pub fn text(&self, session_id: &str) -> String { String::from_utf8_lossy(self.output.get(session_id).map_or(&[][..], Vec::as_slice)).into_owned() }

    pub fn session(&self, session_id: &str) -> Result<SessionInfo, String> { self.sessions.get(session_id).cloned().ok_or_else(|| format!("no session {session_id}: {:?}", self.sessions.keys().collect::<Vec<_>>())) }

    pub fn has_ended(&self, session_id: &str) -> bool { self.sessions.get(session_id).is_some_and(|session| !session.status.live()) }

    pub fn errors(&self) -> Vec<String> { self.control.iter().filter_map(|message| match message { ServerMsg::Error { code, .. } => Some(code.map_or("", ipc::ErrorCode::as_str).to_string()), _ => None }).collect() }

    pub fn failed(&self, code: &str) -> bool { self.errors().iter().any(|found| found == code) }

    pub fn waited(&mut self, seconds: u64, what: &str, ready: impl Fn(&View) -> bool) -> Result<(), String> {
        if self.until(Duration::from_secs(seconds), ready) { Ok(()) } else { Err(format!("timed out waiting for {what}: {:?} {:?}", self.sessions.values().map(|session| (&session.session_id, session.status, session.code)).collect::<Vec<_>>(), self.errors())) }
    }

    pub fn replayed(&self) -> bool { self.control.iter().any(|message| matches!(message, ServerMsg::ReplayComplete { session_id: None })) }
}

pub struct Raw {
    stream: transport::Stream,
    buffer: ipc::FrameBuffer,
    pub ended: bool,
}

impl Raw {
    pub fn connect(root: &Path) -> Self { Self { stream: transport::Stream::connect(root).expect("a raw connection"), buffer: ipc::FrameBuffer::default(), ended: false } }

    pub fn write(&mut self, frame: &[u8]) {
        let mut sent = 0;
        let deadline = Instant::now() + Duration::from_secs(5);
        while sent < frame.len() && Instant::now() < deadline {
            let count = self.stream.try_write(&frame[sent..]).expect("a frame is written");
            sent += count;
            if count == 0 { std::thread::sleep(Duration::from_millis(2)); }
        }
    }

    pub fn send(&mut self, message: &ClientMsg) { self.write(&ipc::control_frame(message).expect("a control frame")); }

    pub fn read(&mut self, within: Duration) -> Vec<(u8, Vec<u8>)> {
        let deadline = Instant::now() + within * 6;
        let mut frames = Vec::new();
        let mut page = [0u8; 64 * 1024];
        let mut last = Instant::now();
        loop {
            match self.stream.try_read(&mut page).unwrap_or(Some(0)) {
                Some(0) => { self.ended = true; break; }
                Some(count) => { self.buffer.extend(&page[..count]); last = Instant::now(); }
                None if !frames.is_empty() && last.elapsed() > Duration::from_millis(150) => break,
                None => if Instant::now() >= deadline { break } else { std::thread::sleep(Duration::from_millis(2)) },
            }
            while let Ok(Some((kind, payload))) = self.buffer.next_frame() { frames.push((kind, payload.to_vec())); }
        }
        frames
    }

    pub fn controls(&mut self, within: Duration) -> Vec<ServerMsg> {
        self.read(within).into_iter().filter(|(kind, _)| *kind == ipc::KIND_CONTROL).filter_map(|(_, payload)| ipc::decode_control(&payload).ok()).collect()
    }
}

/// 🔡️ Lowercase hexadecimal digits of bytes.
pub fn hex(bytes: &[u8]) -> String { bytes.iter().map(|byte| format!("{byte:02x}")).collect() }

/// 🔢️ Bytes of hexadecimal digits.
pub fn unhex(digits: &str) -> Vec<u8> { (0..digits.len() / 2).map(|at| u8::from_str_radix(&digits[at * 2..at * 2 + 2], 16).expect("hexadecimal digits")).collect() }

/// 🧮️ The JSON text with the members of every object in key order, so two texts compare by meaning.
pub fn canonical(value: &Json) -> String {
    match value {
        Json::Object(entries) => {
            let mut sorted: Vec<&(String, Json)> = entries.iter().collect();
            sorted.sort_by(|left, right| left.0.cmp(&right.0));
            format!("{{{}}}", sorted.iter().map(|(name, member)| format!("{}:{}", Json::String(name.clone()).to_string(), canonical(member))).collect::<Vec<_>>().join(","))
        }
        Json::Array(items) => format!("[{}]", items.iter().map(canonical).collect::<Vec<_>>().join(",")),
        other => other.to_string(),
    }
}

/// 🔁️ What the native codec makes of one message text: read as a client or a daemon message, validated and written again; `None` when it is refused.
pub fn reencode(text: &str) -> Option<String> {
    let written = |frame: std::io::Result<Vec<u8>>| frame.ok().map(|bytes| String::from_utf8_lossy(&bytes[5..]).into_owned());
    if let Ok(message) = ipc::decode_control::<ClientMsg>(text.as_bytes()) {
        return message.validate().ok().and_then(|()| written(ipc::control_frame(&message)));
    }
    let message = ipc::decode_control::<ServerMsg>(text.as_bytes()).ok()?;
    message.validate().ok()?;
    written(ipc::control_frame(&message))
}

/// 🧭️ The member of nested objects below `value` along `path`.
pub fn at<'a>(value: &'a Json, path: &[&str]) -> Option<&'a Json> { path.iter().try_fold(value, |found, name| found.get(name)) }

/// 🍕️ The members of an array value, or none.
pub fn items(value: Option<&Json>) -> Vec<Json> { match value { Some(Json::Array(items)) => items.clone(), _ => Vec::new() } }
