//! 🏃️ The component pass: runs one Cargo pass of a plan through a launcher port, reads its artifact messages, retries an attempt the host warden cancelled and reports the component each package produced. Admission, capacity and the warden stay the launcher's own: in production the launcher is the `repo cargo` session.
//! @see ../🧾️messages/🦀️.rs

use crate::messages::{component_artifact, pass_args};
use crate::storage::{storage_gate, Run};
use crate::warden::{cargo_warden_cancels, CancelRecord};
use crate::{Json, Refusal, Stop, Text};
use semio_repo_build_profile as profile;
use semio_plugin_build_driver_stages::plan::component_pass::{Built, ComponentPass};
use semio_plugin_build_driver_stages::plan::pass_plan::Pass;
use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// 🏁️ How one Cargo attempt ended: its status (`-1` when killed by a signal), the signal, its pid and the tail of its diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exit { pub status: i64, pub signal: Option<String>, pub pid: u64, pub diagnostics: String }

/// 🚀️ Runs Cargo with the arguments of a pass, hands every line of its standard output to `line` as it arrives and kills it once `cancelled` answers true.
pub trait CargoLauncher {
    fn launch(&self, arguments: &[String], directory: &str, line: &mut dyn FnMut(&str), cancelled: &dyn Fn() -> bool) -> Result<Exit, Stop>;
    /// 🎚️ The build configuration whose cargo profile the launcher itself selects (`repo cargo --configuration=`), `None` when the arguments must carry `--profile`.
    fn configuration(&self) -> Option<&str> { None }
}

/// 🌡️ What the pass reads of the host: the clock, the cancel records the warden wrote, the free bytes of the write mounts and the passes that still have to write.
pub trait Host {
    fn now_ms(&self) -> i64;
    fn cancels(&self) -> Vec<CancelRecord>;
    fn headroom_bytes(&self) -> f64;
    fn running(&self) -> Vec<Run>;
}

/// 🎚️ The limits of a pass: the storage reserve and prediction, the attempts a warden cancellation may be retried, the directories its components and compiler state land in and the workspace root its manifest is owned relative to.
#[derive(Debug, Clone, PartialEq)]
pub struct Limits { pub reserve_bytes: f64, pub predicted_bytes: f64, pub attempts: u32, pub target_directory: String, pub build_directory: String, pub workspace_root: String }

/// 🏭️ The generated sources a pass reads, regenerated before Cargo runs.
pub trait Sources {
    fn prepare(&self, pass: &Pass, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&Text)) -> Result<(), Stop>;
}

/// 🏭️ The production sources: the native generated-source runner of the repo cargo ingress, scoped to the packages of the pass; the script provider designation is authored by that runner from the repository declaration.
pub struct GeneratedSources { pub workspace_root: String, pub runtime: String, pub records: Option<String>, pub environment: Vec<(String, String)> }

impl Sources for GeneratedSources {
    fn prepare(&self, pass: &Pass, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&Text)) -> Result<(), Stop> {
        use semio_framework_repo_cargo_generated_sources as generated;
        let runner = generated::ProcessRunner { cancelled };
        let scope = generated::Scope::Packages { names: pass.packages.iter().map(|row| row.name.clone()).collect(), tests: false };
        let explain = |reason: &generated::Failure| progress(&Text::new(reason.en.clone(), reason.de.clone()));
        let refused = |failure: generated::Failure| if cancelled() { Stop::Cancelled } else { Stop::Refused(Refusal::plain(failure.en, failure.de)) };
        generated::prepare(std::path::Path::new(&self.workspace_root), std::path::Path::new(&pass.manifest), &self.environment, Some(std::path::Path::new(&self.runtime)), None, &scope, self.records.as_deref().map(std::path::Path::new), &runner, cancelled, &explain).map(|_| ()).map_err(refused)
    }
}

/// 🏃️ One Cargo pass over a launcher and a host; `sources`, when given, regenerates the generated sources of the pass first.
pub struct CargoPass<'a> { pub launcher: &'a dyn CargoLauncher, pub host: &'a dyn Host, pub limits: Limits, pub sources: Option<&'a dyn Sources> }

fn mebibytes(bytes: f64) -> i64 { (bytes / 1_048_576.0).round() as i64 }

impl CargoPass<'_> {
    fn arguments(&self, pass: &Pass) -> Result<Vec<String>, Stop> {
        let refused = |error: String| Stop::Refused(Refusal::plain(format!("Cargo pass {} has no profile policy: {error}", pass.id), format!("Der Cargo-Durchlauf {} hat keine Profilrichtlinie: {error}", pass.id)));
        let owner = pass.manifest.strip_prefix(&format!("{}/", self.limits.workspace_root.trim_end_matches('/'))).unwrap_or(&pass.manifest);
        let request = profile::Request::new(&pass.profile, &pass.target, "artifact", "build").with_compositions(pass.packages.iter().map(|row| row.name.as_str()));
        let compute = semio_framework_repo_cargo_request::package_manifest::compute_packages(std::path::Path::new(&self.limits.workspace_root), owner);
        let rendered = profile::render(&request, owner, profile::Kind::Repository, &compute).map_err(refused)?;
        let mut args = pass_args(pass);
        let Some(configuration) = self.launcher.configuration() else { return profile::invocation_arguments(&args, &pass.profile, &rendered.selectors, None, &self.limits.build_directory).map_err(refused) };
        if configuration != pass.profile { return Err(refused(format!("the launcher builds the {configuration} configuration, the pass the {} one", pass.profile))); }
        if let Some(at) = args.iter().position(|row| row == "--profile") { args.drain(at..at + 2); }
        if self.limits.build_directory.is_empty() { return Ok(args); }
        profile::configuration_arguments(&args, None, &self.limits.build_directory).map_err(refused)
    }
}

impl ComponentPass for CargoPass<'_> {
    fn run(&self, pass: &Pass, progress: &dyn Fn(&Text), cancelled: &dyn Fn() -> bool) -> Result<Vec<Built>, Stop> {
        let running = self.host.running();
        let gate = storage_gate(self.host.headroom_bytes(), self.limits.reserve_bytes, self.limits.predicted_bytes, &running);
        if !gate.admitted {
            let (needed, free, charged) = (mebibytes(gate.needed_bytes), mebibytes(gate.free_bytes), mebibytes(gate.charged_bytes));
            return Err(Refusal::plain(format!("Native build storage refused: {} needs {needed} MiB, {free} MiB remain after {charged} MiB charged to {} running pass(es)", pass.id, running.len()), format!("Native-Build-Speicher abgelehnt: {} braucht {needed} MiB, {free} MiB bleiben nach {charged} MiB, die {} laufenden Durchläufen berechnet sind", pass.id, running.len())).into());
        }
        if let Some(sources) = self.sources { sources.prepare(pass, cancelled, progress)?; }
        let arguments = self.arguments(pass)?;
        let directory = semio_plugin_describe_emitter::path::resolve(&format!("{}/..", pass.manifest));
        for attempt in 1..=self.limits.attempts.max(1) {
            if cancelled() { return Err(Stop::Cancelled); }
            progress(&Text::new(format!("Cargo pass {} attempt {attempt}", pass.id), format!("Cargo-Durchlauf {} Versuch {attempt}", pass.id)));
            let started = self.host.now_ms();
            let mut found: Vec<(String, String)> = Vec::new();
            let exit = self.launcher.launch(&arguments, &directory, &mut |line| {
                let Some(message) = line.starts_with('{').then(|| Json::parse(line)).flatten() else { return };
                if let Some((row, wasm)) = component_artifact(&message, pass, &self.limits.target_directory) {
                    progress(&Text::new(format!("Linked {}", row.name), format!("{} gelinkt", row.name)));
                    found.push((row.name.clone(), wasm));
                }
            }, cancelled)?;
            if exit.status == 0 {
                return pass.packages.iter().map(|row| found.iter().rev().find(|(name, _)| *name == row.name).map(|(name, wasm)| Built { package: name.clone(), component: wasm.clone() })
                    .ok_or_else(|| Stop::Refused(Refusal::plain(format!("Cargo pass {} produced no component for {}", pass.id, row.name), format!("Der Cargo-Durchlauf {} erzeugte keine Komponente für {}", pass.id, row.name))))).collect();
            }
            let owned = cargo_warden_cancels(exit.pid, started, exit.status, cancelled(), &self.host.cancels());
            if !owned.is_empty() && attempt < self.limits.attempts {
                progress(&Text::new(format!("The host warden cancelled Cargo for pass {}; entering it again", pass.id), format!("Der Host-Warden hat Cargo für den Durchlauf {} abgebrochen; er wird erneut gestartet", pass.id)));
                continue;
            }
            let how = exit.signal.as_ref().map_or_else(|| format!("status {}", exit.status), |signal| format!("signal {signal}"));
            return Err(Refusal::plain(format!("Cargo pass {} failed with {how}{}{}", pass.id, if owned.is_empty() { "" } else { " after the host warden cancelled it" }, if exit.diagnostics.is_empty() { String::new() } else { format!("\n{}", exit.diagnostics) }),
                format!("Der Cargo-Durchlauf {} schlug mit {how} fehl{}{}", pass.id, if owned.is_empty() { "" } else { ", nachdem der Host-Warden ihn abgebrochen hatte" }, if exit.diagnostics.is_empty() { String::new() } else { format!("\n{}", exit.diagnostics) })).into());
        }
        Err(Stop::Cancelled)
    }
}

/// 🚀️ Launches Cargo through the `repo cargo` session, so its admission, capacity grant and warden govern every pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoCargoLauncher { pub program: String, pub prefix: Vec<String>, pub environment: Vec<(String, String)> }

impl RepoCargoLauncher {
    pub fn session(program: &str, store: &str, configuration: &str) -> Self {
        Self { program: program.to_owned(), prefix: vec!["cargo".into(), format!("--store={store}"), format!("--configuration={configuration}"), "--".into()], environment: Vec::new() }
    }
}

impl CargoLauncher for RepoCargoLauncher {
    fn configuration(&self) -> Option<&str> { self.prefix.iter().find_map(|row| row.strip_prefix("--configuration=")) }
    fn launch(&self, arguments: &[String], directory: &str, line: &mut dyn FnMut(&str), cancelled: &dyn Fn() -> bool) -> Result<Exit, Stop> {
        let failed = |error: std::io::Error| Stop::Refused(Refusal::plain(format!("Cargo could not be started: {error}"), format!("Cargo konnte nicht gestartet werden: {error}")));
        let mut child = Command::new(&self.program).args(&self.prefix).args(arguments).current_dir(directory).envs(self.environment.iter().cloned()).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(failed)?;
        let pid = u64::from(child.id());
        let (sender, receiver) = mpsc::channel::<String>();
        let stdout = child.stdout.take().map(|pipe| std::thread::spawn(move || { for row in BufReader::new(pipe).lines().map_while(Result::ok) { if sender.send(row).is_err() { break; } } }));
        let diagnostics = child.stderr.take().map(|mut pipe| std::thread::spawn(move || { let mut text = String::new(); let _ = pipe.read_to_string(&mut text); text }));
        loop {
            match receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(row) => line(&row),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
            if cancelled() { let _ = child.kill(); let _ = child.wait(); return Err(Stop::Cancelled); }
        }
        let status = child.wait().map_err(failed)?;
        if let Some(thread) = stdout { let _ = thread.join(); }
        let text = diagnostics.and_then(|thread| thread.join().ok()).unwrap_or_default();
        let tail: Vec<&str> = text.lines().rev().take(40).collect();
        #[cfg(unix)]
        let signal = std::os::unix::process::ExitStatusExt::signal(&status).map(|number| match number { 9 => "SIGKILL".to_owned(), 15 => "SIGTERM".to_owned(), other => format!("SIG{other}") });
        #[cfg(not(unix))]
        let signal = None;
        Ok(Exit { status: i64::from(status.code().unwrap_or(-1)), signal, pid, diagnostics: tail.into_iter().rev().collect::<Vec<_>>().join("\n") })
    }
}
