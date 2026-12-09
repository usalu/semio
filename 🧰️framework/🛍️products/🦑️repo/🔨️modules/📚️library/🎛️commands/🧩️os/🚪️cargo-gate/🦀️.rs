//! ⛽️ The cargo ingress behind a tool-independent interface: every cargo run is validated by the repository's cargo request
//! contract and then travels through `repo cargo`, never through a raw cargo.

use crate::Text;
use semio_framework_repo_cargo_request::{diagnostic, read_request};
use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

/// 📨 One cargo invocation: arguments after `cargo`, extra environment and where it runs.
pub struct CargoCall {
    pub arguments: Vec<String>,
    pub environment: Vec<(String, String)>,
    pub directory: PathBuf,
    pub capture: bool,
}

/// 🏁 The exit code and the captured standard output (empty unless captured).
pub struct Outcome {
    pub code: i32,
    pub stdout: Vec<u8>,
}

/// 🔌 Runs cargo requests; implementations own admission, leases and cancellation.
pub trait CargoGate {
    fn run(&self, call: &CargoCall, cancelled: &dyn Fn() -> bool) -> Result<Outcome, Text>;
}

/// 🚪 The ingress words before the cargo arguments.
pub fn ingress_arguments(configuration: &str, cargo: &[String]) -> Vec<String> {
    ["cargo".to_owned(), "--store=shared".to_owned(), format!("--configuration={configuration}"), "--".to_owned()]
        .into_iter().chain(cargo.iter().cloned()).collect()
}

/// 🛂 Validates a request with the shared cargo contract.
pub fn admit(configuration: &str, cargo: &[String]) -> Result<(), Text> {
    let ingress = ingress_arguments(configuration, cargo);
    let words: Vec<&str> = ingress[1..].iter().map(String::as_str).collect();
    read_request(&words, Some(configuration)).map(|_| ()).map_err(|refusal| Text::new(diagnostic(&refusal, "en"), diagnostic(&refusal, "de")))
}

/// 🚀 The repository gate: admits in process, then runs this very executable as `repo cargo`.
pub struct RepoCargoGate {
    pub executable: PathBuf,
    pub configuration: String,
}

impl CargoGate for RepoCargoGate {
    fn run(&self, call: &CargoCall, cancelled: &dyn Fn() -> bool) -> Result<Outcome, Text> {
        admit(&self.configuration, &call.arguments)?;
        let mut command = Command::new(&self.executable);
        command.args(ingress_arguments(&self.configuration, &call.arguments)).current_dir(&call.directory).envs(call.environment.iter().cloned());
        command.stdout(if call.capture { Stdio::piped() } else { Stdio::inherit() });
        let failure = |error: std::io::Error| Text::new(format!("Cannot start repo cargo: {error}"), format!("repo cargo konnte nicht gestartet werden: {error}"));
        let mut child = command.spawn().map_err(failure)?;
        let reader = child.stdout.take().map(|mut pipe| std::thread::spawn(move || { let mut bytes = Vec::new(); let _ = pipe.read_to_end(&mut bytes); bytes }));
        let code = loop {
            if let Some(status) = child.try_wait().map_err(failure)? { break status.code().unwrap_or(1); }
            if cancelled() { let _ = child.kill(); let _ = child.wait(); break 130; }
            std::thread::sleep(Duration::from_millis(25));
        };
        Ok(Outcome { code, stdout: reader.and_then(|handle| handle.join().ok()).unwrap_or_default() })
    }
}

/// 🧾️ Reads the exact runner executable from one Cargo compiler-artifact message.
pub fn runner_artifact(message: &Value) -> Option<&str> {
    let target = &message["target"];
    let executable = message["executable"].as_str()?;
    (message["reason"] == "compiler-artifact" && target["name"] == "semio-os-run"
        && target["kind"].as_array().is_some_and(|kinds| kinds.iter().any(|kind| kind == "bin"))
        && Path::new(executable).is_absolute()).then_some(executable)
}

/// 🏗️ Builds the runner through the gate and returns its single executable.
pub fn build_runner(gate: &dyn CargoGate, directory: &Path, environment: &[(String, String)], cancelled: &dyn Fn() -> bool) -> Result<PathBuf, Text> {
    let arguments = ["build", "-p", "semio-os-run", "--bin", "semio-os-run", "--message-format=json"].map(str::to_owned).to_vec();
    let outcome = gate.run(&CargoCall { arguments, environment: environment.to_vec(), directory: directory.to_path_buf(), capture: true }, cancelled)?;
    let mut selected = std::collections::BTreeSet::new();
    for line in outcome.stdout.split(|byte| *byte == b'\n').filter(|line| !line.is_empty()) {
        if line.len() > 8 << 20 { return Err(Text::new("Cargo compiler message exceeds its bound", "Cargo-Compilermeldung überschreitet ihre Grenze")); }
        let Ok(message) = serde_json::from_slice::<Value>(line) else { eprintln!("{}", String::from_utf8_lossy(line)); continue; };
        if let Some(executable) = runner_artifact(&message) { selected.insert(executable.to_owned()); }
        if message["reason"] == "compiler-message" { if let Some(rendered) = message["message"]["rendered"].as_str() { eprint!("{rendered}"); } }
    }
    if outcome.code != 0 { return Err(Text::new("OS runner build failed", "Build des OS-Runners fehlgeschlagen")); }
    if selected.len() != 1 { return Err(Text::new("Expected exactly one OS runner executable", "Genau eine OS-Runner-Programmdatei erwartet")); }
    Ok(PathBuf::from(selected.into_iter().next().unwrap_or_default()))
}
