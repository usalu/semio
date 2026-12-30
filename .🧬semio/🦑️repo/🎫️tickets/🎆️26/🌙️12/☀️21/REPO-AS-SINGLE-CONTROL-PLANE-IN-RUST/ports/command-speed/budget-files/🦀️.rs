//! ⏱️ What starting a `repo` command may cost, per command class: the shared cases in `🔣️.json` set the limits and `🔬️trace.c`, preloaded by the operating system's loader, counts. The program reports nothing about itself. On Windows no loader preloads, so only answers and time are judged there.

use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const PRELOAD: &str = if cfg!(target_os = "macos") { "DYLD_INSERT_LIBRARIES" } else { "LD_PRELOAD" };
const CONTROL: &str = "SEMIO_BUDGET_CONTROL";

fn cases() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("start-up budget cases")
}

fn texts(value: &Value) -> impl Iterator<Item = &str> {
    value.as_array().into_iter().flatten().map(|item| item.as_str().expect("case text"))
}

fn write(path: &Path, content: &[u8]) {
    std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    std::fs::write(path, content).expect("file");
}

/// 🏖️ A directory of this run alone, removed when the test ends.
struct Sandbox(PathBuf);

impl Sandbox {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("semio-start-budget-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("sandbox");
        Self(std::fs::canonicalize(path).expect("sandbox path"))
    }

    fn tracer(&self) -> Option<PathBuf> {
        if cfg!(windows) { return None; }
        let (source, library) = (self.0.join("trace.c"), self.0.join("trace.so"));
        write(&source, include_bytes!("🔬️trace.c"));
        let mut command = Command::new("cc");
        command.args(["-shared", "-fPIC", "-O2", "-o"]).arg(&library).arg(&source);
        if cfg!(target_os = "linux") { command.arg("-ldl"); }
        assert!(command.status().expect("the C compiler that links Rust").success(), "the tracer does not compile");
        Some(library)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// 🧾️ The traced lines of the process `pid`: kind and absolute subject.
fn traced(log: &Path, pid: u32, directory: &Path) -> Vec<(String, PathBuf)> {
    std::fs::read_to_string(log).unwrap_or_default().lines().filter_map(|line| {
        let mut fields = line.splitn(3, '\t');
        let (kind, process, subject) = (fields.next()?, fields.next()?, fields.next()?);
        (process.parse() == Ok(pid)).then(|| {
            let subject = if matches!(kind, "open" | "stat") { directory.join(subject) } else { PathBuf::from(subject) };
            (kind.to_owned(), subject)
        })
    }).collect()
}

fn checkout(sandbox: &Path, cases: &Value) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|root| root.join("MODULE.bazel").is_file()).expect("repository root");
    let root = sandbox.join("checkout");
    for path in texts(&cases["copied"]) {
        write(&root.join(path), &std::fs::read(source.join(path)).expect(path));
    }
    for (path, content) in cases["files"].as_object().expect("files") {
        write(&root.join(path), content.as_str().expect("content").as_bytes());
    }
    for folder in 0..cases["decoy"]["folders"].as_u64().expect("folders") {
        for file in 0..cases["decoy"]["files"].as_u64().expect("files") {
            write(&root.join(format!("decoy/{folder}/{file}.rs")), b"//\n");
        }
    }
    write(&root.join(".cache/f/machine.json"), json!({"originId": "g1-start-budget", "storeRoot": sandbox.join("store")}).to_string().as_bytes());
    let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_millis() as u64;
    write(&sandbox.join("fleet/ensure.json"), json!({"version": 1, "atMs": now}).to_string().as_bytes());
    root
}

fn start(sandbox: &Path, root: &Path, cases: &Value, row: &Value, tracer: Option<&Path>) -> (Output, Duration, u32) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_repo"));
    command.args(texts(&row["arguments"])).current_dir(root).env_clear();
    for name in ["PATH", "SystemRoot", "TEMP", "TMPDIR"] {
        if let Some(value) = std::env::var_os(name) { command.env(name, value); }
    }
    for (name, value) in cases["environment"].as_object().expect("environment") {
        command.env(name, value.as_str().expect("value"));
    }
    command.env("SEMIO_WORKSPACE_ROOT", root).env("HOME", sandbox.join("home")).env("USERPROFILE", sandbox.join("home"))
        .env("SEMIO_FLEET_MESH_DIR", sandbox.join("fleet/mesh")).env("SEMIO_HOST_CAPACITY_DIRECTORY", sandbox.join("capacity"))
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(tracer) = tracer {
        command.env(PRELOAD, tracer).env("SEMIO_TRACE_FILE", sandbox.join("trace.log"));
    }
    let started = Instant::now();
    let child = command.spawn().expect("start");
    let pid = child.id();
    let output = child.wait_with_output().expect("answer");
    (output, started.elapsed(), pid)
}

/// 🔢️ The counts of one start, and the decoy paths it reached.
fn counts(sandbox: &Path, root: &Path, lines: &[(String, PathBuf)]) -> (Value, usize) {
    let (store, decoy) = (sandbox.join("store"), root.join("decoy"));
    let paths = |wanted: &dyn Fn(&Path) -> bool| lines.iter().filter(|(kind, path)| matches!(kind.as_str(), "open" | "stat") && wanted(path)).map(|(_, path)| path).collect::<BTreeSet<_>>().len();
    let counts = json!({
        "opened": lines.iter().filter(|(kind, path)| kind == "open" && path.starts_with(sandbox) && !path.starts_with(&store)).count(),
        "touched": paths(&|path| path.starts_with(sandbox) && !path.starts_with(&store)),
        "processes": lines.iter().filter(|(kind, _)| kind == "spawn").count(),
        "connections": lines.iter().filter(|(kind, _)| kind == "connect").count(),
        "store": paths(&|path| path.starts_with(&store)),
    });
    (counts, paths(&|path| path.starts_with(&decoy)))
}

#[test]
fn every_command_class_starts_within_its_budget() {
    let cases = cases();
    let sandbox = Sandbox::new("rows");
    let tracer = sandbox.tracer();
    let root = checkout(&sandbox.0, &cases);
    let mut over = Vec::new();
    for row in cases["rows"].as_array().expect("rows") {
        let id = row["id"].as_str().expect("row id");
        let limit = &cases["classes"][row["class"].as_str().expect("class")];
        let mut best = Duration::MAX;
        for _ in 0..cases["runs"].as_u64().expect("runs") {
            let (output, took, _) = start(&sandbox.0, &root, &cases, row, None);
            let said = String::from_utf8_lossy(&output.stderr);
            if row["answers"] == true {
                assert!(output.status.success(), "{id} did not answer: {said}");
                assert!(row["class"] != "without-tree" || !output.stdout.is_empty(), "{id} printed nothing: {said}");
            } else {
                assert!(!output.status.success() && said.contains("graph"), "{id} did not refuse to answer without a sealed graph: {said}");
            }
            best = best.min(took);
        }
        if best.as_millis() > u128::from(limit["milliseconds"].as_u64().expect("milliseconds")) {
            over.push(format!("{id}: {} ms", best.as_millis()));
        }
        let Some(tracer) = &tracer else { continue };
        let _ = std::fs::remove_file(sandbox.0.join("trace.log"));
        let (_, _, pid) = start(&sandbox.0, &root, &cases, row, Some(tracer));
        let lines = traced(&sandbox.0.join("trace.log"), pid, &root);
        assert!(lines.iter().any(|(kind, _)| kind == "open"), "{id}: the tracer saw nothing");
        let (counted, decoy) = counts(&sandbox.0, &root, &lines);
        for name in ["opened", "touched", "processes", "connections", "store"] {
            if counted[name].as_u64() > limit[name].as_u64() {
                over.push(format!("{id}: {name} {} > {}", counted[name], limit[name]));
            }
        }
        if decoy > 0 {
            over.push(format!("{id}: reached {decoy} paths of the tree it must not walk"));
        }
        for (_, program) in lines.iter().filter(|(kind, _)| kind == "spawn") {
            if !texts(&cases["programs"]).any(|name| program.file_name().is_some_and(|found| found == name)) {
                over.push(format!("{id}: started {}", program.display()));
            }
        }
    }
    assert!(over.is_empty(), "start-up budget exceeded:\n{}", over.join("\n"));
}

/// 🎛️ The subject of the tracer's own check: one known call of every kind.
#[test]
#[ignore = "run by the_tracer_counts_what_a_process_does"]
fn control_subject() {
    let Some(directory) = std::env::var_os(CONTROL).map(PathBuf::from) else { return };
    std::fs::File::open(directory.join("opened")).expect("open");
    std::fs::metadata(directory.join("statted")).expect("stat");
    std::net::TcpStream::connect(std::env::var("SEMIO_BUDGET_ADDRESS").expect("address")).expect("connect");
    Command::new(std::env::current_exe().expect("test binary")).arg("--list").output().expect("start");
}

#[cfg(unix)]
#[test]
fn the_tracer_counts_what_a_process_does() {
    let sandbox = Sandbox::new("control");
    let tracer = sandbox.tracer().expect("tracer");
    for name in ["opened", "statted"] { write(&sandbox.0.join(name), b""); }
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener");
    let child = Command::new(std::env::current_exe().expect("test binary"))
        .args(["control_subject", "--exact", "--ignored"])
        .env(CONTROL, &sandbox.0).env("SEMIO_BUDGET_ADDRESS", listener.local_addr().expect("address").to_string())
        .env(PRELOAD, tracer).env("SEMIO_TRACE_FILE", sandbox.0.join("trace.log"))
        .stdout(Stdio::null()).spawn().expect("subject");
    let pid = child.id();
    assert!(child.wait_with_output().expect("subject").status.success());
    let lines = traced(&sandbox.0.join("trace.log"), pid, &sandbox.0);
    let seen = |kind: &str, path: Option<PathBuf>| lines.iter().filter(|(found, subject)| found == kind && path.as_ref().is_none_or(|path| subject == path)).count();
    assert_eq!(seen("open", Some(sandbox.0.join("opened"))), 1);
    assert!(seen("stat", Some(sandbox.0.join("statted"))) >= 1);
    assert_eq!(seen("connect", None), 1);
    assert_eq!(seen("spawn", None), 1);
}
