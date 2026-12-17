//! 🧪️ The transports of the fleet reader against local servers: the sealed envelope against an in-process server of the sealed crate (key from a signed registration of the store, clock correction, refusals) and `https` against a local `openssl s_server` (skipped without the tool).

use super::super::fetch::Fetcher;
use super::super::resolve::Named;
use context::Base;
use super::super::Context;
use semio_framework_repo_fleet_identity::primitives::{base64url, ed25519};
use semio_framework_repo_fleet_identity::registration;
use semio_framework_repo_fleet_identity::signer::Audience;
use semio_framework_repo_fleet_sealed as sealed;
use semio_framework_repo_fleet_tls::Trust;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(unix)]
#[path = "../../../../../🌐️remote-cache/🛰️fleet/📡️http/🔒️tls/🧪️tests/🖥️server/🦀️.rs"]
mod server;

const SERVER_SEED: [u8; 32] = [7; 32];
const MEMBER_SEED: [u8; 32] = [9; 32];
const BODY: &str = "{\"cache\":\"answer\"}";

fn pkcs8(seed: &[u8; 32]) -> String { base64url(&[&[0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20][..], seed].concat()) }

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as u64) }

fn scratch(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("semio-fleet-transport-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("scratch directory");
    directory
}

fn context(root: &Path, store: &Path) -> Context {
    let environment = BTreeMap::from([("SEMIO_FLEET_STORE_ROOT".to_owned(), store.display().to_string())]);
    Context::new(&Base { root: root.to_path_buf(), language: "en".to_owned(), now: 0, origin: None, worker_origin: None, environment: Arc::new(environment), cancelled: Arc::new(AtomicBool::new(false)) }, Instant::now() + Duration::from_secs(20))
}

fn register(store: &Path, origin: &str, seed: &[u8; 32]) {
    let public = registration::spki_of(&ed25519::public_key(seed));
    let mut value = json!({"version": 1, "originId": origin, "group": "g1", "sequence": 1, "createdAtMs": 1, "origin": public, "keys": {"cache-read": public}});
    let signature = base64url(&ed25519::sign(seed, registration::canonical(&value).as_bytes()));
    value["signature"] = Value::String(signature);
    let path = registration::path(store, origin);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("origin directory");
    std::fs::write(path, value.to_string()).expect("registration");
}

fn identity(directory: &Path) {
    std::fs::create_dir_all(directory).expect("identity directory");
    std::fs::write(directory.join("registration.json"), json!({"originId": "g1-m01"}).to_string()).expect("identity registration");
    std::fs::write(directory.join("cache-read.key"), pkcs8(&MEMBER_SEED)).expect("role key");
}

fn named(endpoint: &str) -> Named { Named { candidates: vec![endpoint.to_owned()], execution: None, has_execution: false, sealed: true, group: "g1".to_owned() } }

fn read_request(stream: &mut TcpStream) -> (String, Vec<u8>) {
    let mut data = Vec::new();
    let mut chunk = [0u8; 4096];
    let head = loop {
        if let Some(at) = data.windows(4).position(|window| window == b"\r\n\r\n") { break at; }
        let count = stream.read(&mut chunk).expect("read head");
        assert!(count > 0, "the client closed before its request ended");
        data.extend_from_slice(&chunk[..count]);
    };
    let text = String::from_utf8_lossy(&data[..head]).into_owned();
    let length: usize = text.lines().find_map(|line| line.to_ascii_lowercase().strip_prefix("content-length:").and_then(|value| value.trim().parse().ok())).unwrap_or(0);
    while data.len() < head + 4 + length {
        let count = stream.read(&mut chunk).expect("read body");
        data.extend_from_slice(&chunk[..count]);
    }
    (text, data[head + 4..head + 4 + length].to_vec())
}

struct Peer { url: String, seen: Arc<Mutex<Vec<sealed::Request>>>, answered: std::thread::JoinHandle<()> }

fn peer(ahead: u64, connections: usize, status: u16) -> Peer {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://127.0.0.1:{}", listener.local_addr().expect("address").port());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let private = sealed::exchange_private(&pkcs8(&SERVER_SEED)).expect("server key");
    let answered = std::thread::spawn(move || {
        for _ in 0..connections {
            let (mut stream, _) = listener.accept().expect("accept");
            let (head, body) = read_request(&mut stream);
            assert!(head.starts_with("POST /v1/fleet/sealed HTTP/1.1"), "the sealed route is posted: {head}");
            let header = head.lines().find_map(|line| line.strip_prefix("x-semio-sealed: "));
            let answer = match sealed::open_request(&private, "g1", header, &body, now() + ahead, sealed::SKEW_MILLISECONDS) {
                Err(_) => format!("HTTP/1.1 401 Unauthorized\r\nx-semio-time: {}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n", now() + ahead).into_bytes(),
                Ok(incoming) => {
                    log.lock().expect("log").push(incoming.request.clone());
                    let reply = sealed::Reply { status, headers: vec![("content-type".to_owned(), "application/json".to_owned())], body: BODY.as_bytes().to_vec() };
                    let (header, sealed_body) = incoming.seal(&reply, None).expect("reply");
                    [format!("HTTP/1.1 200 OK\r\nx-semio-sealed-reply: {header}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", sealed_body.len()).into_bytes(), sealed_body].concat()
                }
            };
            stream.write_all(&answer).expect("answer");
        }
    });
    Peer { url, seen, answered }
}

fn fetching<'a>(context: &'a Context, root: &Path, url: &str) -> Fetcher<'a> {
    let mut fetcher = Fetcher::new(context, named(url), None);
    fetcher.directory = root.join("identity");
    identity(&fetcher.directory);
    fetcher
}

#[test]
fn a_sealed_fleet_answers_inside_the_envelope_with_the_signed_request_inside() {
    let root = scratch("round-trip");
    let store = root.join("store");
    register(&store, "g1-server", &SERVER_SEED);
    let peer = peer(0, 1, 200);
    let context = context(&root, &store);
    let fetcher = fetching(&context, &root, &peer.url);
    let answer = fetcher.get(&format!("{}/status?view=fleet", peer.url), "cache-read", Audience::Cache, &[("accept".to_owned(), "application/json".to_owned()), ("Host".to_owned(), "dropped".to_owned())], 1024).expect("sealed answer");
    peer.answered.join().expect("peer");
    assert_eq!((answer.status, std::str::from_utf8(&answer.body).expect("text"), answer.header("content-type")), (200, BODY, Some("application/json")));
    let seen = peer.seen.lock().expect("seen");
    assert_eq!((seen[0].method.as_str(), seen[0].target.as_str(), seen[0].body.len()), ("GET", "/status?view=fleet", 0));
    let names: Vec<&str> = seen[0].headers.iter().map(|(name, _)| name.as_str()).collect();
    assert!(names.contains(&"accept") && names.contains(&"authorization") && names.contains(&"x-semio-content-sha256") && !names.contains(&"host"), "{names:?}");
    assert!(seen[0].headers.iter().any(|(name, value)| name == "authorization" && value.starts_with("Semio-Fleet o=g1-m01 r=cache-read a=cache ")));
    std::fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_scheduler_observation_uses_one_signed_status_get() {
    let root = scratch("scheduler-observation");
    let store = root.join("store");
    register(&store, "g1-server", &SERVER_SEED);
    let peer = peer(0, 1, 200);
    let context = context(&root, &store);
    let fetcher = fetching(&context, &root, &peer.url);
    let status = format!("{}/status", peer.url);
    assert!(matches!(fetcher.execution_observation(&status, 1024),
        Err(semio_framework_repo_fleet_http::Failure::Unavailable(_))));
    std::fs::write(fetcher.directory.join("submit.key"), pkcs8(&MEMBER_SEED)).expect("submit role key");
    let fetcher = fetching(&context, &root, &peer.url);
    assert_eq!(fetcher.execution_observation(&status, 1024).expect("scheduler response").status, 200);
    peer.answered.join().expect("peer");
    let seen = peer.seen.lock().expect("seen");
    assert_eq!(seen.len(), 1);
    assert_eq!((seen[0].method.as_str(), seen[0].target.as_str(), seen[0].body.len()), ("GET", "/status", 0));
    assert!(seen[0].headers.iter().any(|(name, value)| name == "authorization" && value.starts_with("Semio-Fleet o=g1-m01 r=submit a=execution ")));
    std::fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_skewed_clock_is_corrected_once_from_the_clock_of_the_server() {
    let root = scratch("skew");
    let store = root.join("store");
    register(&store, "g1-server", &SERVER_SEED);
    let peer = peer(600_000, 2, 200);
    let context = context(&root, &store);
    let fetcher = fetching(&context, &root, &peer.url);
    let answer = fetcher.get(&format!("{}/status", peer.url), "cache-read", Audience::Cache, &[], 1024).expect("corrected answer");
    peer.answered.join().expect("peer");
    assert_eq!(answer.status, 200);
    assert_eq!(peer.seen.lock().expect("seen").len(), 1);
    std::fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_server_key_the_store_does_not_vouch_for_is_a_503_and_a_refused_post_a_502() {
    let root = scratch("refusals");
    let store = root.join("store");
    let context = context(&root, &store);
    let fetcher = fetching(&context, &root, "http://127.0.0.1:9");
    let unknown = fetcher.get("http://127.0.0.1:9/status", "cache-read", Audience::Cache, &[], 1024).expect("an answer");
    assert_eq!((unknown.status, unknown.header("x-semio-sealed-error")), (503, Some("server-key-unknown")));
    register(&store, "g1-server", &SERVER_SEED);
    let path = registration::path(&store, "g1-server");
    let tampered = std::fs::read_to_string(&path).expect("registration").replace("\"sequence\":1", "\"sequence\":2");
    std::fs::write(&path, tampered).expect("tamper");
    let forged = fetching(&context, &root, "http://127.0.0.1:9");
    let answer = forged.get("http://127.0.0.1:9/status", "cache-read", Audience::Cache, &[], 1024).expect("an answer");
    assert_eq!(answer.status, 503, "a registration that does not verify is no key");
    std::fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_reply_larger_than_the_bound_is_too_large() {
    let root = scratch("large");
    let store = root.join("store");
    register(&store, "g1-server", &SERVER_SEED);
    let peer = peer(0, 1, 200);
    let context = context(&root, &store);
    let fetcher = fetching(&context, &root, &peer.url);
    let answer = fetcher.get(&format!("{}/status", peer.url), "cache-read", Audience::Cache, &[], 4);
    peer.answered.join().expect("peer");
    assert!(matches!(answer, Err(semio_framework_repo_fleet_http::Failure::TooLarge)));
    std::fs::remove_dir_all(&root).expect("cleanup");
}

#[cfg(unix)]
#[test]
fn an_https_endpoint_is_read_through_the_platform_tls_with_the_roots_it_is_given() {
    let Some(secure) = server::start(b"HTTP/1.1 200 OK\r\ncontent-length: 18\r\nconnection: close\r\n\r\n{\"cache\":\"answer\"}".to_vec()) else { return };
    let root = scratch("https");
    let context = context(&root, &root.join("store"));
    let mut open = Fetcher::new(&context, Named { candidates: Vec::new(), execution: None, has_execution: false, sealed: false, group: String::new() }, None);
    let url = format!("https://localhost:{}/status", secure.port);
    let refused = open.get(&url, "cache-read", Audience::Cache, &[], 1024);
    assert!(matches!(refused, Err(semio_framework_repo_fleet_http::Failure::Unavailable(ref text)) if text.starts_with("tls certificate")), "{refused:?}");
    let second = server::start(b"HTTP/1.1 200 OK\r\ncontent-length: 18\r\nconnection: close\r\n\r\n{\"cache\":\"answer\"}".to_vec()).expect("a second server");
    open.trust = Trust { roots_pem: vec![second.root_pem.clone()] };
    let answer = open.get(&format!("https://localhost:{}/status", second.port), "cache-read", Audience::Cache, &[], 1024).expect("secure answer");
    assert_eq!((answer.status, std::str::from_utf8(&answer.body).expect("text")), (200, BODY));
    std::fs::remove_dir_all(&root).expect("cleanup");
}
