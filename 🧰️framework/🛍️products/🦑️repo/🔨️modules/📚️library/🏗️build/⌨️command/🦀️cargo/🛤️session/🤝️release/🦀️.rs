//! 🧊 Runs one retained release check and build under the same paid Cargo command scope.

use super::{capture, Launch, OwnedRounds};
use crate::repo_cli::{capacity_observation, tools, version};
use semio_framework_capacity_run_request::cargo::{AttemptObservation, CargoChild, Environment, Session};
use semio_framework_repo_cargo_request as request;
use std::{cell::RefCell, io, path::Path, process::Command};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Check, Build }

fn phases(checkpoint: &mut dyn FnMut() -> Result<(), i32>, run: &mut dyn FnMut(Phase) -> Result<(), i32>) -> Result<(), i32> {
    checkpoint()?;
    run(Phase::Check)?;
    checkpoint()?;
    run(Phase::Build)?;
    checkpoint()
}

/// 📦 Runs the two owned compiler children, returning only after the native booking settles.
pub(in super::super) fn run(
    launch: &mut Launch, root: &Path, source: &OwnedRounds, build_words: &[String], destination: &Path,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<(), i32> {
    let source_root = source.source().root();
    let check_words = request::transaction_check(build_words).ok_or(2)?;
    super::hooks::install_incremental(Some("build"));
    let check = tools::prepare_owned_cargo(root, source_root).ok_or(2)?;
    let build = tools::prepare_owned_cargo(root, source_root).ok_or(2)?;
    if check.get_program() != build.get_program() || !check.get_args().eq(build.get_args())
        || !check.get_envs().eq(build.get_envs()) || check.get_current_dir() != build.get_current_dir() {
        return Err(2);
    }
    let environment = |name: &str| std::env::var(name).ok();
    let registry = version::native_registry(root).ok_or(2)?;
    let protocol = version::language_protocol(root, &registry).map_err(|_| 2)?;
    let language = version::language(&protocol, registry["languages"].as_array().ok_or(2)?, &[], &environment, version::system_languages).map_err(|_| 2)?;
    let admission = capacity_observation::tool_admission(root, "cargo", "build", language, Some(build_words), false).ok_or(2)?;
    admission.run_scoped_with_cancellation::<()>(check, cancelled, |check, scope| {
        let mut checkpoint = || -> Result<(), i32> {
            scope.reserved_megabytes().map_err(|error| error.stopped_status().unwrap_or(2))?;
            source.source().recheck(cancelled).map_err(|error| {
                eprintln!("{}", request::message("retainedSource", &[("detail", error.to_string())]));
                if cancelled() { 130 } else { 2 }
            })
        };
        let mut commands = [Some(check), Some(build)];
        let mut paid = None;
        let mut run_phase = |phase: Phase| -> Result<(), i32> {
            eprintln!("{}", request::message(match phase { Phase::Check => "releaseChecking", Phase::Build => "releaseBuilding" }, &[]));
            let (index, arguments) = match phase {
                Phase::Check => (0, check_words.clone()),
                Phase::Build => (1, launch.arm_release_observer(build_words, destination)?),
            };
            let command: Command = commands[index].take().ok_or(2)?;
            let child = CargoChild::new(&arguments, &[]);
            let observer = RefCell::new(None::<Box<dyn AttemptObservation>>);
            let result = scope.run_configured_observed(command, |command, jobs| {
                let memory = scope.reserved_megabytes().map_err(|error| io::Error::other(format!("{error:?}")))?;
                if paid.is_some_and(|earlier| earlier != (jobs, memory)) { return Err(io::Error::other("Retained release booking changed between compiler phases")); }
                paid = Some((jobs, memory));
                let jobs = jobs.min(launch.preferred);
                let environment = Environment::for_command(command, jobs)?;
                child.arguments(command, jobs);
                environment.apply(command);
                let attempt = launch.attach_observed(command, jobs, memory, &|| scope.parent_booking_authority().map_err(|error| io::Error::other(format!("{error:?}"))))?;
                observer.replace(attempt);
                Ok(())
            }, |pid| {
                if let Some(attempt) = observer.borrow_mut().as_mut() { attempt.started(pid); }
            }, |pid, code| {
                if let Some(attempt) = observer.take() { attempt.settled(pid, code); }
            });
            match result {
                Ok(0) => Ok(()),
                Ok(code) => Err(code),
                Err(error) => { eprintln!("{error:?}"); Err(error.stopped_status().unwrap_or(2)) }
            }
        };
        ((), phases(&mut checkpoint, &mut run_phase).err().unwrap_or(0))
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Artifact {
    name: String,
    path: String,
    sha256: String,
    bytes: u64,
}

fn observed_path<'a>(message: &'a semio_framework_io_ordered_json::Json, manifest: &str, name: &str) -> Option<&'a str> {
    let target = message.get("target")?;
    if message.get("manifest_path")?.as_str()? != manifest || target.get("name")?.as_str()? != name
        || !target.get("kind")?.as_array().iter().any(|kind| kind.as_str() == Some("bin")) { return None; }
    message.get("executable")?.as_str()
}

/// 📑 Publishes only the two exact physical executables of the admitted build into its held scratch.
pub(in super::super) fn capture_release(
    launch: &mut Launch, source: &OwnedRounds, target: &Path, destination: &Path,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<(), i32> {
    use semio_framework_filesystem_workspace::Workspace;
    use semio_framework_hash::{hex_lower, Sha256};
    use std::io::Write;
    let mut execute = || -> Result<(), String> {
        let observed = launch.take_release_observation()?;
        let source = source.source();
        source.recheck(cancelled).map_err(|error| error.to_string())?;
        let workspace = Workspace::new(target).map_err(|error| error.to_string())?;
        let manifest = source.manifest().to_str().ok_or("Retained manifest is not portable")?;
        let mut artifacts = Vec::new();
        let mut stamps = Vec::new();
        for name in request::transaction_deliverables() {
            let file = if cfg!(windows) { format!("{name}.exe") } else { name.to_owned() };
            let relative = format!("release/{file}");
            let path = target.join(&relative);
            let mut messages = observed.units.iter().filter_map(|unit| observed_path(&unit.message, manifest, name));
            if messages.next().map(Path::new) != Some(path.as_path()) || messages.next().is_some() {
                return Err("Missing, repeated or foreign retained release executable".into());
            }
            let mut bytes = 0u64;
            let mut hash = Sha256::new();
            let stamp = workspace.observe_file_bytes(&relative, request::transaction_maximum_artifact_bytes(), cancelled, &mut |chunk| {
                bytes += chunk.len() as u64;
                hash.update(chunk);
            }).map_err(|error| error.to_string())?;
            if bytes == 0 { return Err("Empty retained release executable".into()); }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if std::fs::symlink_metadata(&path).map_err(|error| error.to_string())?.permissions().mode() & 0o111 == 0 {
                    return Err("Retained release artifact is not executable".into());
                }
            }
            stamps.push((relative, stamp));
            artifacts.push(Artifact { name: file, path: path.to_str().ok_or("Retained executable path is not portable")?.to_owned(), sha256: hex_lower(&hash.finalize()), bytes });
        }
        let document = serde_json::json!({
            "version": 1, "kind": "retained-release", "sourceRoot": source.root(), "sourceDigest": source.digest(),
            "lock": source.input_digest("Cargo.lock"), "configuration": source.input_digest(".cargo/config.toml"),
            "toolchain": source.input_digest("rust-toolchain.toml"), "artifacts": artifacts
        });
        if !request::transaction_capture_valid(&document) { return Err("Invalid retained release capture".into()); }
        for (path, stamp) in stamps {
            if workspace.entry_facts(&path, cancelled).map_err(|error| error.to_string())? != Some(stamp) {
                return Err("Retained release executable changed before capture".into());
            }
        }
        let mut bytes = serde_json::to_vec(&document).map_err(|error| error.to_string())?;
        bytes.push(b'\n');
        source.recheck(cancelled).map_err(|error| error.to_string())?;
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(destination).map_err(|error| error.to_string())?;
        file.write_all(&bytes).and_then(|_| file.flush()).map_err(|error| error.to_string())
    };
    execute().map_err(|error| {
        eprintln!("{}", request::message("retainedSource", &[("detail", error)]));
        if cancelled() { 130 } else { 2 }
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
