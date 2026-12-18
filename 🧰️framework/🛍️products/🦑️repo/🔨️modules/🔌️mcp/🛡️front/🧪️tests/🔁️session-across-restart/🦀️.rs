//! 🔁️ A fake client keeps one session open while the fake backend dies, is replaced by a new generation or refuses to start; the client must never see the session drop.

use semio_framework_repo_mcp_front::launch::probe;
use semio_framework_repo_mcp_front::scan::{classify, decode_string, member, Kind};
use semio_framework_repo_mcp_front::{run, Config, Spawner};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

struct Feed(Receiver<Vec<u8>>, Vec<u8>);

impl Read for Feed {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.1.is_empty() { match self.0.recv() { Ok(bytes) => self.1 = bytes, Err(_) => return Ok(0) } }
        let count = self.1.len().min(buffer.len());
        buffer[..count].copy_from_slice(&self.1[..count]);
        self.1.drain(..count);
        Ok(count)
    }
}

struct Tap(Sender<Vec<u8>>);

impl Write for Tap {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> { let _ = self.0.send(buffer.to_vec()); Ok(buffer.len()) }
    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

struct Client {
    input: Option<Sender<Vec<u8>>>,
    output: Receiver<Vec<u8>>,
    pending: Vec<u8>,
    front: Option<std::thread::JoinHandle<i32>>,
}

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-front-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn spawner(environment: Vec<(&'static str, String)>) -> Spawner {
    Arc::new(move || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_semio-mcp-front-fake-backend"));
        for (key, value) in &environment { command.env(key, value); }
        Ok(command)
    })
}

fn quick(name: &str, backend: Spawner) -> Config {
    let mut config = Config::new(name, backend);
    config.tick = Duration::from_millis(20);
    config.progress_every = Duration::from_millis(100);
    config.backoff_first = Duration::from_millis(50);
    config.backoff_max = Duration::from_millis(200);
    config.wait = Duration::from_secs(20);
    config.handshake = Duration::from_secs(10);
    config
}

impl Client {
    fn open(config: Config) -> Client {
        let (input, feed) = mpsc::channel();
        let (tap, output) = mpsc::channel();
        let front = std::thread::spawn(move || run(config, Feed(feed, Vec::new()), Tap(tap)));
        Client { input: Some(input), output, pending: Vec::new(), front: Some(front) }
    }

    fn send(&self, line: &str) { self.input.as_ref().unwrap().send(format!("{line}\n").into_bytes()).unwrap(); }

    fn line(&mut self, within: Duration) -> Option<String> {
        let end = Instant::now() + within;
        loop {
            if let Some(at) = self.pending.iter().position(|byte| *byte == b'\n') {
                let line: Vec<u8> = self.pending.drain(..=at).collect();
                return Some(String::from_utf8_lossy(&line).trim_end().to_owned());
            }
            let left = end.checked_duration_since(Instant::now())?;
            if let Ok(bytes) = self.output.recv_timeout(left) { self.pending.extend(bytes); }
        }
    }

    fn call(&mut self, id: u32, method: &str, params: &str) -> (Vec<String>, String) {
        self.send(&format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"{method}\",\"params\":{params}}}"));
        let mut notifications = Vec::new();
        loop {
            let line = self.line(Duration::from_secs(30)).unwrap_or_else(|| panic!("no answer to {method} {id}; saw {notifications:?}"));
            let message = classify(&line);
            if message.kind == Kind::Response && message.id == Some(id.to_string().as_str()) { return (notifications, line); }
            notifications.push(line);
        }
    }

    fn handshake(&mut self) -> String {
        let (_, reply) = self.call(1, "initialize", "{\"protocolVersion\":\"2025-06-18\",\"capabilities\":{},\"clientInfo\":{\"name\":\"fake-client\",\"version\":\"1\"}}");
        self.send("{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}");
        reply
    }

    fn text(reply: &str) -> String {
        let result = classify(reply).result.unwrap_or_else(|| panic!("not a result: {reply}"));
        let content = member(result, "content").unwrap();
        decode_string(member(content.trim_start_matches('[').trim_end_matches(']'), "text").unwrap()).unwrap()
    }

    fn pid(reply: &str) -> String {
        Client::text(reply).split_whitespace().next().unwrap().to_owned()
    }

    fn close(mut self) -> i32 {
        self.input = None;
        self.front.take().unwrap().join().unwrap()
    }
}

fn echo(client: &mut Client, id: u32) -> String { client.call(id, "tools/call", "{\"name\":\"echo\",\"arguments\":{},\"_meta\":{\"progressToken\":\"t\"}}").1 }

#[test]
fn the_handshake_is_answered_before_a_slow_backend_is_ready() {
    let mut client = Client::open(quick("slow-boot", spawner(vec![("FAKE_START_DELAY_MS", "1500".into())])));
    let started = Instant::now();
    let reply = client.handshake();
    assert!(started.elapsed() < Duration::from_millis(1200), "initialize waited for the backend");
    assert!(classify(&reply).result.is_some(), "{reply}");
    let (_, health) = client.call(2, "semio/front/health", "{}");
    assert!(health.contains("\"ready\":false"), "{health}");
    let (progress, reply) = client.call(3, "tools/call", "{\"name\":\"echo\",\"arguments\":{},\"_meta\":{\"progressToken\":\"t\"}}");
    assert!(progress.iter().any(|line| line.contains("notifications/progress") && line.contains("Warte auf das Backend")), "{progress:?}");
    assert!(Client::text(&reply).contains("generation=g0"));
    assert_eq!(client.close(), 0);
}

#[test]
fn the_first_run_handshake_names_the_server_not_the_cache() {
    let mut config = quick("repo-claude", spawner(vec![]));
    config.server = "repo".into();
    let mut client = Client::open(config);
    let init = client.handshake();
    assert!(init.contains("\"serverInfo\":{\"name\":\"repo\"") && !init.contains("repo-claude"), "{init}");
    assert_eq!(client.close(), 0);
}

#[test]
fn a_crash_mid_call_is_typed_and_the_next_call_waits_for_the_new_backend() {
    let mut client = Client::open(quick("crash", spawner(vec![("FAKE_START_DELAY_MS", "400".into())])));
    client.handshake();
    let first = Client::pid(&echo(&mut client, 2));
    let (_, lost) = client.call(3, "tools/call", "{\"name\":\"die\",\"arguments\":{}}");
    assert!(lost.contains("\"kind\":\"backend-lost\"") && lost.contains("\"retryable\":true"), "{lost}");
    assert!(lost.contains("Das Backend wurde beendet") && lost.contains("The backend stopped"), "{lost}");
    let (progress, again) = client.call(4, "tools/call", "{\"name\":\"echo\",\"arguments\":{},\"_meta\":{\"progressToken\":7}}");
    assert!(progress.iter().any(|line| line.contains("notifications/progress") && line.contains("\"progressToken\":7")), "{progress:?}");
    assert_ne!(Client::pid(&again), first, "the same backend answered after it died");
    assert_eq!(client.close(), 0);
}

#[test]
fn a_changed_generation_restarts_only_an_idle_backend() {
    let directory = scratch("generation");
    let record = directory.join("current.json");
    std::fs::write(&record, "{\"generation\":\"one\"}").unwrap();
    let mut config = quick("generation", spawner(vec![]));
    config.watch = vec![record.clone()];
    let mut client = Client::open(config);
    client.handshake();
    let first = Client::pid(&echo(&mut client, 2));
    client.send("{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{\"name\":\"slow\",\"arguments\":{\"ms\":700}}}");
    std::thread::sleep(Duration::from_millis(150));
    std::fs::write(&record, "{\"generation\":\"two\"}").unwrap();
    let busy = loop {
        let line = client.line(Duration::from_secs(10)).expect("slow call answered");
        if classify(&line).id == Some("3") { break line; }
    };
    assert_eq!(Client::pid(&busy), first, "the backend was replaced while a call was running");
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut next = 4;
    let second = loop {
        let pid = Client::pid(&echo(&mut client, next));
        next += 1;
        if pid != first || Instant::now() > deadline { break pid; }
        std::thread::sleep(Duration::from_millis(100));
    };
    assert_ne!(second, first, "the idle backend kept running after the generation changed");
    assert_eq!(client.close(), 0);
}

#[test]
fn watched_reload_keeps_a_ready_backend_serving_during_the_delay() {
    let directory = scratch("watch-delay");
    let record = directory.join("current.json");
    std::fs::write(&record, "one").unwrap();
    let mut config = quick("watch-delay", spawner(vec![("FAKE_REPORT_NOTIFICATIONS", "1".into())]));
    config.watch = vec![record.clone()];
    config.backoff_first = Duration::from_millis(1200);
    config.backoff_max = Duration::from_millis(1200);
    let mut client = Client::open(config);
    client.handshake();
    let first = Client::pid(&echo(&mut client, 2));
    std::fs::write(&record, "two").unwrap();
    std::thread::sleep(Duration::from_millis(700));
    client.send("{\"jsonrpc\":\"2.0\",\"method\":\"notifications/example\"}");
    let deadline = Instant::now() + Duration::from_millis(350);
    let mut seen = false;
    while Instant::now() < deadline && !seen { seen = client.line(Duration::from_millis(50)).is_some_and(|line| line.contains("notifications/fake/seen")); }
    assert!(seen, "notification lost during watch delay");
    assert_eq!(Client::pid(&echo(&mut client, 3)), first, "ready backend stopped before the delay");
    let deadline = Instant::now() + Duration::from_secs(8);
    let mut id = 4;
    loop {
        let current = Client::pid(&echo(&mut client, id)); id += 1;
        if current != first { break; }
        assert!(Instant::now() < deadline, "watched replacement did not run");
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(client.close(), 0);
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn an_unstartable_backend_ends_in_a_typed_bilingual_fault_and_recovers_on_its_own() {
    let directory = scratch("refuse");
    let marker = directory.join("refuse");
    std::fs::write(&marker, "x").unwrap();
    let mut config = quick("refuse", spawner(vec![("FAKE_FAIL_FILE", marker.to_string_lossy().into_owned())]));
    config.wait = Duration::from_millis(1200);
    let mut client = Client::open(config);
    client.handshake();
    let (_, fault) = echo_pair(&mut client, 2);
    assert!(fault.contains("\"kind\":\"backend-unavailable\""), "{fault}");
    assert!(fault.contains("Das Backend konnte nicht gestartet werden") && fault.contains("The backend could not be started"), "{fault}");
    assert!(fault.contains("refuses to start"), "the backend's own words are missing: {fault}");
    std::fs::remove_file(&marker).unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut next = 3;
    loop {
        let (_, reply) = echo_pair(&mut client, next);
        next += 1;
        if classify(&reply).result.is_some() { break; }
        assert!(Instant::now() < deadline, "the front never reconnected: {reply}");
    }
    assert_eq!(client.close(), 0);
}

#[test]
fn repeated_pre_ready_failures_are_paced_and_the_waiting_client_recovers() {
    let directory = scratch("paced");
    let marker = directory.join("refuse");
    std::fs::write(&marker, "x").unwrap();
    let attempts = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&attempts);
    let path = marker.clone();
    let backend: Spawner = Arc::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        let mut command = Command::new(env!("CARGO_BIN_EXE_semio-mcp-front-fake-backend"));
        command.env("FAKE_FAIL_FILE", &path);
        Ok(command)
    });
    let mut config = quick("paced", backend);
    config.wait = Duration::from_millis(300);
    config.backoff_first = Duration::from_millis(250);
    config.backoff_max = Duration::from_secs(1);
    let mut client = Client::open(config);
    client.handshake();
    let (progress, fault) = echo_pair(&mut client, 2);
    assert!(fault.contains("\"kind\":\"backend-unavailable\""), "{fault}");
    assert!(progress.iter().any(|line| line.contains("notifications/progress")), "{progress:?}");
    assert!(attempts.load(Ordering::SeqCst) <= 2, "unpaced retry");
    std::fs::remove_file(&marker).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut id = 3;
    loop {
        let (_, reply) = echo_pair(&mut client, id); id += 1;
        if classify(&reply).result.is_some() { break; }
        assert!(Instant::now() < deadline, "backend did not recover: {reply}");
    }
    assert_eq!(client.close(), 0);
    let _ = std::fs::remove_dir_all(directory);
}

fn echo_pair(client: &mut Client, id: u32) -> (Vec<String>, String) {
    client.call(id, "tools/call", "{\"name\":\"echo\",\"arguments\":{},\"_meta\":{\"progressToken\":\"t\"}}")
}

#[test]
fn the_tool_list_is_served_from_the_snapshot_and_reconciled_when_the_backend_differs() {
    let directory = scratch("snapshot");
    let cache = directory.join("front").join("snapshot.json");
    std::fs::create_dir_all(cache.parent().unwrap()).unwrap();
    std::fs::write(&cache, "{\"initialize\":{\"protocolVersion\":\"2025-06-18\",\"capabilities\":{\"tools\":{\"listChanged\":true}},\"serverInfo\":{\"name\":\"cached\",\"version\":\"old\"}},\"tools\":{\"tools\":[{\"name\":\"stale-tool\"}]}}").unwrap();
    let mut config = quick("snapshot", spawner(vec![("FAKE_START_DELAY_MS", "800".into()), ("FAKE_GENERATION", "g9".into())]));
    config.cache = Some(cache.clone());
    let mut client = Client::open(config);
    let init = client.handshake();
    assert!(init.contains("\"cached\""), "{init}");
    let (_, listed) = client.call(2, "tools/list", "{}");
    assert!(listed.contains("stale-tool"), "{listed}");
    let mut changed = false;
    let deadline = Instant::now() + Duration::from_secs(15);
    while !changed && Instant::now() < deadline {
        changed = client.line(Duration::from_millis(200)).is_some_and(|line| line.contains("notifications/tools/list_changed"));
    }
    assert!(changed, "no list_changed after the backend reported other tools");
    let (_, live) = client.call(3, "tools/list", "{}");
    assert!(live.contains("tool-of-g9") && !live.contains("stale-tool"), "{live}");
    assert_eq!(client.close(), 0);
    assert!(std::fs::read_to_string(&cache).unwrap().contains("tool-of-g9"), "the snapshot was not refreshed");
}

#[test]
fn a_delivered_request_is_answered_even_when_the_client_closes_its_input_at_once() {
    let mut client = Client::open(quick("eof", spawner(vec![])));
    client.handshake();
    client.send("{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"slow\",\"arguments\":{\"ms\":300}}}");
    client.input = None;
    let reply = loop {
        let line = client.line(Duration::from_secs(10)).expect("answer after input closed");
        if classify(&line).id == Some("2") { break line; }
    };
    assert!(classify(&reply).result.is_some(), "{reply}");
    assert_eq!(client.front.take().unwrap().join().unwrap(), 0);
}

#[test]
fn the_probe_reports_a_healthy_and_a_broken_backend() {
    let healthy = probe(&quick("probe-ok", spawner(vec![])), Duration::from_secs(20));
    assert!(healthy.ready && healthy.tools == Some(2), "{healthy:?}");
    assert!(healthy.text().contains("Das Backend ist bereit"));
    let directory = scratch("probe");
    let marker: &Path = &directory.join("refuse");
    std::fs::write(marker, "x").unwrap();
    let broken = probe(&quick("probe-bad", spawner(vec![("FAKE_FAIL_FILE", marker.to_string_lossy().into_owned())])), Duration::from_secs(2));
    assert!(!broken.ready, "{broken:?}");
    assert!(broken.json().contains("\"ready\":false") && broken.text().contains("nicht bereit"));
}
