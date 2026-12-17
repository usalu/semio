use super::*;
use std::cell::RefCell;

const VECTORS: &str = include_str!("../../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🧪️tests/🔣️.json");
const ORACLE: &str = "🧰️framework/🔨️modules/🏃️process/🏗️build/🧰️toolchains/🧪️tests/🐍️oracle/🐍️.py";

fn root() -> PathBuf {
    let mut at = std::env::current_dir().unwrap();
    while !at.join(ORACLE).exists() { assert!(at.pop(), "workspace root not found"); }
    at
}

fn posix(path: &Path) -> String { path.to_string_lossy().replace('\\', "/") }

fn oracle(vectors: &Value) -> Value {
    let mut input = vectors.clone();
    input["policy"] = POLICY.clone();
    let mut child = std::process::Command::new("python3").args(["-I", &root().join(ORACLE).to_string_lossy()]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().expect("python3 is required for the independent implementation");
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), input.to_string().as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn tools_interpreters_and_links_equal_the_independent_implementation() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    let expected = oracle(&vectors);
    for (index, row) in vectors["tools"].as_array().unwrap().iter().enumerate() {
        let subject = tool_subject(row["tool"].as_str().unwrap(), row["host"].as_str().unwrap(), Path::new(row["root"].as_str().unwrap())).unwrap();
        let want = &expected["tools"][index];
        assert_eq!((posix(&subject.directory), posix(&subject.binary_directory), subject.url.as_str(), subject.identity.as_str()), (want["directory"].as_str().unwrap().to_owned(), want["binaryDirectory"].as_str().unwrap().to_owned(), want["url"].as_str().unwrap(), want["identity"].as_str().unwrap()), "{row}");
    }
    for (index, row) in vectors["interpreters"].as_array().unwrap().iter().enumerate() {
        let subject = interpreter_subject(row["series"].as_str().unwrap(), row["host"].as_str().unwrap(), Path::new(row["root"].as_str().unwrap())).unwrap();
        let want = &expected["interpreters"][index];
        assert_eq!((posix(&subject.directory), subject.url.as_str(), subject.identity.as_str()), (want["home"].as_str().unwrap().to_owned(), want["url"].as_str().unwrap(), want["identity"].as_str().unwrap()), "{row}");
    }
    for (index, row) in vectors["links"].as_array().unwrap().iter().enumerate() {
        assert_eq!(link_escapes(row["path"].as_str().unwrap(), row["target"].as_str().unwrap()), expected["links"][index].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn the_pinned_path_puts_cmake_and_ninja_first_under_the_spelling_in_use() {
    let entries = path_entries("linux-x64", Path::new("/t"), &["cmake", "ninja"]).unwrap();
    assert_eq!(entries.iter().map(|path| posix(path)).collect::<Vec<_>>(), ["/t/native/cmake/4.4.4/linux-x64-e5bb807f7728cb60/bin", "/t/native/ninja/1.13.2/linux-x64-5749cbc4e6682735"]);
    let environment = vec![("Path".to_owned(), "/usr/bin".to_owned())];
    let pinned = with_pinned_path(&environment, "linux-x64", Path::new("/t"), &["cmake"]).unwrap();
    assert_eq!(pinned.len(), 1);
    assert_eq!(pinned[0].0, "Path");
    assert!(pinned[0].1.starts_with("/t/native/cmake") && pinned[0].1.ends_with("/usr/bin"));
}

#[test]
fn hosts_outside_the_pins_and_messages_follow_the_vectors() {
    assert_eq!(host("freebsd", "x64").unwrap_err().key, "host");
    assert!(host("freebsd", "x64").unwrap_err().message.contains("freebsd-x64"));
    assert_eq!(host("darwin", "arm64").unwrap(), "darwin-arm64");
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    for row in vectors["messages"].as_array().unwrap() {
        let values: Vec<(String, String)> = row["values"].as_object().unwrap().iter().map(|(name, value)| (name.clone(), value.as_str().unwrap().to_owned())).collect();
        let borrowed: Vec<(&str, &str)> = values.iter().map(|row| (row.0.as_str(), row.1.as_str())).collect();
        let language = row["environment"]["SEMIO_LANGUAGE"].as_str();
        let text = message(row["key"].as_str().unwrap(), &borrowed, language);
        assert_eq!(text.contains(" / "), language.is_none(), "{row}");
    }
}

struct Fake { source: PathBuf, reported: String, offline: bool, calls: RefCell<Vec<String>> }

impl Port for Fake {
    fn platform(&self) -> &str { if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" } }
    fn offline(&self) -> bool { self.offline }
    fn language(&self) -> Option<&str> { Some("en") }
    fn fetch(&self, url: &str, destination: &Path, _: u64, _: &(dyn Fn() -> bool + Sync)) -> Result<(), String> { self.calls.borrow_mut().push(format!("fetch {url}")); std::fs::copy(&self.source, destination).map(|_| ()).map_err(|error| error.to_string()) }
    fn run(&self, program: &str, arguments: &[String], directory: &Path, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), String> { self.calls.borrow_mut().push(format!("run {program}")); System { platform: "", offline: false, language: None, log: &|_| {} }.run(program, arguments, directory, cancelled) }
    fn capture(&self, _: &str, _: &[String], _: &Path, _: &(dyn Fn() -> bool + Sync)) -> Result<String, String> { Ok(self.reported.clone()) }
    fn log(&self, line: &str) { self.calls.borrow_mut().push(format!("log {line}")); }
}

fn sandbox(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-native-tools-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    std::fs::canonicalize(path).unwrap()
}

fn archive(base: &Path, link: Option<&str>) -> (PathBuf, Subject, PathBuf) {
    let source = base.join("source/tool-1.2.3/bin");
    std::fs::create_dir_all(&source).unwrap();
    std::fs::write(source.join("tool"), "#!/bin/sh\necho tool 1.2.3\n").unwrap();
    #[cfg(unix)]
    if let Some(target) = link { std::os::unix::fs::symlink(target, base.join("source/tool-1.2.3/bin/alias")).unwrap(); }
    let _ = link;
    let file = base.join("tool.tar.gz");
    assert!(std::process::Command::new("tar").args(["-czf", &file.to_string_lossy(), "-C", &base.join("source").to_string_lossy(), "tool-1.2.3"]).status().unwrap().success());
    let data = std::fs::read(&file).unwrap();
    let tools = base.join("tools");
    let row = Distribution { archive: "tool.tar.gz".into(), format: "tar.gz".into(), bytes: data.len() as u64, sha256: sha256_hex(&data), prefix: "tool-1.2.3".into(), binary_directory: "bin".into(), binaries: vec!["tool".into()], directory: None };
    let directory = tools.join("native/tool/1.2.3/h-0123456789abcdef");
    let subject = Subject { tool: "tool".into(), version: "1.2.3".into(), host: "h".into(), binary_directory: directory.join("bin"), directory, url: "https://example.test/tool.tar.gz".into(), row, version_arguments: vec!["--version".into()], identity: "tool:1.2.3:h:x".into() };
    (file, subject, tools)
}

#[test]
fn a_pinned_archive_is_installed_once_and_proven_by_its_receipt() {
    let base = sandbox("install");
    let (file, subject, tools) = archive(&base, None);
    let port = Fake { source: file, reported: "tool 1.2.3\n".into(), offline: false, calls: RefCell::default() };
    let directory = prepare(&subject, &tools, &port, &|| false).unwrap();
    assert_eq!(directory, subject.binary_directory);
    assert!(regular(&directory.join("tool")));
    let fetches = port.calls.borrow().iter().filter(|call| call.starts_with("fetch")).count();
    assert_eq!(fetches, 1);
    prepare(&subject, &tools, &port, &|| false).unwrap();
    assert_eq!(port.calls.borrow().iter().filter(|call| call.starts_with("fetch")).count(), 1);
    std::fs::write(directory.join("tool"), "tampered").unwrap();
    assert_eq!(prepared(&subject, &tools, Some("en"), &|| false).unwrap_err().key, "receipt");
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn refusals_leave_nothing_installed() {
    let base = sandbox("refuse");
    let (file, mut subject, tools) = archive(&base, None);
    let offline = Fake { source: file.clone(), reported: "tool 1.2.3".into(), offline: true, calls: RefCell::default() };
    assert_eq!(prepare(&subject, &tools, &offline, &|| false).unwrap_err().key, "offline");
    let wrong = Fake { source: file.clone(), reported: "tool 9.9.9".into(), offline: false, calls: RefCell::default() };
    assert_eq!(prepare(&subject, &tools, &wrong, &|| false).unwrap_err().key, "pin");
    assert!(!subject.directory.exists());
    subject.row.bytes -= 1;
    let oversized = Fake { source: file.clone(), reported: "tool 1.2.3".into(), offline: false, calls: RefCell::default() };
    assert_eq!(prepare(&subject, &tools, &oversized, &|| false).unwrap_err().key, "checksum");
    assert!(!oversized.calls.borrow().iter().any(|call| call.starts_with("run ")));
    subject.row.bytes += 1;
    subject.row.sha256 = "0".repeat(64);
    let bad = Fake { source: file, reported: "tool 1.2.3".into(), offline: false, calls: RefCell::default() };
    assert_eq!(prepare(&subject, &tools, &bad, &|| false).unwrap_err().key, "checksum");
    assert!(!subject.directory.exists());
    assert_eq!(std::fs::read_dir(subject.directory.parent().unwrap()).unwrap().count(), 0);
    let _ = std::fs::remove_dir_all(base);
}

#[cfg(unix)]
#[test]
fn a_tree_with_a_link_that_leaves_it_is_refused() {
    let base = sandbox("link");
    let (file, subject, tools) = archive(&base, Some("../../../outside"));
    let port = Fake { source: file, reported: "tool 1.2.3".into(), offline: false, calls: RefCell::default() };
    assert_eq!(prepare(&subject, &tools, &port, &|| false).unwrap_err().key, "link");
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn pinned_tool_hashes_match_stream_vectors_and_stop_on_cancellation() {
    let contract: Value = serde_json::from_str(include_str!("stream-digests.json")).unwrap();
    let modulo = contract["byteModulo"].as_u64().unwrap();
    for row in contract["vectors"].as_array().unwrap() {
        let size = row["bytes"].as_u64().unwrap();
        let data: Vec<_> = (0..size).map(|offset| (offset % modulo) as u8).collect();
        let reader = std::io::Cursor::new(data);
        let (bytes, hash) = digest(reader, &|| false).unwrap();
        assert_eq!(bytes, size);
        assert_eq!(hash, row["sha256"].as_str().unwrap());
    }
    let mut reader = std::io::Cursor::new(vec![0; 128 * 1024]);
    let checks = std::cell::Cell::new(0);
    let cancel = || { checks.set(checks.get() + 1); checks.get() > 1 };
    assert_eq!(digest(&mut reader, &cancel).unwrap_err().kind(), std::io::ErrorKind::Interrupted);
    assert!((1..=64 * 1024).contains(&reader.position()));
}

#[test]
fn extracted_tree_verification_stops_after_admission_is_cancelled() {
    let contract: Value = serde_json::from_str(include_str!("tree-verification.json")).unwrap();
    let base = sandbox("verify-tree");
    for name in contract["files"].as_array().unwrap() {
        let path = base.join(name.as_str().unwrap());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "fixture").unwrap();
    }
    assert_eq!(verify_tree(&base, Some("en"), &|| false).unwrap(), contract["expectedEntries"].as_u64().unwrap() as usize);
    let observations = std::cell::Cell::new(0);
    let cancelled = || { observations.set(observations.get() + 1); contract["cancel"] == true && observations.get() > 2 };
    assert_eq!(verify_tree(&base, Some("en"), &cancelled).unwrap_err().key, "file");
    assert_eq!(observations.get(), 3);
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
#[ignore]
fn owned_tool_version_fixture() {
    let Ok(fixture) = std::fs::read_to_string("capture-case.json") else { return };
    let row: Value = serde_json::from_str(&fixture).unwrap();
    let size = row["output_bytes"].as_u64().unwrap() as usize;
    let marker = row["marker"].as_str().unwrap();
    if row["cancel_after_start"] == true {
        std::fs::write("running", "").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(row["delay_ms"].as_u64().unwrap()));
    }
    println!("{marker}{}", "x".repeat(size));
}

#[test]
fn the_system_version_probe_bounds_output_and_settles_cancellation() {
    let contract: Value = serde_json::from_str(include_str!("owned-version-capture.json")).unwrap();
    let base = sandbox("version-capture");
    let program = std::env::current_exe().unwrap();
    let arguments = ["--ignored", "--exact", "tests::owned_tool_version_fixture", "--nocapture"].map(str::to_owned);
    let system = System { platform: "", offline: false, language: Some("en"), log: &|_| {} };
    for row in contract.as_array().unwrap() {
        let marker = base.join("running");
        if marker.exists() { std::fs::remove_file(&marker).unwrap(); }
        std::fs::write(base.join("capture-case.json"), row.to_string()).unwrap();
        let captured = system.capture(&program.to_string_lossy(), &arguments, &base, &|| marker.is_file());
        let outcome = match captured {
            Ok(text) if text.contains(row["marker"].as_str().unwrap()) => "complete",
            Err(reason) if reason == "cancelled" => "cancelled",
            Err(reason) if reason.contains("output limit exceeded") => "output-limit",
            _ => "invalid",
        };
        assert_eq!(outcome, row["expected"].as_str().unwrap());
    }
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn prepared_receipts_enforce_the_shared_byte_limit() {
    let contract: Value = serde_json::from_str(include_str!("receipt-read-limit.json")).unwrap();
    let maximum = POLICY["receiptMaximumBytes"].as_u64().unwrap() as usize;
    let base = sandbox("receipt-limit");
    let (source, subject, tools) = archive(&base, None);
    let port = Fake { source, reported: "tool 1.2.3".into(), offline: false, calls: RefCell::default() };
    let binaries = prepare(&subject, &tools, &port, &|| false).unwrap();
    let path = subject.directory.join(".toolchain.json");
    let saved = std::fs::read_to_string(&path).unwrap();
    for row in contract.as_array().unwrap() {
        let bytes = maximum + row["overLimit"].as_u64().unwrap() as usize;
        assert!(bytes >= saved.len());
        std::fs::write(&path, format!("{saved}{}", " ".repeat(bytes - saved.len()))).unwrap();
        let observed = prepared(&subject, &tools, Some("en"), &|| false).map(|path| {
            assert_eq!(path, binaries);
            "accepted"
        }).unwrap_or_else(|error| error.key);
        assert_eq!(observed, row["expected"].as_str().unwrap(), "{row}");
    }
    std::fs::remove_dir_all(base).unwrap();
}
