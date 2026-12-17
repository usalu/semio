//! 📡️ Reads the fleet status natively off the daemon thread, never through a process: the readers run again on the cadence of the fleet views, a view that watches gets the facts as readers publish them, the last good facts of a section stay while it refreshes, and a read stops when nobody watches.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/📡️live/🦀️.rs the read model, 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/📊️fleet/🔣️.json the view

use super::clients::Client;
use super::ipc::{self, ServerMsg};
use super::transport::Waker;
use dashboard_fleet::{Policy, StatusView};
use fleet_readers::live::{self, Model};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

enum Report {
    View(StatusView),
    Done(Option<Model>),
}

/// 🔭️ The one in-flight read of the fleet status and what the watching views were told of it.
pub struct StatusFeed {
    send: mpsc::Sender<Report>,
    receive: mpsc::Receiver<Report>,
    model: Model,
    running: Option<Arc<AtomicBool>>,
    next: Instant,
    last: Option<StatusView>,
    revision: u64,
}

impl Default for StatusFeed {
    fn default() -> Self {
        let (send, receive) = mpsc::channel();
        Self { send, receive, model: Model::new(), running: None, next: Instant::now(), last: None, revision: 0 }
    }
}

impl StatusFeed {
    /// 🔁️ Takes what the read reported, tells the watching views what changed and starts the next read when it is due; stops the read when no view watches.
    pub fn pump(&mut self, clients: &mut BTreeMap<u64, Client>, workspace: &Path, waker: &Waker) {
        let cadence = clients.values().filter_map(|client| client.fleet.as_ref()).map(|watch| watch.request.range.refresh_ms()).min();
        let wait = Duration::from_millis(cadence.unwrap_or(Policy::get().heartbeat_ms));
        if cadence.is_none() {
            if let Some(stop) = &self.running { stop.store(true, Ordering::Release); }
        }
        while let Ok(report) = self.receive.try_recv() {
            let active = self.running.as_ref().is_some_and(|stop| !stop.load(Ordering::Acquire));
            match report {
                Report::View(view) => if active && self.last.as_ref() != Some(&view) {
                    self.last = Some(view);
                    self.revision = self.revision.wrapping_add(1);
                },
                Report::Done(model) => {
                    if active { if let Some(model) = model { self.model = model; } }
                    self.running = None;
                    self.next = if active { Instant::now() + wait } else { Instant::now() };
                }
            }
        }
        if cadence.is_none() { return; }
        if let Some(view) = &self.last {
            let frame = std::cell::OnceCell::new();
            for client in clients.values_mut() {
                let Some(watch) = client.fleet.as_mut() else { continue };
                if watch.status_revision.replace(self.revision) != Some(self.revision) {
                    let encoded = frame.get_or_init(|| ipc::control_frame(&ServerMsg::FleetStatus { status: Box::new(view.clone()) }).map(Arc::new));
                    if let Ok(bytes) = encoded { client.push_shared(Arc::clone(bytes)); }
                }
            }
        }
        if self.running.is_some() || Instant::now() < self.next { return; }
        let (stop, send, wake, root, mut model) = (Arc::new(AtomicBool::new(false)), self.send.clone(), waker.clone(), workspace.to_path_buf(), self.model.clone());
        self.running = Some(Arc::clone(&stop));
        let spawned = std::thread::Builder::new().name("dashboard-status-read".into()).spawn(move || {
            let base = live::base(&root, ipc::now_ms(), stop);
            let mut sent = None::<Instant>;
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                model.refresh(&base, None, live::timeout(), &mut |model| {
                    if base.cancelled.load(Ordering::Acquire) { return; }
                    let now = Instant::now();
                    if sent.is_none_or(|at| now.duration_since(at) >= Duration::from_millis(Policy::get().preview_milliseconds)) {
                        sent = Some(now);
                        let _ = send.send(Report::View(model.view()));
                        wake.wake();
                    }
                });
                model
            }));
            let model = if base.cancelled.load(Ordering::Acquire) { None } else { outcome.ok() };
            if let Some(model) = &model { let _ = send.send(Report::View(model.view())); }
            let _ = send.send(Report::Done(model));
            wake.wake();
        });
        if spawned.is_err() { self.running = None; self.next = Instant::now() + wait; }
    }
}

#[cfg(test)]
mod tests {
    const VIEW_SOURCES: [&str; 3] = [
        include_str!("🦀️.rs"),
        include_str!("../../../📚️library/🏗️build/🚢️fleet-status/📥️readers/📡️live/🦀️.rs"),
        include_str!("../../🖥️terminal/📊️fleet/🦀️.rs"),
    ];

    #[test]
    fn the_fleet_view_sources_start_no_process() {
        let forbidden = [["std::proc", "ess"].concat(), ["Command", "::new"].concat(), ["\"b", "un\""].concat(), ["fleet", " status\""].concat(), ["tokio::proc", "ess"].concat()];
        for (index, source) in VIEW_SOURCES.iter().enumerate() {
            let code = source.split("#[cfg(test)]").next().unwrap_or_default();
            for word in &forbidden { assert!(!code.contains(word.as_str()), "view source {index} mentions {word}"); }
        }
    }
}
