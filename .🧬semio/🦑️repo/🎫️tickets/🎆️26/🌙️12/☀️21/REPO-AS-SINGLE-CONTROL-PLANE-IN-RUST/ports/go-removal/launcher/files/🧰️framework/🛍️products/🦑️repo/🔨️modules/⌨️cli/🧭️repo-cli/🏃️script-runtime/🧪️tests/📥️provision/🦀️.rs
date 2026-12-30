//! 📥️ Provisioning outcomes and refusals over loopback transfers of synthetic runtime archives.
use super::*;
use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

const CASES: &str = include_str!("🔣️.json");
const PROVISION: &str = include_str!("../../../../../🚀️launcher/🧪️tests/🧫️fixtures/📥️provision-contract/🔣️.json");

fn load(source: &str) -> Value { serde_json::from_str(source).unwrap() }

fn bytes(hex: &Value) -> Vec<u8> {
    let hex = hex.as_str().unwrap();
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect()
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = base.join(format!("provision-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self(root.canonicalize().unwrap())
    }

    fn residue(&self) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(self.0.join("bun")) else { return Vec::new(); };
        entries.map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with(".prepare-") || name.starts_with(".lock-")).collect()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn serve(status: &'static str, body: Option<Vec<u8>>) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut held = Vec::new();
        for mut connection in listener.incoming().map_while(Result::ok) {
            let _ = connection.read(&mut [0; 1024]);
            observed.fetch_add(1, Ordering::SeqCst);
            let length = body.as_ref().map_or(64, Vec::len);
            let _ = write!(connection, "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n");
            match &body {
                Some(body) => { let _ = connection.write_all(body); }
                None => held.push(connection),
            }
        }
    });
    (url, requests)
}

fn runtime() -> Value {
    let cases = load(CASES);
    json!({"version": cases["version"], "download": {"base": "https://example.invalid/releases", "format": "zip",
        "member": cases["member"], "maximumExtractedBytes": 1 << 20}, "probe": {"arguments": ["--version"]}})
}

fn provision(user: &Path, pinned: &[u8], mirror: &str, mut cancelled: impl FnMut() -> bool,
    language: Result<&'static str, String>) -> Result<PathBuf, Option<Refusal>> {
    let digest = semio_framework_hash::sha256_hex(pinned);
    let distribution = json!({"archive": load(CASES)["archive"], "bytes": pinned.len(), "platform": "linux", "arch": "x64"});
    let stores = version::RuntimeStores { tools: user.join("tools"), user: user.join("bun").join(&digest), archive: &digest,
        executable: "bun", distribution: &distribution, maximum_extracted_bytes: 1 << 20 };
    let messages = load(registry::RAW)["messages"].take();
    acquire_runtime(&stores, None, "bun", &runtime(), Some(mirror), false, || cancelled(), || language, &messages)
}

#[test]
fn every_shared_provisioning_row_ends_as_stated() {
    let cases = load(CASES);
    let honest = bytes(&cases["honest"]);
    for row in load(PROVISION)["provisioning"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let mutation = row["mutation"].as_str().unwrap();
        let scratch = Scratch::new(mutation);
        let pinned = if cases["mutations"][mutation].is_string() { bytes(&cases["mutations"][mutation]) } else { honest.clone() };
        let mut served = pinned.clone();
        match mutation {
            "flip" => served[40] ^= 1,
            "truncate" => served.truncate(served.len() - 16),
            "extend" => served.extend_from_slice(&[0; 16]),
            _ => {}
        }
        let (mirror, _) = serve(if mutation == "missing" { "404 Not Found" } else { "200 OK" }, Some(served));
        let outcome = provision(&scratch.0, &pinned, &mirror, || false, Ok("en"));
        if row["outcome"] == "installed" {
            let executable = outcome.unwrap_or_else(|_| panic!("{name}"));
            assert!(executable.is_file(), "{name}");
        } else {
            let refusal = outcome.err().flatten().unwrap_or_else(|| panic!("{name}: no refusal"));
            assert_eq!((refusal.id, refusal.code), (row["outcome"].as_str().unwrap(), 2), "{name}");
            assert_eq!(refusal.field("what"), row["what"].as_str(), "{name}");
            assert!(!scratch.0.join("bun").join(semio_framework_hash::sha256_hex(&pinned)).exists(), "{name}");
        }
        assert_eq!(scratch.residue(), Vec::<String>::new(), "{name}");
    }
}

#[test]
fn concurrent_starts_download_the_archive_once() {
    let scratch = Scratch::new("peers");
    let honest = bytes(&load(CASES)["honest"]);
    let (mirror, requests) = serve("200 OK", Some(honest.clone()));
    std::thread::scope(|scope| {
        let starts: Vec<_> = (0..4).map(|_| scope.spawn(|| provision(&scratch.0, &honest, &mirror, || false, Ok("en")).is_ok())).collect();
        for start in starts { assert!(start.join().unwrap()); }
    });
    assert_eq!(requests.load(Ordering::SeqCst), 1);
    assert_eq!(scratch.residue(), Vec::<String>::new());
}

#[test]
fn a_cancelled_download_ends_with_130_and_leaves_nothing_behind() {
    let scratch = Scratch::new("cancel");
    let honest = bytes(&load(CASES)["honest"]);
    let (mirror, requests) = serve("200 OK", None);
    let stop = AtomicBool::new(false);
    let outcome = provision(&scratch.0, &honest, &mirror, || {
        stop.fetch_or(requests.load(Ordering::SeqCst) > 0, Ordering::SeqCst)
    }, Ok("en"));
    let refusal = outcome.err().flatten().unwrap();
    assert_eq!((refusal.id, refusal.code), ("cancelled", 130));
    assert!(!scratch.0.join("bun").join(semio_framework_hash::sha256_hex(&honest)).exists());
    assert_eq!(scratch.residue(), Vec::<String>::new());
}

#[test]
fn every_shared_refusal_is_answered_before_a_transfer() {
    let honest = bytes(&load(CASES)["honest"]);
    for row in load(PROVISION)["refusals"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let scratch = Scratch::new(id);
        let outcome = row["outcome"].as_str().unwrap();
        if id == "unsupported-host" {
            let cache = load(registry::RAW)["cache"].take();
            let mut unpinned = runtime();
            unpinned["distributions"] = json!([]);
            let stores = version::runtime_stores(&scratch.0, &cache, "bun", &unpinned, &|_| None);
            assert!(matches!(stores, Err(version::StoreError::Unsupported { .. })), "{id}");
            continue;
        }
        let refused = match id {
            "plain-http-mirror" => provision(&scratch.0, &honest, "http://example.com/mirror", || false, Ok("de")),
            "cache-path-too-long" => provision(&scratch.0.join("d".repeat(260)), &honest, "https://example.invalid", || false, Ok("de")),
            id => panic!("Unknown refusal case {id}"),
        };
        assert_eq!(refused.err().flatten().unwrap().id, outcome, "{id}");
    }
}

#[test]
fn without_a_language_the_start_is_refused_before_anything_is_downloaded() {
    let scratch = Scratch::new("language");
    let honest = bytes(&load(CASES)["honest"]);
    let (mirror, requests) = serve("200 OK", Some(honest.clone()));
    let refusal = provision(&scratch.0, &honest, &mirror, || false, Err("No language selected\nKeine Sprache".into()))
        .err().flatten().unwrap();
    assert_eq!((refusal.id, refusal.code), ("languageRefused", 2));
    assert_eq!(refusal.field("reason"), Some("No language selected\nKeine Sprache"));
    assert_eq!(requests.load(Ordering::SeqCst), 0);
}
