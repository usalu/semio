//! 🔒 Holds the closed retained source and the actual Cargo execution coordinates together.

use semio_framework_checkout_snapshot_lease::{ClosedCheckout, HeldCheckoutLedger};
use semio_framework_repo_cargo_request::retained_test::{RetainedTest, Target};
use super::session::source_metadata::{held_file, CargoTarget, Metadata};
use std::{fs, io, path::{Path, PathBuf}, process::Command};

fn refuse() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "Exact isolated retained Cargo test scope required")
}

/// 🔐 Holds one closed checkout across the caller's Cargo metadata and compile continuation.
pub(super) fn with_source<T>(
    origin: &Path,
    caller: &Path,
    request: &RetainedTest<'_>,
    cancelled: &dyn Fn() -> bool,
    rows: &mut dyn FnMut(u64),
    directories: &mut dyn FnMut(usize, usize),
    body: impl FnOnce(&Source<'_>) -> io::Result<T>,
) -> io::Result<T> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    let volume = std::env::var_os(semio_framework_checkout_snapshot_lease::override_name()).map(PathBuf::from);
    let physical_origin = fs::canonicalize(origin)?;
    if super::session::canonical(origin) != origin { return Err(refuse()); }
    let held = HeldCheckoutLedger::acquire(origin, request.digest, home.as_deref(), volume.as_deref(), cancelled, rows)?;
    let root = fs::canonicalize(held.root())?;
    let caller = fs::canonicalize(caller)?;
    if request.source != held.root() || caller != physical_origin && caller != root { return Err(refuse()); }
    let proof = held.verify_closed(cancelled, directories)?;
    let manifest = root.join(request.manifest);
    if proof.file_digest(request.manifest).is_none() || proof.file_digest("Cargo.lock").is_none()
        || fs::canonicalize(&manifest)? != manifest {
        return Err(refuse());
    }
    let source = Source { proof, root, manifest };
    let value = body(&source)?;
    source.proof.recheck(cancelled)?;
    Ok(value)
}

/// 🧬 The retained source that stays held through Cargo's continuation and result verification.
pub(super) struct Source<'a> {
    proof: ClosedCheckout<'a>,
    root: PathBuf,
    manifest: PathBuf,
}

impl Source<'_> {
    /// 📍 Sets the canonical root used for Cargo's working directory.
    pub(super) fn root(&self) -> &Path { &self.root }

    /// 📜 Sets the canonical, checksum-verified Cargo workspace manifest.
    pub(super) fn manifest(&self) -> &Path { &self.manifest }

    /// ♻️ Renews the retained checkout scope and checks its already verified physical identities.
    pub(super) fn recheck(&self, cancelled: &dyn Fn() -> bool) -> io::Result<()> { self.proof.recheck(cancelled) }

    /// 🧾 Verifies the owned locked metadata selection and rejects local Cargo inputs outside the proof.
    pub(super) fn admit_metadata(&self, request: &RetainedTest<'_>, output: &[u8], cancelled: &dyn Fn() -> bool) -> io::Result<Admitted<'_>> {
        self.recheck(cancelled)?;
        if request.source != self.proof.root() || request.digest != self.proof.digest() {
            return Err(refuse());
        }
        let metadata: Metadata = serde_json::from_slice(output)?;
        if !metadata.matches_workspace(&self.root)? { return Err(refuse()); }
        admit_packages(request, &metadata, |path| held_file(&self.proof, &self.root, path), cancelled)?;
        self.recheck(cancelled)?;
        Ok(Admitted { root: self.root() })
    }
}

fn admit_packages(
    request: &RetainedTest<'_>,
    metadata: &Metadata,
    physical: impl Fn(&Path) -> bool,
    cancelled: &dyn Fn() -> bool,
) -> io::Result<()> {
    let accepts = |targets: &[CargoTarget]| {
        let matches = |target: &&CargoTarget| target.test && match request.target {
            Target::Library => target.kind.iter().any(|kind| matches!(kind.as_str(), "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "proc-macro")),
            Target::Integration(name) => target.name == name && target.kind.iter().any(|kind| kind == "test"),
        };
        targets.iter().filter(matches).count() == 1
    };
    metadata.admit_members(&request.packages, physical, accepts, cancelled, refuse)
}

/// 🎟️ The confirmed metadata for the exact checkout rooted at the Cargo working directory.
pub(super) struct Admitted<'a> { root: &'a Path }

impl Admitted<'_> {
    /// 📦 Binds both writable Cargo output trees to one native compiler owner's isolated scratch.
    pub(super) fn bind_outputs(&self, store: &Path, scratch: &super::Scratch, command: &mut Command) -> io::Result<()> {
        bind_outputs(self.root, store, scratch, command)
    }
}

fn bind_outputs(source: &Path, store: &Path, scratch: &super::Scratch, command: &mut Command) -> io::Result<()> {
    let store = fs::canonicalize(store)?;
    let root = fs::canonicalize(&scratch.0)?;
    if root == store || !root.starts_with(store) || root.starts_with(source) || source.starts_with(&root) {
        return Err(refuse());
    }
    let mut directories = Vec::new();
    for name in ["t", "b", "tmp"] {
        let path = root.join(name);
        if !fs::symlink_metadata(&path)?.is_dir() || fs::canonicalize(&path)? != path { return Err(refuse()); }
        directories.push(path);
    }
    command.current_dir(source)
        .env("CARGO_TARGET_DIR", &directories[0])
        .env("CARGO_BUILD_BUILD_DIR", &directories[1])
        .env("TMPDIR", &directories[2]).env("TMP", &directories[2]).env("TEMP", &directories[2]);
    Ok(())
}

pub(super) fn run(
    origin: &Path,
    input: &super::Request<'_>,
    request: &RetainedTest<'_>,
    custody: super::session::CompilerCustody<'_>,
) -> i32 {
    use crate::repo_cli::{capacity_observation, tools, version};
    use semio_framework_capacity_run_request::cargo::{AttemptObservation, CargoChild};
    use semio_framework_repo_tool_process::capture_output_with_stderr;
    use std::{cell::RefCell, io::Write, time::Duration};

    let report = |error: &dyn std::fmt::Display| {
        let _ = writeln!(io::stderr().lock(), "{}", super::message("retainedSource", &[("detail", error.to_string())]));
    };
    let env = |name: &str| std::env::var(name).ok();
    let Some(interrupt) = crate::repo_cli::script_runtime::observe_cancellation() else { return 2; };
    let stopped = || custody.cancelled() || interrupt();
    let words: Vec<_> = input.cargo.iter().map(|word| (*word).to_owned()).collect();
    let Some(registry) = version::native_registry(origin) else { return 2; };
    let Ok(protocol) = version::language_protocol(origin, &registry) else { return 2; };
    let Some(languages) = registry["languages"].as_array() else { return 2; };
    let Ok(language) = version::language(&protocol, languages, &[], &env, version::system_languages) else { return 2; };
    let Some(admission) = capacity_observation::tool_admission(origin, "cargo", "test", language, Some(&words), false) else {
        report(&capacity_observation::take_refusal().unwrap_or_else(|| capacity_observation::unrecorded_refusal("cargo.retained_test")));
        return if stopped() { 130 } else { 2 };
    };
    let launch = match super::session::Launch::begin(origin, &words, true, custody) {
        Ok(launch) => launch,
        Err(error) => { report(&error); return 2; }
    };
    let store = launch.store().to_path_buf();
    let scratch = match super::Scratch::born(&store, input) {
        Ok(Some(scratch)) => scratch,
        _ => { launch.finish_with(2); return 2; }
    };
    super::session::bind_cargo_home(&store);
    std::env::set_var("RUSTC", "rustc");
    std::env::set_var("RUSTC_WRAPPER", "");
    std::env::set_var(super::offload_variable(), "never");
    let Some(metadata) = tools::prepare_owned_cargo(origin, request.source) else { launch.finish_with(2); return 2; };
    let Some(child) = tools::prepare_owned_cargo(origin, request.source) else { launch.finish_with(2); return 2; };
    let Ok(caller) = std::env::current_dir() else { launch.finish_with(2); return 2; };
    launch.install();
    let result = admission.run_scoped_with_cancellation(metadata, &stopped, |mut metadata, scope| {
        let stop = || stopped() || scope.stop().is_some();
        let mut last = std::time::Instant::now();
        let result = with_source(origin, &caller, request, &stop, &mut |_| {}, &mut |done, total| {
            if last.elapsed() >= Duration::from_secs(2) {
                last = std::time::Instant::now();
                let _ = writeln!(io::stderr().lock(), "Retained checkout / Eingefrorener Checkout {done}/{total}");
            }
        }, |source| {
            let context = super::session::hooks::Context {
                root: origin, source: source.root(), cwd: source.root(), words: &words, fresh: false,
                configuration: input.configuration, shared: false, compile: true, hold: false, stop: &stop,
            };
            if let Err(code) = super::session::hooks::host_guard(&context, &store) { return Ok(code); }
            bind_outputs(source.root(), &store, &scratch, &mut metadata)?;
            metadata.args(["metadata", "--format-version=1", "--locked", "--offline", "--manifest-path"])
                .arg(source.manifest());
            scope.prepare(&mut metadata).map_err(|error| io::Error::other(format!("{error:?}")))?;
            let result = capture_output_with_stderr(metadata, Duration::from_secs(180), 16 << 20, Some(&stop), || {}, || Ok(io::stderr()))?;
            if stop() || result.interruption.is_some() { return Ok(130); }
            if result.exit != Some(0) || result.overflow { return Err(refuse()); }
            let admitted = source.admit_metadata(request, &result.stdout, &stop)?;
            let arguments = CargoChild::new(&words, &[]);
            let observer = RefCell::new(None::<Box<dyn AttemptObservation>>);
            let result = scope.run_configured_observed(child, |child, jobs| {
                admitted.bind_outputs(&store, &scratch, child)?;
                let memory = scope.reserved_megabytes().map_err(|error| io::Error::other(format!("{error:?}")))?;
                let booking = || scope.parent_booking_authority().map_err(|error| io::Error::other(format!("{error:?}")));
                observer.replace(arguments.configure_observed(child, jobs, memory, &booking)?);
                Ok(())
            }, |pid| {
                if let Some(attempt) = observer.borrow_mut().as_mut() { attempt.started(pid); }
            }, |pid, code| {
                if let Some(attempt) = observer.take() { attempt.settled(pid, code); }
            });
            match result {
                Ok(code) => Ok(code),
                Err(error) => Ok(error.stopped_status().unwrap_or_else(|| {
                    report(&format!("{error:?}"));
                    2
                })),
            }
        });
        let code = result.unwrap_or_else(|error| {
            if stop() { 130 } else { report(&error); 2 }
        });
        (code, code)
    }).unwrap_or_else(|code| code);
    super::session::finish_with(result);
    result
}

#[cfg(test)]
#[path = "🧪️tests/retained-test-scope.rs"]
mod tests;
