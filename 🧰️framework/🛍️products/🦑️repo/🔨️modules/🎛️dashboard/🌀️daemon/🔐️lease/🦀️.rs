//! 🔐️ The physical workspace lease and its daemon's published process records.

use super::ipc;
use semio_framework_filesystem_workspace::{EntryFacts, ObservedDirectory, Workspace};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender, RecvTimeoutError};
use std::time::Duration;

type Identity = (u64, u64);

pub(crate) fn directory(path: &Path) -> io::Result<(ObservedDirectory, Identity)> {
    let owner = ObservedDirectory::open(path).map_err(io::Error::other)?;
    let identity = owner.identity().map_err(io::Error::other)?;
    Ok((owner, identity))
}

/// 🏷️ An atomic record whose original descriptor cannot be confused with a successor's.
pub(crate) struct OwnedRecord {
    path: Option<PathBuf>,
    _file: File,
    facts: EntryFacts,
}

impl OwnedRecord {
    pub(crate) fn write(path: PathBuf, value: &str) -> io::Result<Self> {
        let temporary = path.with_extension(format!("{}.{}.tmp", std::process::id(), ipc::now_ms()));
        let mut writer = OpenOptions::new().create_new(true).write(true).open(&temporary)?;
        let result = (|| {
            let file = File::open(&temporary)?;
            writeln!(writer, "{value}")?;
            fs::rename(&temporary, &path)?;
            drop(writer);
            let facts = EntryFacts::from_handle(&file, "").map_err(io::Error::other)?;
            Ok(Self { path: Some(path), _file: file, facts })
        })();
        if result.is_err() { let _ = fs::remove_file(temporary); }
        result
    }

    pub(crate) fn disarm(&mut self) { self.path = None; }
}

impl Drop for OwnedRecord {
    fn drop(&mut self) {
        let Some(path) = self.path.take() else { return };
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else { return };
        let Some(parent) = path.parent() else { return };
        if let Ok(workspace) = Workspace::new(parent) {
            let _ = workspace.retire_owned_file(name, &self.facts);
        }
    }
}

/// 🔒 Holds the workspace directory and lock until the daemon exits.
pub struct WorkspaceLease {
    root: PathBuf,
    _directory: ObservedDirectory,
    identity: Identity,
    _lock: File,
}

impl WorkspaceLease {
    pub fn acquire(root: &Path) -> io::Result<Self> {
        let (owner, identity) = directory(root)?;
        fs::create_dir_all(ipc::daemon_dir(root))?;
        let file = OpenOptions::new().create(true).read(true).write(true).truncate(false).open(ipc::lock_path(root))?;
        file.try_lock().map_err(|_| io::Error::new(io::ErrorKind::AlreadyExists, "workspace dashboard daemon is already running"))?;
        if observe(root, identity) != Observation::Same {
            return Err(io::Error::other("workspace changed while acquiring dashboard lease"));
        }
        Ok(Self { root: root.to_path_buf(), _directory: owner, identity, _lock: file })
    }

    /// 🧷 Supplies the same directory authority to the listener that the lease acquired.
    pub fn binding(&self) -> (&Path, (u64, u64)) { (&self.root, self.identity) }

    pub fn observe(&self) -> io::Result<WorkspaceWatch> {
        WorkspaceWatch::start(self.root.clone(), self.identity)
    }

    pub fn publish_pid(&self) -> io::Result<PidPublication> {
        if observe(&self.root, self.identity) != Observation::Same {
            return Err(io::Error::other("workspace changed before dashboard publication"));
        }
        OwnedRecord::write(ipc::pid_path(&self.root), &std::process::id().to_string()).map(PidPublication)
    }
}

/// 🪪️ Publishes the PID for the lifetime of the daemon's workspace authority.
pub struct PidPublication(OwnedRecord);

impl PidPublication {
    pub fn disarm(&mut self) { self.0.disarm(); }
}

#[derive(Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Observation { Same, Missing, Unavailable, Replaced }

fn observe(root: &Path, identity: Identity) -> Observation {
    if let Ok((_, current)) = directory(root) {
        return if identity == current { Observation::Same } else { Observation::Replaced };
    }
    match fs::symlink_metadata(root) {
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => Observation::Missing,
        Ok(metadata) if !metadata.is_dir() => Observation::Replaced,
        _ => Observation::Unavailable,
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Policy {
    probe_interval_milliseconds: u64,
    missing_observations: u8,
}

struct LossDetector {
    misses: u8,
    limit: u8,
}

impl LossDetector {
    fn observe(&mut self, observation: Observation) -> bool {
        self.misses = match observation {
            Observation::Replaced => return true,
            Observation::Missing => self.misses.saturating_add(1),
            Observation::Same | Observation::Unavailable => 0,
        };
        self.misses >= self.limit
    }
}

/// ⏱️ Observes workspace identity away from the daemon's event loop.
pub struct WorkspaceWatch {
    lost: Receiver<()>,
    _stop: Sender<()>,
}

impl WorkspaceWatch {
    fn start(root: PathBuf, identity: Identity) -> io::Result<Self> {
        let policy: Policy = serde_json::from_str(include_str!("🔣️.json")).map_err(io::Error::other)?;
        let (loss, lost) = mpsc::channel();
        let (stop, stopping) = mpsc::channel();
        std::thread::Builder::new().name("dashboard workspace authority".into()).stack_size(128 * 1024).spawn(move || {
            let interval = Duration::from_millis(policy.probe_interval_milliseconds);
            let mut detector = LossDetector { misses: 0, limit: policy.missing_observations };
            loop {
                if detector.observe(observe(&root, identity)) {
                    let _ = loss.send(());
                    break;
                }
                if stopping.recv_timeout(interval) != Err(RecvTimeoutError::Timeout) { break; }
            }
        })?;
        Ok(Self { lost, _stop: stop })
    }

    pub fn lost(&self) -> bool { self.lost.try_recv().is_ok() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Case { name: String, steps: Vec<Observation>, retired_at: Option<usize> }

    #[test]
    fn only_durable_workspace_loss_retires_authority() {
        let policy: Policy = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let cases: Vec<Case> = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for case in cases {
            let mut detector = LossDetector { misses: 0, limit: policy.missing_observations };
            assert_eq!(case.steps.into_iter().position(|observation| detector.observe(observation)), case.retired_at, "{}", case.name);
        }
    }
}
