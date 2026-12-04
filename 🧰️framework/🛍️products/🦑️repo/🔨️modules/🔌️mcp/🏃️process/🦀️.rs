//! 🏃 Runs a public repo command with bounded stream capture and request cancellation.

use super::{BuildPolicy, Context};
use std::collections::{BTreeMap, VecDeque};
use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Capture {
    pub head: Vec<u8>,
    tail: VecDeque<u8>,
    pub total: usize,
}

impl Capture {
    fn append(&mut self, data: &[u8], head_limit: usize, tail_limit: usize) {
        self.total = self.total.saturating_add(data.len());
        let head_count = head_limit.saturating_sub(self.head.len()).min(data.len());
        self.head.extend_from_slice(&data[..head_count]);
        let keep = data.len().min(tail_limit);
        let discard = self.tail.len().saturating_sub(tail_limit - keep);
        self.tail.drain(..discard);
        self.tail.extend(&data[data.len()-keep..]);
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.tail.iter().copied().collect::<Vec<_>>()).replace('\0', "")
    }

    pub fn truncated(&self) -> bool { self.total > self.tail.len() }
}

#[derive(Default)]
pub(super) struct Outcome {
    pub code: i32,
    pub stdout: Capture,
    pub stderr: Capture,
    pub elapsed: Duration,
    pub events: usize,
    pub cancelled: bool,
}

enum Stream {
    Data(bool, Vec<u8>),
    Failed(io::Error),
}

fn drain(mut pipe: impl Read + Send + 'static, stderr: bool, output: SyncSender<Stream>) {
    std::thread::spawn(move || {
        let mut buffer = [0; 8192];
        loop {
            match pipe.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => if output.send(Stream::Data(stderr, buffer[..n].to_vec())).is_err() { break; },
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => { let _ = output.send(Stream::Failed(e)); break; }
            }
        }
    });
}

#[cfg(windows)]
#[path = "../../../../../🔨️modules/⚙️runtime/🚀️process/🪟️windows-child/🦀️.rs"]
mod windows_child;

struct ProcessTree {
    child: Child,
    #[cfg(windows)]
    job: windows_child::ChildJob,
}

impl ProcessTree {
    fn spawn(command: &mut Command) -> io::Result<Self> {
        #[cfg(unix)] {
            use std::os::unix::process::CommandExt;
            Ok(Self { child: command.process_group(0).spawn()? })
        }
        #[cfg(windows)] {
            let (child, job) = windows_child::ChildJob::spawn(command, false)?;
            Ok(Self { child, job })
        }
    }

    fn signal(&self, force: bool) {
        #[cfg(unix)] {
            unsafe extern "C" { fn kill(pid: i32, signal: i32) -> i32; }
            if let Ok(pid) = i32::try_from(self.child.id()) {
                unsafe { kill(-pid, if force { 9 } else { 2 }); }
            }
        }
        #[cfg(windows)] {
            let _ = force;
            let _ = self.job.terminate(1);
        }
    }
}

pub(super) struct Process<'a> {
    pub binary: &'a Path,
    pub root: &'a Path,
    pub policy: &'a BuildPolicy,
}

impl Process<'_> {
    pub fn run(&self, args: &[String], environment: &BTreeMap<String, String>, context: &Context, timeout: Option<Duration>, mut progress: impl FnMut(Option<&str>)) -> io::Result<Outcome> {
        if context.is_cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
        let mut command = Command::new(self.binary);
        command.args(args).current_dir(self.root).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        for key in &self.policy.strip { command.env_remove(key); }
        command.envs(&self.policy.set).envs(environment).env("SEMIO_WORKSPACE_ROOT", self.root).env("REPO_ROOT", self.root);
        let mut tree = ProcessTree::spawn(&mut command)?;
        progress(None);
        let (send, receive) = mpsc::sync_channel(8);
        drain(tree.child.stdout.take().unwrap(), false, send.clone());
        drain(tree.child.stderr.take().unwrap(), true, send);
        let result = self.collect(&mut tree, receive, context, timeout, &mut |line| progress(Some(line)));
        if result.is_err() { tree.signal(true); let _ = tree.child.wait(); }
        result
    }

    fn collect(&self, tree: &mut ProcessTree, receive: Receiver<Stream>, context: &Context, timeout: Option<Duration>, progress: &mut impl FnMut(&str)) -> io::Result<Outcome> {
        let start = Instant::now();
        let limits = &self.policy.limits;
        let grace = Duration::from_millis(limits.cancel_grace_ms);
        let heartbeat = Duration::from_millis(limits.heartbeat_ms);
        let interval = Duration::from_millis(limits.progress_interval_ms);
        let mut outcome = Outcome::default();
        let mut stopping = None;
        let mut exited = None;
        let mut closed = false;
        let mut line = Vec::new();
        let mut message = String::new();
        let mut last = start;
        loop {
            let now = Instant::now();
            let elapsed = now.duration_since(start);
            if stopping.is_none() && (context.is_cancelled() || timeout.is_some_and(|t| elapsed >= t)) {
                outcome.cancelled = true;
                tree.signal(false);
                stopping = Some(now);
            }
            if stopping.is_some_and(|t| now.duration_since(t) >= grace) { tree.signal(true); }
            if exited.is_none() {
                if let Some(status) = tree.child.try_wait()? {
                    outcome.code = status.code().unwrap_or(-1);
                    exited = Some(now);
                }
            }
            if let Some(exit) = exited {
                if closed || now.duration_since(exit) >= grace {
                    if !closed || outcome.cancelled { tree.signal(true); }
                    break;
                }
            }
            let wait = Duration::from_millis(20);
            if closed {
                std::thread::sleep(wait);
            } else {
                match receive.recv_timeout(wait) {
                    Ok(Stream::Failed(e)) => return Err(e),
                    Ok(Stream::Data(false, bytes)) => outcome.stdout.append(&bytes, limits.capture_bytes, limits.stdout_bytes),
                    Ok(Stream::Data(true, bytes)) => {
                        for byte in bytes {
                            if byte == b'\n' {
                                if let Some(body) = line.strip_prefix(b"[script] ") {
                                    message = String::from_utf8_lossy(body).trim().chars().take(512).collect();
                                    outcome.events += 1;
                                } else {
                                    outcome.stderr.append(&line, 0, limits.stderr_bytes);
                                    outcome.stderr.append(b"\n", 0, limits.stderr_bytes);
                                }
                                line.clear();
                            } else {
                                line.push(byte);
                                if line.len() >= 8192 {
                                    outcome.stderr.append(&line, 0, limits.stderr_bytes);
                                    line.clear();
                                }
                            }
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => closed = true,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
            if !message.is_empty() && last.elapsed() >= interval {
                progress(&message);
                message.clear();
                last = now;
            } else if last.elapsed() >= heartbeat {
                progress("running");
                last = now;
            }
        }
        if !message.is_empty() { progress(&message); }
        outcome.stderr.append(&line, 0, limits.stderr_bytes);
        outcome.elapsed = start.elapsed();
        Ok(outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn bounded_streams_match_neutral_capture_vectors() {
        let cases: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/build-output.json")).unwrap();
        for case in cases["cases"].as_array().unwrap() {
            let mut capture = Capture::default();
            for chunk in case["chunks"].as_array().unwrap() {
                capture.append(chunk.as_str().unwrap().as_bytes(), case["headLimit"].as_u64().unwrap() as usize, case["tailLimit"].as_u64().unwrap() as usize);
            }
            assert_eq!(capture.head, case["head"].as_str().unwrap().as_bytes());
            assert_eq!(capture.text(), case["tail"]);
            assert_eq!(capture.total as u64, case["bytes"].as_u64().unwrap());
            assert_eq!(capture.truncated(), case["truncated"]);
        }
    }

    #[test]
    fn child_wait_fixture() {
        if std::env::var_os("SEMIO_MCP_WAIT_FIXTURE").is_some() { std::thread::sleep(Duration::from_secs(30)); }
    }

    #[test]
    fn inherited_output_fixture() {
        let Ok(address) = std::env::var("SEMIO_MCP_PIPE_FIXTURE") else { return };
        if std::env::var_os("SEMIO_MCP_PIPE_GRANDCHILD").is_some() {
            let _connection = std::net::TcpStream::connect(address).unwrap();
            std::thread::sleep(Duration::from_secs(8));
        } else {
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "process::tests::inherited_output_fixture"])
                .env("SEMIO_MCP_PIPE_GRANDCHILD", "1")
                .spawn().unwrap();
        }
    }

    #[test]
    fn orphaned_output_writer_is_terminated_after_drain_grace() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let mut surface = crate::BuildSurface::embedded().unwrap();
        surface.policy.limits.cancel_grace_ms = 750;
        let process = Process { root: Path::new("."), binary: &std::env::current_exe().unwrap(), policy: &surface.policy };
        let environment = BTreeMap::from([("SEMIO_MCP_PIPE_FIXTURE".to_owned(), listener.local_addr().unwrap().to_string())]);
        let args = ["--exact".into(), "process::tests::inherited_output_fixture".into()];
        let outcome = process.run(&args, &environment, &Context::default(), Some(Duration::from_secs(5)), |_| {}).unwrap();
        assert_eq!(outcome.code, 0);
        let (mut connection, _) = listener.accept().unwrap();
        connection.set_nonblocking(false).unwrap();
        connection.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        assert_eq!(connection.read(&mut [0]).unwrap(), 0);
    }

    #[test]
    fn deadline_cancels_running_child() {
        let surface = crate::BuildSurface::embedded().unwrap();
        let process = Process { root: Path::new("."), binary: &std::env::current_exe().unwrap(), policy: &surface.policy };
        let environment = BTreeMap::from([("SEMIO_MCP_WAIT_FIXTURE".to_owned(), "1".to_owned())]);
        let args = ["--exact".into(), "process::tests::child_wait_fixture".into()];
        let outcome = process.run(&args, &environment, &Context::default(), Some(Duration::from_millis(100)), |_| {}).unwrap();
        assert!(outcome.cancelled);
        assert!(outcome.elapsed < Duration::from_secs(10));
    }
}
