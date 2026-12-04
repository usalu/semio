//! 📬️ Publishes observed agent jobs through the checkout's authenticated dashboard endpoint.

use dashboard_daemon::lifecycle;
pub use dashboard_wire::agent_jobs::{Job, Status};
use dashboard_wire::{client::{Connection, Message}, ipc::{ClientMsg, ServerMsg}};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

type Queue = BTreeMap<(PathBuf, String), Job>;

#[derive(Default)]
struct Pending { jobs: Queue, closed: bool }

#[derive(Default)]
struct Mailbox { state: Mutex<Pending>, ready: Condvar }

/// 📡️ Sends bounded activity observations without blocking the producer's operation or the view.
pub struct Publisher(Arc<Mailbox>);

impl Publisher {
    pub fn new(executable: PathBuf) -> std::io::Result<Self> {
        let mailbox = Arc::new(Mailbox::default());
        let output = Arc::clone(&mailbox);
        std::thread::Builder::new().name("dashboard agent activity".into()).spawn(move || {
            let mut connection: Option<(PathBuf, Connection)> = None;
            let mut retry = Duration::ZERO;
            loop {
                let mut pending = output.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                while pending.jobs.is_empty() && !pending.closed {
                    pending = output.ready.wait(pending).unwrap_or_else(std::sync::PoisonError::into_inner);
                }
                let Some(((root, id), job)) = pending.jobs.pop_first() else { break };
                let ending = pending.closed;
                drop(pending);
                if connection.as_ref().is_none_or(|(path, peer)| path != &root || !peer.alive()) {
                    connection = lifecycle::connect_or_start(&root, &executable).ok().map(|peer| (root.clone(), peer));
                }
                if connection.as_mut().is_some_and(|(_, peer)| sent(peer, &job)) {
                    retry = Duration::ZERO;
                    continue;
                }
                connection = None;
                if ending { continue; }
                let mut pending = output.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if pending.jobs.len() < dashboard_wire::agent_jobs::POLICY.maximum_jobs { pending.jobs.entry((root, id)).or_insert(job); }
                retry = (retry + Duration::from_millis(100)).min(Duration::from_secs(2));
                let _ = output.ready.wait_timeout_while(pending, retry, |state| !state.closed);
            }
        })?;
        Ok(Self(mailbox))
    }

    pub fn observe(&self, root: &Path, job: Job) {
        if job.validate().is_err() { return; }
        let mut pending = self.0.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let key = (root.to_path_buf(), job.id.clone());
        if let Some(old) = pending.jobs.get(&key) {
            if old.sequence >= job.sequence || old.status != Status::Running { return; }
        } else if pending.jobs.len() >= dashboard_wire::agent_jobs::POLICY.maximum_jobs {
            let key = pending.jobs.iter().find(|(_, old)| old.status == Status::Running).or_else(|| pending.jobs.first_key_value()).map(|(key, _)| key.clone());
            if let Some(key) = key { pending.jobs.remove(&key); }
        }
        pending.jobs.insert(key, job);
        drop(pending);
        self.0.ready.notify_one();
    }
}

impl Drop for Publisher {
    fn drop(&mut self) {
        self.0.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).closed = true;
        self.0.ready.notify_one();
    }
}

fn sent(peer: &mut Connection, job: &Job) -> bool {
    let workspace = dashboard_wire::ipc::workspace_key(peer.root());
    if peer.skew().is_some_and(|skew| skew.incompatible())
        || peer.send(&ClientMsg::ObserveAgentJob { workspace, job: job.clone() }).is_err()
        || peer.send(&ClientMsg::Ping {}).is_err() { return false; }
    let deadline = Instant::now() + Duration::from_millis(750);
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let Ok(messages) = peer.receive(left) else { return false };
        for message in messages {
            match message {
                Message::Control(ServerMsg::Pong {}) => return true,
                Message::Control(ServerMsg::Error { .. } | ServerMsg::Shutdown {}) | Message::Disconnected(_) => return false,
                _ => {}
            }
        }
    }
    false
}
