//! 🔄️ The self-update of a native machine: when the code of the worktree moved on and the fleet admitted it (`Ports::check` of the attester), the binary for that code is made ready without a human: taken from the sealed snapshot of the store, else built with the toolchain of the machine (`native/build.json`), checked with the self-check of the new binary and renamed over `native/repo`. The restart that follows runs the new binary. It never blocks the loop: the work runs on a thread and the answer comes back on a later call.
//! @see ../../🔄️native/🦀️.rs
//! @see ../../🩺️attest/🩺️attester/🦀️.rs

use semio_framework_attest::{attester::Check, code::{native_digest, native_sources}};
use semio_framework_replica_native as native;
use std::{collections::HashMap, fs, io, path::{Path, PathBuf}, sync::mpsc::{channel, Receiver}, thread, time::Duration};

use crate::supervise::check_binary;

/// 🧯️ Why the binary is not ready.
enum Failure { Missing, Retry(String), Refuse(String) }

/// 🔄️ The updater of one daemon.
pub struct Updater { entry: PathBuf, worktree: PathBuf, store: PathBuf, check: Duration, job: Option<(String, Receiver<Result<(), Failure>>)>, failed: HashMap<String, Failure> }

/// 📌️ The directory of the pinned sources below the entry directory.
pub fn pinned(entry: &Path) -> PathBuf { native::directory(entry).join("source") }

fn same(path: &Path, bytes: &[u8]) -> bool { fs::read(path).is_ok_and(|held| held == bytes) }

fn leftovers(directory: &Path, prefix: &str, keep: &std::collections::BTreeSet<String>, found: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
        if entry.file_type()?.is_dir() { if name != ".cache" && name != "target" { leftovers(&entry.path(), &path, keep, found)?; } } else if !keep.contains(&path) { found.push(entry.path()); }
    }
    Ok(())
}

const COMPANION_HOMES: [&str; 2] = ["🧪️tests", "🧫️fixtures"];

fn tree(directory: &Path, prefix: &str, into: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if ["target", "node_modules", "🗑️generated", ".cache", ".git"].contains(&name.as_str()) { continue; }
        let path = format!("{prefix}/{name}");
        let kind = entry.file_type()?;
        if kind.is_dir() { tree(&entry.path(), &path, into)?; } else if kind.is_file() { into.push(path); }
    }
    Ok(())
}

/// 🧩️ The files below the skipped test and fixture folders that the workspace members need to resolve: the root manifest names member crates inside them (companion tests), the digest leaves them out, and a pinned tree without their manifests cannot refresh its lock. The whole companion folder of each such member (the child of the `🧪️tests` or `🧫️fixtures` folder it sits in) is pinned too; the digest walk skips these folders, so the digest stays that of the sources.
fn companions(worktree: &Path, listed: &[String]) -> io::Result<Vec<String>> {
    let text = fs::read_to_string(worktree.join("Cargo.toml"))?;
    let members = text.split("members = [").nth(1).and_then(|rest| rest.split(']').next()).unwrap_or("");
    let have: std::collections::BTreeSet<&str> = listed.iter().map(String::as_str).collect();
    let mut found = std::collections::BTreeSet::new();
    for member in members.split('"').skip(1).step_by(2) {
        if have.contains(format!("{member}/Cargo.toml").as_str()) || !worktree.join(member).join("Cargo.toml").is_file() { continue; }
        let parts: Vec<&str> = member.split('/').collect();
        let home = parts.iter().position(|part| COMPANION_HOMES.contains(part)).filter(|at| at + 1 < parts.len()).map_or(parts.len(), |at| at + 2);
        let root = parts[..home].join("/");
        let mut files = Vec::new();
        tree(&root.split('/').fold(worktree.to_owned(), |base, part| base.join(part)), &root, &mut files)?;
        found.extend(files);
    }
    Ok(found.into_iter().filter(|path| !have.contains(path.as_str())).collect())
}

/// 📌️ Pins the native sources of `worktree` into `<entry>/native/source`: only files that differ are written (so the build stays incremental), files that are gone are removed, and the pinned tree must have the digest `wanted`, else the worktree moved on and the caller retries with the newer digest. Later edits of the worktree cannot reach the build.
pub fn pin(entry: &Path, worktree: &Path, wanted: &str) -> Result<PathBuf, String> {
    let (target, mut listed) = (pinned(entry), native_sources(worktree).map_err(|error| error.to_string())?);
    let fail = |error: io::Error| error.to_string();
    let extra = companions(worktree, &listed).map_err(fail)?;
    listed.extend(extra);
    for path in &listed {
        let (from, to) = (path.split('/').fold(worktree.to_owned(), |base, part| base.join(part)), path.split('/').fold(target.clone(), |base, part| base.join(part)));
        let bytes = fs::read(&from).map_err(fail)?;
        if same(&to, &bytes) { continue; }
        if let Some(parent) = to.parent() { fs::create_dir_all(parent).map_err(fail)?; }
        fs::write(&to, bytes).map_err(fail)?;
    }
    let keep: std::collections::BTreeSet<String> = listed.into_iter().collect();
    let mut stale = Vec::new();
    if target.is_dir() { leftovers(&target, "", &keep, &mut stale).map_err(fail)?; }
    for file in stale { let _ = fs::remove_file(file); }
    if native_digest(&target).map_err(fail)? != wanted { return Err("the sources changed while they were pinned".to_owned()); }
    Ok(target)
}

impl Updater {
    /// 🔄️ The updater of a daemon that runs as the installed binary of `entry`; `None` for a daemon started by hand (it has no binary to replace).
    pub fn open(entry: Option<PathBuf>, worktree: PathBuf, store: PathBuf) -> Option<Self> {
        let entry = entry?;
        let exe = std::env::current_exe().ok()?;
        native::is_installed(&entry, &exe).then(|| Self::new(entry, worktree, store))
    }

    /// 🔄️ The updater of the installed binary of `entry`, whoever runs it.
    pub fn new(entry: PathBuf, worktree: PathBuf, store: PathBuf) -> Self { Self { entry, worktree, store, check: Duration::from_secs(30), job: None, failed: HashMap::new() } }

    /// 🔏️ The digest of the code the installed binary was built from.
    pub fn installed(&self) -> Option<String> { native::installed_digest(&self.entry) }

    fn start(&mut self, digest: &str) {
        let (entry, worktree, store, limit, wanted) = (self.entry.clone(), self.worktree.clone(), self.store.clone(), self.check, digest.to_owned());
        let (sender, receiver) = channel();
        self.job = Some((digest.to_owned(), receiver));
        thread::spawn(move || {
            let accept = |file: &std::path::Path| check_binary(file, limit, &|| false);
            let outcome = (|| -> Result<(), Failure> {
                let refused = |reason: String| if reason.starts_with("self-check") { Failure::Refuse(reason) } else { Failure::Retry(reason) };
                match native::fetch(&entry, &store, &wanted, &accept) {
                    Ok(()) => return Ok(()),
                    Err(Some(reason)) => return Err(refused(reason)),
                    Err(None) => {}
                }
                if native::builder(&entry).is_none() { return Err(Failure::Missing); }
                let source = pin(&entry, &worktree, &wanted).map_err(Failure::Retry)?;
                let built = native::build(&entry, &source, &|| false).map_err(Failure::Retry)?;
                let now = native_digest(&source).map_err(|error| Failure::Retry(error.to_string()))?;
                if now != wanted { return Err(Failure::Retry("the pinned sources changed while they were built".to_owned())); }
                native::stage(&entry, &built, &wanted, &accept).map_err(refused)
            })();
            let _ = sender.send(outcome);
        });
    }

    /// 🔄️ The `check` of the attester for `digest`: `Passed` once the installed binary was built from it.
    pub fn check(&mut self, digest: &str) -> Check {
        if self.installed().as_deref() == Some(digest) { return Check::Passed; }
        if let Some((wanted, receiver)) = &self.job {
            match receiver.try_recv() {
                Ok(outcome) => {
                    let wanted = wanted.clone();
                    self.job = None;
                    match outcome { Ok(()) => return Check::Passed, Err(failure) => { self.failed.insert(wanted, failure); } }
                }
                Err(_) => return Check::Failed { reason: "the native code is being prepared".to_owned(), again: true },
            }
        }
        match self.failed.remove(digest) {
            Some(Failure::Missing) => Check::Failed { reason: format!("no native code of {} is in the store and this machine does not build", &digest[..12.min(digest.len())]), again: true },
            Some(Failure::Retry(reason)) => Check::Failed { reason, again: true },
            Some(Failure::Refuse(reason)) => Check::Failed { reason, again: false },
            None => { self.start(digest); Check::Failed { reason: "the native code is being prepared".to_owned(), again: true } }
        }
    }
}

#[cfg(all(test, unix))]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
