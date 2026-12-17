//! 📡️ Turns owned child output and liveness into bounded serve observations.

use super::{now, Journal, POLICY};
use semio_framework_process_owned_child::tool_streams::relay;
use semio_framework_repo_js_regex::Regex;
use serde_json::json;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
#[cfg(unix)]
use std::os::fd::AsRawFd as Pipe;
#[cfg(windows)]
use std::os::windows::io::AsRawHandle as Pipe;
use std::sync::{atomic::AtomicBool, LazyLock, Mutex};
use std::time::{Duration, Instant};

static ANSI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07]*\x07", "u").unwrap());
static ADDRESS: LazyLock<Regex> = LazyLock::new(|| Regex::new(POLICY["readyAddress"].as_str().unwrap(), "u").unwrap());
static FAILURES: LazyLock<Vec<Regex>> = LazyLock::new(|| POLICY["failureLines"].as_array().unwrap().iter()
    .map(|value| Regex::new(value.as_str().unwrap(), "iu").unwrap()).collect());

/// ⌛️ Controls the two readiness deadlines of an owned monitored command.
pub(in super::super::super) struct Monitoring<'a> {
    pub first_log: Duration,
    pub ready: Duration,
    pub pattern: Option<&'a Regex>,
}

pub(super) struct Capture<'a> {
    options: Monitoring<'a>,
    pub started: Instant,
    written: u64,
    seen: bool,
    failure: bool,
    last: String,
    candidate: Option<String>,
    confirmed: bool,
    settling: bool,
    next_probe: Instant,
}

impl<'a> Capture<'a> {
    pub(super) fn new(options: Monitoring<'a>) -> Self {
        let started = Instant::now();
        Self { options, started, written: 0, seen: false, failure: false, last: String::new(),
            candidate: None, confirmed: false, settling: false, next_probe: started }
    }

    fn chunk(&mut self, journal: &mut Journal, bytes: &[u8]) -> io::Result<()> {
        let available = POLICY["maximumLogBytes"].as_u64().unwrap().saturating_sub(self.written);
        let count = bytes.len().min(usize::try_from(available).unwrap_or(usize::MAX));
        journal.log_file.write_all(&bytes[..count])?;
        self.written += count as u64;
        if !self.seen && !bytes.is_empty() {
            self.seen = true;
            journal.emit(&json!({"kind":"output","atMs":now()?}))?;
        }
        Ok(())
    }

    fn line(&mut self, journal: &mut Journal, bytes: &[u8]) -> io::Result<()> {
        let clean = ANSI.replace_all(&String::from_utf8_lossy(bytes), &mut |_| String::new());
        let limit = POLICY["maximumLineCharacters"].as_u64().unwrap() as usize;
        let line: String = clean.trim().chars().take(limit).collect();
        if line.is_empty() { return Ok(()); }
        if !self.failure && FAILURES.iter().any(|pattern| pattern.is_match(&line)) {
            self.failure = true;
            journal.emit(&json!({"kind":"failure-line","atMs":now()?,"line":line}))?;
        }
        if !self.settling && !self.confirmed && self.candidate.is_none() {
            self.candidate = ADDRESS.find_at(&line, 0).map(|address| address.text(&line).to_owned());
            if self.candidate.is_none() && self.options.pattern.is_some_and(|pattern| pattern.is_match(&line)) {
                self.confirmed = true;
                journal.emit(&json!({"kind":"ready","atMs":now()?,"url":null}))?;
            }
        }
        self.last = line;
        Ok(())
    }

    pub(super) fn tick(&mut self, journal: &mut Journal) -> io::Result<bool> {
        let current = Instant::now();
        if !self.confirmed && current >= self.next_probe {
            if let Some(url) = &self.candidate {
                self.next_probe = current + Duration::from_millis(POLICY["pollMilliseconds"].as_u64().unwrap());
                if accepts(url) {
                    self.confirmed = true;
                    journal.emit(&json!({"kind":"ready","atMs":now()?,"url":url}))?;
                }
            }
        }
        let elapsed = current.saturating_duration_since(self.started);
        let failure = if !self.seen && elapsed >= self.options.first_log { Some(("no-log", "")) }
            else if !self.confirmed && elapsed >= self.options.ready { Some(("ready-timeout", self.last.as_str())) }
            else { None };
        if let Some((reason, line)) = failure {
            journal.emit(&json!({"kind":"failed","atMs":now()?,"reason":reason,"line":line}))?;
            self.settle();
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn settle(&mut self) { self.settling = true; }

    pub(super) fn last(&self) -> &str { &self.last }
}

fn accepts(url: &str) -> bool {
    let Some((_, rest)) = url.split_once("://") else { return false; };
    let authority = rest.split(['/', '?', '#']).next().unwrap();
    let Some((host, port)) = authority.rsplit_once(':') else { return false; };
    let Ok(port) = port.parse::<u16>() else { return false; };
    let timeout = Duration::from_millis(30);
    let probe = |address| TcpStream::connect_timeout(&SocketAddr::new(address, port), timeout).is_ok();
    match host {
        "[::1]" => probe(Ipv6Addr::LOCALHOST.into()),
        "localhost" => probe(Ipv4Addr::LOCALHOST.into()) || probe(Ipv6Addr::LOCALHOST.into()),
        "127.0.0.1" | "0.0.0.0" => probe(Ipv4Addr::LOCALHOST.into()),
        _ => false,
    }
}

pub(super) struct State<'a> {
    pub journal: Journal,
    pub capture: Option<Capture<'a>>,
    pub error: Option<io::Error>,
}

struct Sink<'a, 'b> {
    state: &'a Mutex<State<'b>>,
    pending: Vec<u8>,
}

impl Sink<'_, '_> {
    fn line(&mut self) -> io::Result<()> {
        let mut state = self.state.lock().unwrap();
        let State { journal, capture, .. } = &mut *state;
        capture.as_mut().unwrap().line(journal, &self.pending)?;
        self.pending.clear();
        Ok(())
    }
}

impl Write for Sink<'_, '_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut state = self.state.lock().unwrap();
        let State { journal, capture, .. } = &mut *state;
        let capture = capture.as_mut().unwrap();
        capture.chunk(journal, bytes)?;
        for part in bytes.split_inclusive(|byte| matches!(byte, b'\r' | b'\n')) {
            let end = part.last().is_some_and(|byte| matches!(byte, b'\r' | b'\n'));
            let length = (part.len() - usize::from(end)).min(8192 - self.pending.len());
            self.pending.extend_from_slice(&part[..length]);
            if end && !self.pending.is_empty() {
                capture.line(journal, &self.pending)?;
                self.pending.clear();
            }
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

pub(super) fn pump(pipe: impl Pipe + Read, state: &Mutex<State<'_>>, exited: &AtomicBool) {
    let mut sink = Sink { state, pending: Vec::new() };
    let result = relay(pipe, &mut sink, exited, |_| {});
    let result = match result {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => Err(error),
        _ => sink.line(),
    };
    if let Err(error) = result { state.lock().unwrap().error.get_or_insert(error); }
}
