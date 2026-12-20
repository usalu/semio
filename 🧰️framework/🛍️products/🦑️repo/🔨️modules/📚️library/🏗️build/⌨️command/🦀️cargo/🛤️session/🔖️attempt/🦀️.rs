//! 🔖 Physically retained source and settled-child custody for observed Cargo attempts.

use super::broker;
use semio_framework_capacity_run_request::cargo::{AttemptObservation, ParentBookingAuthority};
use semio_framework_checkout_snapshot_lease::{HeldCheckoutInputs, HeldCheckoutLedger};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[path = "🧾️evidence.rs"]
pub(super) mod evidence;

#[path = "metadata.rs"]
pub(in super::super) mod metadata;

/// 🔒 A verified checkout ledger and the exact manifest the native caller owns.
pub(crate) struct RetainedSourceOwner {
    ledger: HeldCheckoutLedger,
    manifest: PathBuf,
    inputs: HeldCheckoutInputs,
}

impl RetainedSourceOwner {
    pub(crate) fn acquire(origin: &Path, root: &Path, digest: &str, cwd: &Path, manifest: &str, cancelled: &dyn Fn() -> bool) -> io::Result<Self> {
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
        let volume = std::env::var_os(semio_framework_checkout_snapshot_lease::override_name()).map(PathBuf::from);
        let ledger = HeldCheckoutLedger::acquire(origin, digest, home.as_deref(), volume.as_deref(), cancelled, &mut |_| {})?;
        let physical = super::canonical(ledger.root());
        let invalid = || io::Error::new(io::ErrorKind::PermissionDenied, "Exact physical retained checkout and manifest required");
        let cwd = super::canonical(cwd);
        if root != ledger.root() || !root.is_absolute() || root != physical || (cwd != origin && cwd != physical) { return Err(invalid()); }
        let manifest = physical.join(manifest);
        if manifest.file_name().and_then(|name| name.to_str()) != Some("Cargo.toml") || super::canonical(&manifest) != manifest { return Err(invalid()); }
        let relative = manifest.strip_prefix(&physical).map_err(|_| invalid())?.to_str().ok_or_else(invalid)?.replace('\\', "/");
        let (required, maximum) = semio_framework_repo_cargo_request::retained_release_inputs();
        let mut paths = vec![relative.as_str()];
        for path in required {
            if path != relative { paths.push(path); }
        }
        let inputs = ledger.require_files(&paths, maximum, cancelled)?;
        let workspace = semio_framework_repo_cargo_test_policy::workspace_directory(&physical, &manifest).map_err(|_| invalid())?;
        if workspace != physical { return Err(invalid()); }
        Ok(Self { ledger, manifest, inputs })
    }

    pub(in super::super) fn recheck(&self, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
        self.ledger.recheck_files(&self.inputs, cancelled)
    }

    pub(in super::super) fn digest(&self) -> &str { self.ledger.digest() }

    pub(in super::super) fn manifest(&self) -> &Path { &self.manifest }

    pub(in super::super) fn input_digest(&self, path: &str) -> Option<&str> { self.inputs.file_digest(path) }

    pub(in super::super) fn root(&self) -> &Path {
        self.ledger.root()
    }

    pub(in super::super) fn matches(&self, cwd: &Path, manifest: &Path) -> io::Result<bool> {
        self.recheck(&|| false)?;
        let root = std::fs::canonicalize(self.ledger.root())?;
        let cwd = std::fs::canonicalize(cwd)?;
        let manifest = std::fs::canonicalize(manifest)?;
        Ok(cwd.starts_with(root) && manifest == self.manifest)
    }

    pub(in super::super) fn admits(&self, cwd: &Path, arguments: impl IntoIterator<Item = impl AsRef<std::ffi::OsStr>>) -> io::Result<bool> {
        let Some(manifest) = evidence::locked_manifest(cwd, arguments) else {
            return Ok(false);
        };
        self.matches(cwd, &manifest)
    }
}

/// 📘 Holds a settled observation until the same Cargo round classifies its compiler output.
pub(in super::super) struct OwnedRounds {
    source: RetainedSourceOwner,
    settled: Mutex<Option<Settled>>,
}

struct Settled {
    attempt: broker::attempt::OwnedAttempt,
    status: i32,
}

impl OwnedRounds {
    pub(super) fn new(source: RetainedSourceOwner) -> Arc<Self> {
        Arc::new(Self { source, settled: Mutex::new(None) })
    }

    pub(in super::super) fn source(&self) -> &RetainedSourceOwner {
        &self.source
    }

    pub(super) fn clear(&self) {
        let stale = self.settled.lock().unwrap_or_else(|error| error.into_inner()).take();
        drop(stale);
    }

    pub(super) fn reserve(self: &Arc<Self>, broker: &broker::Broker, booking: ParentBookingAuthority) -> Option<Box<dyn AttemptObservation>> {
        let ParentBookingAuthority { current, supplemental } = booking;
        let witness: broker::attempt::BookObserver = Arc::new(move || {
            let booking = current()?;
            let holder = semio_framework_process_identity::observe(booking.pid)?;
            if holder.start_ms != booking.start_ms || holder.boot_at_ms != booking.boot_at_ms {
                return None;
            }
            Some(broker::attempt::ParentBook { grant: booking.grant, scope: booking.scope, holder, revision: booking.revision })
        });
        let parent = witness()?;
        let attempt = broker.reserve_owned_attempt(self.source.ledger.digest(), parent.clone(), witness)?;
        let port = supplemental.and_then(|authority| broker::growth::native::CheckedSupplement::new(parent.grant.clone(), authority.spawn, authority.attest));
        if let Some(port) = port {
            broker.bind_owned_growth(parent, Arc::new(RetainedSupplement(port)));
        }
        Some(Box::new(Observation { rounds: self.clone(), attempt: Some(attempt), running: None }))
    }

    pub(super) fn complete(&self, code: i32, pure: bool, stop: &dyn Fn() -> bool, evidence: &evidence::Evidence) -> bool {
        let Some(settled) = self.settled.lock().unwrap_or_else(|error| error.into_inner()).take() else {
            return false;
        };
        let Some(input) = evidence.confirmed(settled.status, code, pure, stop(), settled.attempt.sequence(), self.source.ledger.digest()) else {
            return false;
        };
        if self.source.recheck(stop).is_err() || stop() {
            return false;
        }
        settled.attempt.finish_after_pure_growth_tempfail(input)
    }
}

struct RetainedSupplement(broker::growth::native::CheckedSupplement);

impl broker::attempt::growth::ParentPort for RetainedSupplement {
    fn acquire(&self, parent: &broker::attempt::ParentBook, unit: &str, megabytes: u64, wait: Duration, cancelled: broker::attempt::growth::Cancelled)
        -> Option<broker::attempt::growth::Funding> {
        let booking = self.0.acquire(&parent.grant, unit, megabytes, wait, cancelled).ok()?;
        match (booking.megabytes, booking.revoked) {
            (Some(paid), Some(revoked)) => Some(broker::attempt::growth::Funding::new(paid, revoked, booking.release)),
            _ => { (booking.release)(); None }
        }
    }
}

struct Observation {
    rounds: Arc<OwnedRounds>,
    attempt: Option<broker::attempt::OwnedAttempt>,
    running: Option<u32>,
}

impl AttemptObservation for Observation {
    fn started(&mut self, pid: u32) {
        if self.attempt.as_ref().is_some_and(|attempt| attempt.activate(pid)) {
            self.running = Some(pid);
        } else {
            self.attempt = None;
        }
    }

    fn settled(mut self: Box<Self>, pid: u32, status: i32) {
        if self.running != Some(pid) {
            return;
        }
        let Some(attempt) = self.attempt.take() else {
            return;
        };
        let stale = self.rounds.settled.lock().unwrap_or_else(|error| error.into_inner()).replace(Settled { attempt, status });
        drop(stale);
    }
}
