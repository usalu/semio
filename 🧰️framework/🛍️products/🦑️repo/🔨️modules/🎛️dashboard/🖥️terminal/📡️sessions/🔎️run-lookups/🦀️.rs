//! 🔎️ Learns which run record each running Repo task opened, off the interface thread.
//!
//! @see 🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🦀️.rs `run_of_process`

use crate::windows::Dashboard;
use dashboard_wire::ipc::{SessionInfo, SessionStatus};
use semio_ui_tui_engine::Tui;
use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

const ATTEMPTS: u32 = 6;
const FIRST_PATIENCE: Duration = Duration::from_millis(250);

type Found = (String, String, String);

/// 🔎️ The pending and already tried lookups of one dashboard.
#[derive(Default)]
pub(crate) struct RunLookups {
    tried: BTreeMap<String, (String, u32, Instant)>,
    job: Option<Receiver<Vec<Found>>>,
}

impl RunLookups {
    fn due(&mut self, session: &SessionInfo, now: Instant) -> bool {
        let entry = self.tried.entry(session.session_id.clone()).or_insert_with(|| (session.incarnation.clone(), 0, now));
        if entry.0 != session.incarnation { *entry = (session.incarnation.clone(), 0, now); }
        if entry.1 >= ATTEMPTS || now < entry.2 { return false; }
        entry.2 = now + FIRST_PATIENCE * (1 << entry.1);
        entry.1 += 1;
        true
    }
}

impl Dashboard {
    /// 📥️ Adopts finished run lookups and starts the next due one; answers whether a task learned its run.
    pub(super) fn poll_run_lookups(&mut self, tui: &mut Tui) -> bool {
        let mut changed = false;
        if let Some(job) = &self.run_lookups.job {
            match job.try_recv() {
                Ok(found) => {
                    self.run_lookups.job = None;
                    for (session_id, incarnation, run_id) in found {
                        let Some(mut session) = self.sessions.get(&session_id).filter(|session| session.incarnation == incarnation).cloned() else { continue };
                        session.run_id = Some(run_id);
                        self.update_session(tui, session);
                        changed = true;
                    }
                }
                Err(TryRecvError::Empty) => return false,
                Err(TryRecvError::Disconnected) => self.run_lookups.job = None,
            }
        }
        let now = Instant::now();
        let wanted: Vec<_> = self.sessions.values()
            .filter(|session| session.run_id.is_none() && session.started_ms != 0
                && matches!(session.status, SessionStatus::Running | SessionStatus::Stopping)
                && session.command.uses_build_tool(&self.root))
            .filter_map(|session| session.pid.filter(|_| self.run_lookups.due(session, now))
                .map(|pid| (session.session_id.clone(), session.incarnation.clone(), pid, session.started_ms, session.command.env.clone())))
            .collect();
        if wanted.is_empty() { return changed; }
        let (sender, receiver) = std::sync::mpsc::channel();
        let (root, waker) = (self.root.clone(), self.waker.clone());
        let spawned = std::thread::Builder::new().name("dashboard-run-lookup".into()).spawn(move || {
            let found = wanted.into_iter().filter_map(|(session_id, incarnation, pid, started_ms, declared)| {
                let environment = |name: &str| declared.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()).or_else(|| std::env::var(name).ok());
                semio_framework_repo_run_record::run_of_process(&root, pid, started_ms, &environment).map(|run_id| (session_id, incarnation, run_id))
            }).collect();
            if sender.send(found).is_ok() { if let Some(waker) = waker { waker.wake(); } }
        });
        match spawned {
            Ok(_) => self.run_lookups.job = Some(receiver),
            Err(error) => self.record_io(dashboard_feedback::Operation::Attach, error),
        }
        changed
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
