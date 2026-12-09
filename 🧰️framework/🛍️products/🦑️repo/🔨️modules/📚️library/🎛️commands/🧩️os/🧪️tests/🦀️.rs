//! 🧪️ Language-agnostic fixtures whose expectations were produced by the retired TypeScript implementation.

use super::arguments::{has_flag, validate, watch_bundle, with_policy};
use super::gate::{admit, build_runner, ingress_arguments, runner_artifact, CargoCall, CargoGate, Outcome};
use super::watch::{forward_frames, studio_event};
use super::{run_os, run_semio, Context, Text, WatcherLocator};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

fn words(value: &Value) -> Vec<String> { value.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect() }
fn fixture(source: &str) -> Vec<Value> { serde_json::from_str(source).unwrap() }

#[test]
fn argument_laws_match_the_oracle() {
    for row in fixture(include_str!("../🧫️fixtures/🧭️argument-laws.json")) {
        let args = words(&row["args"]);
        assert_eq!(has_flag(&args, "--watch"), row["watch"], "{args:?}");
        assert_eq!(has_flag(&args, "--host-driver-policy"), row["policyFlag"], "{args:?}");
        assert_eq!(validate(&args).is_ok(), row["valid"], "{args:?}");
        let root = Path::new("/work/root");
        match row["bundle"].as_str() {
            Some(bundle) => assert_eq!(watch_bundle(&args, root).unwrap(), root.join(bundle), "{args:?}"),
            None => assert!(watch_bundle(&args, root).is_err(), "{args:?}"),
        }
    }
}

#[test]
fn host_policy_is_appended_only_when_absent() {
    for row in fixture(include_str!("../🧫️fixtures/🧭️policy-append.json")) {
        let args = words(&row["args"]);
        let expected: Vec<String> = if row["append"] == true { args.iter().cloned().chain(["--host-driver-policy".to_owned(), "policy.json".to_owned()]).collect() } else { args.clone() };
        assert_eq!(with_policy(&args, "policy.json"), expected);
    }
}

#[test]
fn watch_frames_produce_the_oracle_events() {
    let rows = fixture(include_str!("../🧫️fixtures/👁️watch-frames.json"));
    for row in &rows { assert_eq!(studio_event(&row["frame"]).unwrap().unwrap_or(Value::Null), row["event"]); }
    let large = json!({"v":1,"t":"batch","c":(0..300).map(|_| json!(["m", 0, "x".repeat(4096)])).collect::<Vec<_>>()});
    assert_eq!(studio_event(&large).unwrap(), Some(json!({"version":1,"overflow":true,"paths":[]})));
    assert!(studio_event(&json!({"v":1,"t":"bye"})).is_err());
    let frames: String = rows.iter().map(|row| format!("{}\n", row["frame"])).collect();
    let mut written = Vec::new();
    forward_frames(frames.as_bytes(), || Ok::<_, Text>(&mut written)).unwrap();
    let lines: Vec<Value> = String::from_utf8(written).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let expected: Vec<Value> = std::iter::once(json!({"version":1,"ready":true})).chain(rows[1..].iter().map(|row| row["event"].clone())).collect();
    assert_eq!(lines, expected);
}

#[test]
fn malformed_streams_are_refused() {
    for stream in ["{\"v\":1,\"t\":\"batch\",\"c\":[]}\n", "{\"v\":1,\"t\":\"ready\"}\n{\"v\":1,\"t\":\"ready\"}\n", "not json\n", "{", ""] {
        assert!(forward_frames(stream.as_bytes(), || Ok::<_, Text>(Vec::new())).is_err(), "{stream}");
    }
}

#[test]
fn only_the_exact_runner_executable_is_selected() {
    let rows = fixture(include_str!("../🧫️fixtures/🏗️runner-artifacts.json"));
    let native = std::env::current_dir().unwrap().join("semio-os-run");
    let mut first = rows[0].clone();
    first["executable"] = json!(native.to_string_lossy());
    assert_eq!(runner_artifact(&first), native.to_str());
    for row in &rows[1..] { assert_eq!(runner_artifact(row), None); }
}

#[test]
fn ingress_requests_follow_the_cargo_contract() {
    let run: Vec<String> = ["run", "-p", "semio-os-run", "--", "a.studio"].map(str::to_owned).to_vec();
    assert_eq!(ingress_arguments("prototype", &run)[..4], ["cargo", "--store=shared", "--configuration=prototype", "--"]);
    assert!(admit("prototype", &run).is_ok());
    assert!(admit("release", &run).is_ok());
    assert!(admit("prototype", &["publish".to_owned()]).is_err());
    assert!(admit("prototype", &[]).is_err());
}

struct Recording { calls: Mutex<Vec<(Vec<String>, bool)>>, code: i32, stdout: String }

impl CargoGate for Recording {
    fn run(&self, call: &CargoCall, _: &dyn Fn() -> bool) -> Result<Outcome, Text> {
        self.calls.lock().unwrap().push((call.arguments.clone(), call.capture));
        Ok(Outcome { code: self.code, stdout: self.stdout.clone().into_bytes() })
    }
}

struct Absent;
impl WatcherLocator for Absent { fn locate(&self) -> Result<PathBuf, Text> { Err(Text::new("absent", "fehlt")) } }

fn context<'a>(cancelled: &'a dyn Fn() -> bool) -> Context<'a> { Context { root: Path::new("/work/root"), language: Some("en"), cancelled } }
fn arguments(values: &[&str]) -> Vec<String> { values.iter().map(|word| (*word).to_owned()).collect() }

#[test]
fn os_run_goes_through_the_gate_with_the_authored_policy() {
    let never = || false;
    let gate = Recording { calls: Mutex::new(Vec::new()), code: 0, stdout: String::new() };
    assert_eq!(run_os(&context(&never), &gate, &Absent, &arguments(&["run", "scene.studio", "--dry"])), 0);
    let calls = gate.calls.lock().unwrap();
    assert_eq!(calls[0].0[..4], ["run", "-p", "semio-os-run", "--"]);
    assert!(calls[0].0.iter().any(|word| word.ends_with("host-driver-policy.json")));
    let failing = Recording { calls: Mutex::new(Vec::new()), code: 3, stdout: String::new() };
    assert_eq!(run_os(&context(&never), &failing, &Absent, &arguments(&["run", "scene.studio"])), 1);
    assert_eq!(run_os(&context(&never), &gate, &Absent, &arguments(&["stop"])), 1);
    assert_eq!(run_os(&context(&never), &gate, &Absent, &arguments(&["run", "--bogus"])), 1);
    assert_eq!(gate.calls.lock().unwrap().len(), 1);
}

#[test]
fn semio_forwards_its_segments_and_refuses_none() {
    let never = || false;
    let gate = Recording { calls: Mutex::new(Vec::new()), code: 0, stdout: String::new() };
    assert_eq!(run_semio(&context(&never), &gate, &[]), 1);
    assert_eq!(run_semio(&context(&never), &gate, &arguments(&["inspect", "a.semio"])), 0);
    let calls = gate.calls.lock().unwrap();
    assert_eq!(calls[0].0[..8], ["run", "-p", "semio-os-kernel", "--features", "native-bin", "--bin", "semio", "--"]);
    assert_eq!(calls[0].0[8..], ["inspect", "a.semio"]);
}

#[test]
fn watch_builds_the_runner_first_and_needs_an_installed_watcher() {
    let never = || false;
    let native = std::env::current_dir().unwrap().join("semio-os-run");
    let message = json!({"reason":"compiler-artifact","target":{"name":"semio-os-run","kind":["bin"]},"executable":native.to_string_lossy()});
    let gate = Recording { calls: Mutex::new(Vec::new()), code: 0, stdout: format!("{message}\nnot json\n") };
    assert_eq!(build_runner(&gate, Path::new("/work/root"), &[], &never).unwrap(), native);
    assert_eq!(run_os(&context(&never), &gate, &Absent, &arguments(&["run", "scene.studio", "--watch"])), 1);
    let calls = gate.calls.lock().unwrap();
    assert!(calls.iter().all(|(call, capture)| *capture && call.contains(&"--message-format=json".to_owned())));
    let empty = Recording { calls: Mutex::new(Vec::new()), code: 0, stdout: String::new() };
    assert!(build_runner(&empty, Path::new("/work/root"), &[], &never).is_err());
}
