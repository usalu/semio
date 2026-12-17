//! 📡️ The dashboard's conversation with the workspace daemon and with command discovery: starts go
//! out as resolved launches only, session changes come in and become windows, tabs and titles, and
//! the registry arrives in the background.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/✉️ipc/🦀️.rs
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎮️registry/🦀️.rs

use super::launcher::{LauncherCatalogue, Start};
use dashboard_feedback::{Failure,Operation};
use dashboard_preferences::Change;
use super::windows::{Body, Dashboard, Kind, LinkState, Place};
use dashboard_inventory::Update;
use dashboard_wire::client::{Connection, Message};
use dashboard_wire::ipc::{task_language, ClientMsg, ServerMsg, SessionCommand, SessionInfo, SessionStatus, SpawnGroup, TaskAction, TaskActionOutcome};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::{Duration, Instant};
use semio_ui_tui_engine::Tui;
use semio_ui_tui_core::geometry::Size;
use semio_ui_tui_frame::layout::activate_stack_tab;
use semio_ui_tui_widgets::widget::WidgetState;

pub const PENDING_LIMIT: usize = 128;
pub const SHUTDOWN_PATIENCE: Duration = Duration::from_secs(5);
/// 🧹 Full reset plus cleared history: what a terminal needs before the daemon replays its screen.
pub const RESET: &[u8] = &[0x1b, b'c', 0x1b, b'[', b'3', b'J'];
pub const RECONNECT_FIRST: Duration = Duration::from_millis(500);
pub const RECONNECT_LAST: Duration = Duration::from_secs(8);

/// 🗂️ The observed dashboard sessions and their local projection version.
#[derive(Default)]
pub struct Sessions {
    rows: BTreeMap<String, SessionInfo>,
    revision: u64,
}

impl Sessions {
    pub fn revision(&self) -> u64 { self.revision }

    pub fn insert(&mut self, id: String, session: SessionInfo) {
        if self.rows.get(&id) == Some(&session) { return; }
        self.rows.insert(id, session);
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn remove(&mut self, id: &str) {
        if self.rows.remove(id).is_some() { self.revision = self.revision.wrapping_add(1); }
    }
}

impl std::ops::Deref for Sessions {
    type Target = BTreeMap<String, SessionInfo>;
    fn deref(&self) -> &Self::Target { &self.rows }
}

pub struct StopIntent {
    pid: u32,
    started_ms: u64,
    confirmed: bool,
    sent: bool,
}

impl StopIntent {
    fn matches(&self, session: &SessionInfo) -> bool { session.pid == Some(self.pid) && session.started_ms == self.started_ms }
}

pub struct SentStart {
    message: ClientMsg,
    state: LaunchState,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LaunchState {
    Awaiting,
    Withdrawn,
    StopPending,
    StopObserved,
    StopSent,
}

/// 🔗️ The connection to the daemon and the work waiting for it.
pub struct Link {
    pub connection: Option<Connection>,
    pub connecting: Option<std::sync::mpsc::Receiver<std::io::Result<Connection>>>,
    pub next_reconnect: Instant,
    pub pending: VecDeque<ClientMsg>,
    pub sent_starts: BTreeMap<String, SentStart>,
    pub launch_epoch: Option<String>,
    launch_sequence: u64,
    pub stops: BTreeMap<String, StopIntent>,
    task_actions: BTreeMap<String, (String, Operation)>,
    pub restoring: bool,
    pub receiving_sessions: bool,
    pub archive_restore: bool,
    pub archive_request: bool,
    pub replaying: BTreeSet<String>,
    replay_observed: BTreeSet<String>,
    pub enabled: bool,
    pub outbox: Vec<ClientMsg>,
    backoff: Duration,
    #[cfg(feature = "testkit")]
    pub online_for_test: bool,
    #[cfg(feature = "testkit")]
    pub fail_sends: bool,
}

impl Default for Link {
    fn default() -> Self { Self { connection: None, connecting: None, next_reconnect: Instant::now(), pending: VecDeque::new(), sent_starts: BTreeMap::new(), launch_epoch: None, launch_sequence: 0, stops: BTreeMap::new(), task_actions: BTreeMap::new(), restoring: true, receiving_sessions: false, archive_restore: false, archive_request: false, replaying: BTreeSet::new(), replay_observed: BTreeSet::new(), enabled: true, outbox: Vec::new(), backoff: RECONNECT_FIRST, #[cfg(feature = "testkit")] online_for_test: false, #[cfg(feature = "testkit")] fail_sends: false } }
}

impl Link {
    fn pretend_online(&self) -> bool { #[cfg(feature = "testkit")] { self.online_for_test } #[cfg(not(feature = "testkit"))] { false } }

    fn fails(&self) -> bool { #[cfg(feature = "testkit")] { self.fail_sends } #[cfg(not(feature = "testkit"))] { false } }

    /// ⏳️ Schedules the next connection attempt: the wait doubles after every failure up to a ceiling and starts over after a success.
    pub fn schedule_reconnect(&mut self, failed: bool, now: Instant) {
        self.backoff = if failed { (self.backoff * 2).min(RECONNECT_LAST) } else { RECONNECT_FIRST };
        self.next_reconnect = now + if failed { self.backoff } else { RECONNECT_FIRST };
    }

    #[cfg(feature = "testkit")]
    pub fn next_attempt(&self) -> Instant { self.next_reconnect }

    #[cfg(feature = "testkit")]
    pub fn backoff(&self) -> Duration { self.backoff }

    /// 🧪️ A link that never reaches for a daemon: starts queue and every other message lands in the outbox.
    #[cfg(feature = "testkit")]
    pub fn offline() -> Self { Self { enabled: false, restoring: false, ..Self::default() } }
}

/// 📣️ What polling found.
#[derive(Default)]
pub struct Polled { pub changed: bool, pub quit: bool }



pub fn without_graph_reuse(command: &SessionCommand) -> SessionCommand {
    let mut command = command.clone();
    command.env.retain(|(key, _)| key != dashboard_registry::GRAPH_REUSE.0);
    command
}


// #region 🔖️Starts
impl Dashboard {
    /// 🔌️ Whether a message can be handed to a connection right now.
    pub fn online(&self) -> bool { self.link.connection.is_some() || self.link.pretend_online() }

    pub fn send(&mut self, message: &ClientMsg) -> std::io::Result<()> {
        if !self.link.enabled {
            if self.link.fails() { return Err(std::io::Error::from(std::io::ErrorKind::NotConnected)); }
            self.link.outbox.push(message.clone());
            return Ok(());
        }
        self.link.connection.as_mut().ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotConnected))?.send(message)
    }

    pub fn send_start(&mut self, mut message: ClientMsg) -> Result<(), (ClientMsg, std::io::Error)> {
        let mut assigned = false;
        if let ClientMsg::SpawnGroup { receipt, .. } = &mut message {
            if receipt.is_none() {
                if let Some(epoch) = &self.link.launch_epoch {
                    self.link.launch_sequence += 1;
                    *receipt = Some(dashboard_wire::ipc::LaunchReceipt { epoch: epoch.clone(), sequence: self.link.launch_sequence });
                    assigned = true;
                }
            }
        }
        if let Err(error) = self.send(&message) {
            if assigned {
                if let ClientMsg::SpawnGroup { receipt, .. } = &mut message { *receipt = None; }
            }
            return Err((message, error));
        }
        if let ClientMsg::SpawnGroup { members, .. } = &message {
            if let Some(primary) = members.first() {
                self.link.sent_starts.insert(primary.session_id.clone(), SentStart { message, state: LaunchState::Awaiting });
            }
        }
        Ok(())
    }

    /// 🚀️ Resolves a launcher request through the registry and starts it: the launcher window becomes the
    /// terminal of the primary process; services it requires and the other members of a compound follow
    /// as windows of their own once the daemon announces them.
    pub fn start(&mut self, tui: &mut Tui, index: usize, request: &Start) -> Result<(), String> {
        let registry = self.registry.clone().ok_or_else(|| self.text().start_unavailable.as_str().to_string())?;
        if !registry.ticket_command_is_current(&request.id) {
            self.refresh_ticket_commands();
            return Err(self.text().start_ticket_changed.as_str().to_string());
        }
        let launch = registry.resolve_with(&request.id, &request.request(), dashboard_registry::RunPolicy::default())?;
        let mut group = SpawnGroup::from_host_launch(&launch, &[task_language(self.locale.as_str())]);
        let Some(primary) = group.members.first() else { return Err(format!("{} starts nothing", request.id)) };
        let task = without_graph_reuse(&primary.command);
        if let Some(live) = self.sessions.values().find(|session| session.status.live() && without_graph_reuse(&session.command).same_task(&task)).cloned() {
            if let Some(index) = self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == live.session_id)) {
                self.focus_window(tui, index);
            } else {
                self.reveal_session(tui, &live.session_id);
            }
            return Ok(());
        }
        tui.layout();
        let rect = tui.scene.rect(self.windows[index].root);
        let size = if rect.width > 1 && rect.height > 1 { Size { width: rect.width, height: rect.height } } else { Size { width: 80, height: 24 } };
        for member in group.requires.iter_mut().chain(group.members.iter_mut()) { (member.command.cols, member.command.rows) = (size.width, size.height); }
        if self.link.pending.len() + self.link.sent_starts.len() >= PENDING_LIMIT { return Err(self.text().start_pending_full.as_str().to_string()); }
        let primary_id = group.members[0].session_id.clone();
        let info = SessionInfo { session_id: primary_id.clone(), command: group.members[0].command.clone(), status: SessionStatus::Pending, pid: None, code: None, ..Default::default() };
        let message = group.message();
        message.validate().map_err(|error| error.to_string())?;
        self.set_body(tui, index, Kind::Output, Some(size));
        self.sessions.insert(primary_id, info.clone());
        if let Body::Output { session, sent } = &mut self.windows[index].body { *session = Some(Box::new(info)); *sent = size; }
        if self.online() && !self.link.restoring && self.link.pending.is_empty() {
            match self.send_start(message) {
                Ok(()) => {}
                Err((message, error)) => {
                    self.record_io(Operation::Start, error);
                    self.link.pending.push_back(message);
                    self.notice = Some(self.text().start_requeued.as_str().to_string());
                }
            }
        } else {
            self.link.pending.push_back(message);
            self.notice = Some(self.text().start_waiting.fill(&[("cancel", &self.keymap.keys_label(dashboard_preferences::keymap::Scope::Prefix, "stop-task").unwrap_or_default())]).into_string());
            let line = self.text().pane_waiting.as_str().to_string();
            self.feed(tui, index, &line);
        }
        self.remount(tui);
        Ok(())
    }

    /// 🖨️ Writes a line into the terminal of a window.
    pub fn feed(&mut self, tui: &mut Tui, index: usize, line: &str) { self.feed_output(tui, index, format!("{line}\r\n").as_bytes()); }

    /// 📥️ Feeds child output into the terminal of a window; replayed history is not answered, live output is.
    pub fn feed_output(&mut self, tui: &mut Tui, index: usize, data: &[u8]) {
        let Some(node) = self.terminal_node(index) else { return };
        let replay = self.windows[index].session().is_some_and(|session| self.link.replaying.contains(&session.session_id));
        let signals = match tui.scene.node_mut(node).widget() {
            Some(WidgetState::Terminal(terminal)) if replay => { terminal.feed_replay(data); Vec::new() }
            Some(WidgetState::Terminal(terminal)) => terminal.feed(data),
            _ => Vec::new(),
        };
        if !signals.is_empty() { let sink = self.signal_sink; sink(self, tui, signals.into_iter().map(|signal| (node, signal)).collect()); }
    }

    /// ✋️ Withdraws a start that never reached the daemon.
    pub fn cancel_pending_start(&mut self, tui: &mut Tui, session_id: &str) -> bool {
        let Some(position) = self.link.pending.iter().position(|message| matches!(message, ClientMsg::SpawnGroup { members, requires, .. } if members.iter().chain(requires).any(|member| member.session_id == session_id))) else { return false };
        self.link.pending.remove(position);
        self.finish_unconfirmed_start(tui, session_id, SessionStatus::Exited, None);
        true
    }

    pub fn flush_stops(&mut self) -> bool {
        if self.link.restoring || !self.online() { return false; }
        let requests: Vec<_> = self.link.stops.iter().filter(|(_, intent)| intent.confirmed && !intent.sent)
            .map(|(session_id, intent)| ClientMsg::StopRun { session_id: session_id.clone(), pid: intent.pid, started_ms: intent.started_ms }).collect();
        let mut changed = false;
        for request in requests {
            if let Err(error) = self.send(&request) {
                self.record_io(Operation::Stop, error);
                break;
            }
            if let ClientMsg::StopRun { session_id, .. } = request {
                if let Some(intent) = self.link.stops.get_mut(&session_id) { intent.sent = true; }
            }
            self.notice = Some(self.text().stop_sent.as_str().into());
            changed = true;
        }
        changed
    }

    /// 🎯️ The task selected by an output window or an overview row.
    pub fn selected_session_id(&self, index: usize) -> Option<&str> {
        let window = self.windows.get(index)?;
        window.session().map(|session| session.session_id.as_str()).or_else(|| match window.pane.current() { Some(super::panes::RowAction::Session(id) | super::panes::RowAction::OpenReady(id)) => Some(id.as_str()), _ => None })
    }

    /// 🧩️ Resolves the selected task's attached group and its remaining stoppable members.
    pub fn selected_active_group(&self, index: usize) -> Option<(&str, usize)> {
        if !self.online() || self.link.restoring { return None; }
        let group = self.sessions.get(self.selected_session_id(index)?)?.group.as_deref()?;
        let count = self.sessions.values().filter(|session| {
            session.group.as_deref() == Some(group) && matches!(session.status, SessionStatus::Pending | SessionStatus::Running)
        }).count();
        (count > 0).then_some((group, count))
    }

    /// 🛑️ Stops the selected compound through the daemon that owns its launch queue.
    pub fn stop_selected_group(&mut self, index: usize) {
        let Some((group, _)) = self.selected_active_group(index) else { return };
        let message = ClientMsg::StopGroup { group_id: group.to_owned() };
        if let Err(error) = self.send(&message) { self.record_io(Operation::Stop, error); }
    }

    pub fn ready_address(&self, index: usize) -> Option<&str> {
        let session = self.sessions.get(self.selected_session_id(index)?)?;
        dashboard_cli::browser::ready_url(session.status, session.ready_url.as_deref())
    }

    fn opening_notice(&self) -> String {
        let cancel = self.keymap.keys_label(dashboard_preferences::keymap::Scope::Prefix, "cancel-open-ready").unwrap_or_else(|| self.text().action_cancel_open_ready.as_str().into());
        self.text().open_starting.fill(&[("cancel", &cancel)]).into_string()
    }

    /// 🌐️ Queues a verified address once without starting a process inside event dispatch.
    pub fn request_open_ready(&mut self, session_id: &str) {
        if self.opening_url.is_some() || self.effects.iter().any(|effect| matches!(effect, super::windows::Effect::OpenReady(_))) { self.notice = Some(self.opening_notice()); return; }
        let address = self.sessions.get(session_id).and_then(|session| dashboard_cli::browser::ready_url(session.status, session.ready_url.as_deref()).map(|url| super::windows::ReadyRequest { session_id: session_id.to_owned(), pid: session.pid, started_ms: session.started_ms, url: url.to_owned() }));
        match address {
            Some(request) => { self.effects.push(super::windows::Effect::OpenReady(request)); self.notice = Some(self.opening_notice()); }
            None => self.notice = Some(self.text().open_unavailable.as_str().into()),
        }
    }

    /// ▶️ Starts the opener outside the UI loop and reports its completion through the wake queue.
    pub fn begin_open_ready(&mut self, request: &super::windows::ReadyRequest, start: impl FnOnce(&str, Option<semio_ui_tui_terminal::backend::Waker>) -> std::io::Result<dashboard_cli::browser::Job>) {
        let current = self.sessions.get(&request.session_id).is_some_and(|session| session.pid == request.pid && session.started_ms == request.started_ms && dashboard_cli::browser::ready_url(session.status, session.ready_url.as_deref()) == Some(request.url.as_str()));
        if !current { self.notice = Some(self.text().open_unavailable.as_str().into()); return; }
        match start(&request.url, self.waker.clone()) {
            Ok(job) => { self.opening_url = Some(job); self.notice = Some(self.opening_notice()); }
            Err(error) => self.notice = Some(self.text().open_failed.fill(&[("problem", &error.to_string())]).into_string()),
        }
    }

    /// 🛑️ Cancels a queued opening or its owned helper without stopping the task.
    pub fn cancel_open_ready(&mut self) {
        self.effects.retain(|effect| !matches!(effect, super::windows::Effect::OpenReady(_)));
        self.opening_url = None;
        self.notice = Some(self.text().open_cancelled.as_str().into());
    }

    /// ⌨️ Sends terminal input of a window to its session.
    pub fn send_input(&mut self, session_id: &str, data: Vec<u8>) {
        if !self.link.enabled { self.link.outbox.push(ClientMsg::Input { session_id: session_id.to_string(), data }); return; }
        let result = match self.link.connection.as_mut() { Some(connection) => connection.input(session_id, &data), None => Err(std::io::Error::from(std::io::ErrorKind::NotConnected)) };
        if let Err(error) = result { self.record_io(Operation::Input,error); }
    }

    /// ⏹️ Asks the daemon to stop; the view leaves when it confirms, never earlier.
    pub fn begin_shutdown(&mut self) {
        match self.send(&ClientMsg::Shutdown {}) {
            Ok(()) => self.shutdown_since = Some(Instant::now()),
            Err(error) => self.record_io(Operation::Shutdown,error),
        }
    }
}
// #endregion 🔖️Starts

// #region 🔖️Sessions
impl Dashboard {
    /// 🔁️ Re-attaches so the daemon replays every session's screen.
    pub fn restore_sessions(&mut self) {
        if self.link.archive_restore { return; }
        if !self.online() || self.link.restoring {
            self.link.archive_request = true;
            return;
        }
        match self.send(&ClientMsg::Attach { client_id: format!("dashboard-{}", std::process::id()), resume: None }) {
            Ok(()) => {
                self.link.archive_restore = true;
                self.link.receiving_sessions = true;
            }
            Err(error) => self.record_io(Operation::Attach, error),
        }
    }

    /// 🗂️ Restores closed task panes in start order and replays their retained output.
    pub fn show_hidden_sessions(&mut self, tui: &mut Tui) {
        self.hidden.clear();
        let mut sessions: Vec<_> = self.sessions.values().cloned().collect();
        sessions.sort_by(|left, right| (left.started_ms, &left.session_id).cmp(&(right.started_ms, &right.session_id)));
        for session in sessions { self.project_session(tui, session); }
        self.focus_newest_session(tui);
        self.refresh_panes(tui);
        self.restore_focus = true;
        self.restore_sessions();
    }

    /// 🔝️ Focuses the most recently started visible task after the requested snapshot completes.
    pub fn focus_newest_session(&mut self, tui: &mut Tui) {
        let newest = self.sessions.values().max_by_key(|session| (session.started_ms, &session.session_id)).map(|session| session.session_id.clone());
        if let Some(target) = newest.and_then(|id| self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == id))) { self.focus_window(tui, target); }
    }

    /// 👁️ Shows a task's window again and brings it forward.
    pub fn reveal_session(&mut self, tui: &mut Tui, session_id: &str) {
        let open = self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == session_id));
        if let Some(index) = open.filter(|_| self.link.replay_observed.contains(session_id)) {
            self.focus_window(tui, index);
            return;
        }
        self.hidden.remove(session_id);
        self.link.replay_observed.remove(session_id);
        if let Some(info) = self.sessions.get(session_id).cloned() { self.update_session(tui, info); }
        if let Some(index) = self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == session_id)) {
            self.focus_window(tui, index);
            if self.online() {
                if let Err(error) = self.send(&ClientMsg::Subscribe { session_id: session_id.into() }) { self.record_io(Operation::Attach, error); }
            }
        }
    }

    /// 🪟️ Projects one session change onto its window, creating the window for a task seen first.
    pub fn update_session(&mut self, tui: &mut Tui, info: SessionInfo) {
        let revision = self.sessions.revision();
        let terminal = !info.status.live();
        let projected = self.project_session(tui, info);
        let changed = self.sessions.revision() != revision;
        if changed && terminal { self.plane.invalidate(); }
        if projected { self.remount(tui); }
        if changed || projected { self.refresh_panes(tui); }
    }

    pub fn project_session(&mut self, tui: &mut Tui, info: SessionInfo) -> bool {
        self.sessions.insert(info.session_id.clone(), info.clone());
        if self.hidden.contains(&info.session_id) { return false; }
        let existing = self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == info.session_id));
        let index = match existing {
            Some(index) => index,
            None => {
                let focused = self.windows.get(self.focused_index(tui)).map(|window| window.id.clone());
                let index = self.create_window(tui, Kind::Output, Place::Preference);
                if let Some(focused) = focused { activate_stack_tab(&mut self.layout, &focused); }
                index
            }
        };
        let Body::Output { session, .. } = &mut self.windows[index].body else { return false; };
        if session.as_deref() == Some(&info) { return false; }
        *session = Some(Box::new(info));
        true
    }

    pub fn reset_terminal(&mut self, tui: &mut Tui, index: usize) {
        if let Some(WidgetState::Terminal(terminal)) = tui.scene.node_mut(self.windows[index].list).widget() { terminal.feed_replay(RESET); }
    }

    /// 🕒️ Repaints when a running observation passes the freshness deadline.
    pub fn tick_agent_jobs(&mut self) -> bool {
        let now = dashboard_wire::ipc::now_ms();
        let stale = dashboard_wire::agent_jobs::POLICY.observation_stale_ms;
        let aged = self.agent_jobs.iter().filter(|row| now.saturating_sub(row.observed_ms) >= stale).count();
        std::mem::replace(&mut self.agent_jobs_aged, aged) != aged
    }

}
// #endregion 🔖️Sessions

// #region 🔖️Discovery
impl Dashboard {
    pub fn discover_inventory(&mut self, refresh: bool) {
        self.inventory = Some(dashboard_inventory::start_projected(&self.root, refresh, LauncherCatalogue::prepare));
    }

    pub fn refresh_ticket_commands(&mut self) {
        if self.catalogue.is_some() && self.inventory.is_none() {
            self.inventory = Some(dashboard_inventory::refresh_ticket_commands(&self.root, LauncherCatalogue::prepare));
        }
    }

    pub fn refresh_inventory(&mut self) {
        self.discover_inventory(true);
        self.notice = Some(self.text().state_discovering.as_str().into());
    }

    pub fn cancel_inventory(&mut self) {
        self.inventory = None;
        self.pending_worker_test = None;
        self.notice = Some(self.text().state_discovery_cancelled.as_str().into());
    }

    /// 📚️ Adopts a newer registry in the dashboard and in every launcher, whose trees keep their open folders, filter and selection.
    pub fn set_registry(&mut self, tui: &mut Tui, registry: std::sync::Arc<dashboard_registry::Registry>) {
        let catalogue = LauncherCatalogue::prepare(registry, &std::sync::atomic::AtomicBool::new(false)).expect("uncancelled launcher projection");
        self.set_catalogue(tui, catalogue);
        self.resume_worker_test(tui);
    }

    pub fn set_catalogue(&mut self, tui: &mut Tui, catalogue: std::sync::Arc<LauncherCatalogue>) {
        if self.catalogue.as_ref().is_some_and(|known| std::sync::Arc::ptr_eq(known, &catalogue)) { return; }
        for window in &mut self.windows {
            let (Body::Launcher(launcher), Some(node)) = (&mut window.body, window.tree) else { continue };
            launcher.set_catalogue(catalogue.clone());
            let mut found = tui.scene.node_mut(node);
            if let Some(WidgetState::Tree(tree)) = found.widget() { *tree = launcher.rebuild_tree(Some(tree)); }
        }
        self.registry = Some(catalogue.registry.clone());
        self.catalogue = Some(catalogue);
    }

}
// #endregion 🔖️Discovery

impl Dashboard {
    pub fn apply(&mut self, tui: &mut Tui, message: Message) -> bool {
        match message {
            Message::Control(ServerMsg::LaunchEpoch { epoch }) => { self.link.launch_epoch = Some(epoch); }
            Message::Control(ServerMsg::Sessions { sessions, more }) => {
                let revision = self.sessions.revision();
                let settled = self.link.receiving_sessions && !more;
                self.link.receiving_sessions = more;
                let mut projected = false;
                for session in sessions {
                    self.observe_start(&session);
                    self.observe_stop(&session);
                    if self.link.archive_restore || session.status.live() || self.windows.iter().any(|window| window.session().is_some_and(|open| open.session_id == session.session_id)) {
                        projected |= self.project_session(tui, session);
                    } else {
                        self.sessions.insert(session.session_id.clone(), session);
                    }
                }
                if projected { self.remount(tui); }
                if self.sessions.revision() != revision || projected || settled { self.refresh_panes(tui); }
                if !more && self.restore_focus {
                    self.focus_newest_session(tui);
                }
            }
            Message::Control(ServerMsg::ReplayStart { session_id, truncated }) => {
                if let Some(index) = self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == session_id)) {
                    self.reset_terminal(tui, index);
                    self.link.replay_observed.insert(session_id.clone());
                }
                self.link.replaying.insert(session_id);
                if truncated { self.notice = Some(self.text().replay_truncated.as_str().into()); }
            }
            Message::Control(ServerMsg::TaskActionResult { request_id, session_id, outcome }) => {
                if let Some(operation) = self.link.task_actions.get(&request_id)
                    .filter(|(requested, _)| requested == &session_id).map(|(_, operation)| *operation) {
                    self.link.task_actions.remove(&request_id);
                    if let TaskActionOutcome::Refused { code, message } = outcome {
                        let text = self.text();
                        let detail = if code == dashboard_wire::ipc::ErrorCode::StaleTask {
                            text.task_action_expired.as_str().into()
                        } else { text.error(Some(code), &message) };
                        self.record_failure(Failure::text(operation, detail));
                    }
                }
            }
            Message::Control(ServerMsg::SessionChanged { session }) => {
                self.observe_start(&session);
                self.observe_stop(&session);
                self.update_session(tui, *session);
            }
            Message::Control(ServerMsg::AgentJobs { workspace, jobs }) if workspace == self.agent_scope => {
                self.agent_jobs = jobs;
                self.agent_jobs_revision = self.agent_jobs_revision.wrapping_add(1);
                self.agent_jobs_current = true;
            }
            Message::Control(ServerMsg::Fleet { snapshot }) => self.apply_fleet(tui, *snapshot),
            Message::Control(ServerMsg::FleetStatus { status }) => self.apply_fleet_status(tui, *status),
            Message::Control(ServerMsg::SessionRemoved { session_id }) => {
                self.hidden.remove(&session_id);
                self.link.replaying.remove(&session_id);
                self.link.replay_observed.remove(&session_id);
                self.link.sent_starts.remove(&session_id);
                if self.link.stops.remove(&session_id).is_some() { self.notice = Some(self.text().stop_expired.as_str().into()); }
                self.sessions.remove(&session_id);
                self.refresh_panes(tui);
            }
            Message::Output { session_id, data } => {
                let found = self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == session_id));
                if let Some(index) = found { self.feed_output(tui, index, &data); }
            }
            Message::Control(ServerMsg::ReplayComplete { session_id: None }) if self.link.archive_restore => {
                self.link.archive_restore = false;
            }
            Message::Control(ServerMsg::ReplayComplete { session_id: None }) if self.link.restoring && matches!(self.state, LinkState::Connected) => {
                self.link.restoring = false;
                self.link.replaying.clear();
                let before = self.link.stops.len();
                self.link.stops.retain(|_, intent| intent.confirmed);
                if self.link.stops.len() != before { self.notice = Some(self.text().stop_expired.as_str().into()); }
                self.flush_stops();
                let mut retries = Vec::new();
                for (id, start) in std::mem::take(&mut self.link.sent_starts) {
                    if matches!(start.state, LaunchState::StopObserved | LaunchState::StopSent) {
                        self.link.sent_starts.insert(id, start);
                    } else if start.state != LaunchState::Awaiting {
                        self.finish_unconfirmed_start(tui, &id, SessionStatus::Exited, None);
                    } else if let ClientMsg::SpawnGroup { receipt: Some(receipt), .. } = &start.message {
                        retries.push((receipt.sequence, start.message));
                    } else {
                        self.finish_unconfirmed_start(tui, &id, SessionStatus::Interrupted, None);
                    }
                }
                if !retries.is_empty() { self.notice = Some(self.text().start_requeued.as_str().into()); }
                retries.sort_unstable_by_key(|(sequence, _)| *sequence);
                for (_, request) in retries.into_iter().rev() { self.link.pending.push_front(request); }
                self.flush_starts();
                self.flush_launch_stops();
                for window in &mut self.windows { if let Body::Output { sent, .. } = &mut window.body { *sent = Size::default(); } }
                if std::mem::take(&mut self.link.archive_request) { self.restore_sessions(); }
            }
            Message::Control(ServerMsg::ReplayComplete { session_id: Some(id) }) => { self.link.replaying.remove(&id); }
            Message::Control(ServerMsg::Error { message, code: Some(dashboard_wire::ipc::ErrorCode::ViewLimit), .. }) => {
                let text = self.text().error(Some(dashboard_wire::ipc::ErrorCode::ViewLimit), &message);
                self.clear_daemon_link();
                self.link.schedule_reconnect(false, Instant::now());
                self.state = LinkState::Failed(text.clone());
                self.diagnostics.push(Failure::text(Operation::Attach,text.clone()));
                self.notice = Some(text);
            }
            Message::Control(ServerMsg::Error { message, code, session_id }) => {
                let detail = self.text().error(code, &message);
                let stop_failed = code == Some(dashboard_wire::ipc::ErrorCode::StaleTask);
                if stop_failed {
                    if let Some(id) = session_id.as_ref() {
                        self.link.stops.remove(id);
                        if self.link.sent_starts.get(id).is_some_and(|start| start.state == LaunchState::StopSent) { self.link.sent_starts.remove(id); }
                    }
                } else if let Some(id) = session_id.filter(|id| self.link.sent_starts.remove(id).is_some()) {
                    let status = if code == Some(dashboard_wire::ipc::ErrorCode::StaleLaunch) { SessionStatus::Interrupted } else { SessionStatus::Failed };
                    self.finish_unconfirmed_start(tui, &id, status, Some(&detail));
                }
                self.diagnostics.push(Failure::text(if stop_failed { Operation::Stop } else { Operation::Start }, detail.clone()));
                self.notice = Some(detail);
            }
            Message::Disconnected(message) => { if self.shutdown_since.is_none(){self.diagnostics.push(Failure::text(Operation::Attach,message.clone()));}self.clear_daemon_link(); self.link.schedule_reconnect(false, Instant::now()); self.state = if self.shutdown_since.is_some() { LinkState::Stopped } else { LinkState::Failed(message) }; return self.shutdown_since.is_some(); }
            Message::Control(ServerMsg::Shutdown {}) => { self.clear_daemon_link(); self.state = LinkState::Stopped; return self.shutdown_since.is_some(); }
            Message::Control(_) => {}
        }
        false
    }

    /// 🔄️ Connects in the background, flushes waiting starts and applies what the daemon sent.
    pub fn poll_daemon(&mut self, tui: &mut Tui, spawn: fn(&std::path::Path, &std::path::Path) -> Result<(), String>) -> Polled {
        let mut polled = Polled::default();
        if self.shutdown_since.is_some_and(|since| since.elapsed() > SHUTDOWN_PATIENCE) {
            self.shutdown_since = None;
            self.notice = Some(self.text().state_shutdown_timeout.as_str().into());
            polled.changed = true;
        }
        if !self.link.enabled { return polled; }
        if self.link.connection.is_none() && self.link.connecting.is_none() && Instant::now() >= self.link.next_reconnect {
            let (sender, receiver) = std::sync::mpsc::sync_channel(1);
            let root = self.root.clone();
            let text = self.text();
            let waker = self.waker.clone();
            std::thread::spawn(move || {
                let result = Connection::connect(&root).or_else(|_| {
                    let executable = std::env::current_exe()?;
                    spawn(&root, &executable).map_err(|error| std::io::Error::other(format!("{}: {error}", text.cli_daemon_startup_failed.as_str())))?;
                    Connection::connect(&root)
                });
                let _ = sender.send(result);
                if let Some(waker) = waker { waker.wake(); }
            });
            self.link.connecting = Some(receiver);
        }
        if let Some(result) = self.link.connecting.as_ref().and_then(|receiver| receiver.try_recv().ok()) {
            self.link.connecting = None;
            match result {
                Ok(mut connection) => {
                    let skew = connection.skew();
                    if skew.as_ref().is_some_and(dashboard_wire::client::Skew::incompatible) {
                        self.state = LinkState::Failed(skew.map(|skew| self.text().skew(&skew)).unwrap_or_default());
                        self.link.schedule_reconnect(true, Instant::now());
                        polled.changed = true;
                        return polled;
                    }
                    if let Some(skew) = skew { self.notice = Some(self.text().skew(&skew)); }
                    if let Some(waker) = self.waker.clone() { connection.set_notifier(std::sync::Arc::new(move || waker.wake())); }
                    let open = self.windows.iter().filter_map(|window| window.session().map(|session| session.session_id.clone())).take(dashboard_wire::ipc::MAX_ATTACH_RESUME).collect();
                    if let Err(error) = connection.send(&ClientMsg::Attach { client_id: format!("dashboard-{}", std::process::id()), resume: Some(open) }) {
                        self.record_io(Operation::Attach, error);
                        self.link.schedule_reconnect(true, Instant::now());
                        self.state = LinkState::Reconnecting;
                        polled.changed = true;
                        return polled;
                    }
                    let _ = connection.send(&ClientMsg::WatchAgentJobs { workspace: self.agent_scope.clone() });
                    self.link.connection = Some(connection);
                    self.link.schedule_reconnect(false, Instant::now());
                    self.link.restoring = true;
                    self.link.receiving_sessions = true;
                    self.state = LinkState::Connected;
                }
                Err(error) => { let detail=error.to_string();self.record_io(Operation::Attach,error);self.state = LinkState::Failed(detail); self.link.schedule_reconnect(true, Instant::now()); }
            }
            polled.changed = true;
        }
        let Some(connection) = self.link.connection.as_mut() else { return polled };
        let messages = match connection.receive_interactive() {
            Ok(messages) => messages,
            Err(error) => { self.clear_daemon_link(); self.record_io(Operation::Attach,error); self.link.schedule_reconnect(false, Instant::now()); self.state = LinkState::Reconnecting; polled.changed = true; return polled; }
        };
        polled.changed |= !messages.is_empty();
        for message in messages { polled.quit |= self.apply(tui, message); }
        if !self.link.restoring && self.online() {
            polled.changed |= self.flush_stops();
            polled.changed |= self.flush_launch_stops();
            polled.changed |= self.flush_starts();
        }
        polled
    }

    /// 🔃️ Takes what discovery and the preference writer have finished since the last poll.
    pub fn poll_background(&mut self, tui: &mut Tui) -> bool {
        let mut changed = false;
        if let Some(result) = self.opening_url.as_ref().and_then(|job| job.receiver.try_recv().ok()) {
            self.opening_url = None;
            self.notice = Some(match result { Ok(()) => self.text().open_finished.as_str().into(), Err(error) => self.text().open_failed.fill(&[("problem", &error.to_string())]).into_string() });
            self.refresh_panes(tui);
            changed = true;
        }
        if let Some((change, result)) = self.saving_preferences.as_ref().and_then(|job| match job.receiver.try_recv(){Ok(result)=>Some(result),Err(std::sync::mpsc::TryRecvError::Disconnected)=>Some((Default::default(),Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe)))),Err(std::sync::mpsc::TryRecvError::Empty)=>None}) {
            self.saving_preferences = None;
            match result { Ok(_) => self.adopt_preference(tui, &change), Err(error) if error.kind()==std::io::ErrorKind::Interrupted=>self.notice=Some(self.text().prefs_cancelled.as_str().into()), Err(error)=>self.record_io(Operation::Preferences,error) }
            changed = true;
        }
        let updates: Vec<_> = self.inventory.as_ref().map(|job| job.receiver.try_iter().collect()).unwrap_or_default();
        let mut catalogue = None;
        for update in updates {
            match update {
                Update::Ready(found, _) => catalogue = Some(found),
                Update::Finished => self.inventory = None,
                Update::Failed(error) => { self.pending_worker_test = None; self.record_failure(Failure::text(Operation::Discovery,error)); },
            }
            changed = true;
        }
        if let Some(catalogue) = catalogue { self.set_catalogue(tui, catalogue); }
        changed |= self.resume_worker_test(tui);
        changed |= self.poll_plane(tui);
        if let Some(job) = &self.inventory {
            self.phase = Some(job.progress.phase());
            let elapsed = job.started.elapsed().as_secs();
            if elapsed != self.last_progress { self.last_progress = elapsed; changed = true; }
        }
        changed
    }

    /// 🎛️ Restarts, stops or kills the task selected in the overview or open in an output window.
    pub fn control_session(&mut self, tui: &mut Tui, index: usize, action: &str) {
        let Some(session_id) = self.selected_session_id(index).map(str::to_owned) else { return };
        if action != "restart-task" {
            if self.cancel_pending_start(tui, &session_id) || self.sessions.get(&session_id).is_some_and(|session| {
                session.status == SessionStatus::Exited && session.pid.is_none() && session.started_ms == 0 && session.code == Some(130)
            }) { return; }
            if let Some(start) = self.link.sent_starts.get_mut(&session_id) {
                if action == "stop-task" && matches!(start.message, ClientMsg::SpawnGroup { receipt: Some(_), .. }) {
                    if start.state == LaunchState::Awaiting { start.state = LaunchState::StopPending; }
                    self.notice = Some(self.text().launch_stop_waiting.as_str().into());
                    return;
                }
                start.state = LaunchState::Withdrawn;
                if !self.online() || self.link.restoring {
                    self.notice = Some(self.text().start_withdrawn.as_str().into());
                    return;
                }
            }
        }
        if action == "stop-task" {
            if self.sessions.get(&session_id).is_some_and(|session| session.status == SessionStatus::Stopping) { return; }
            if let Some(session) = self.sessions.get(&session_id).filter(|session| session.status == SessionStatus::Running && session.started_ms != 0) {
                if let Some(pid) = session.pid {
                    if self.link.stops.len() >= PENDING_LIMIT && !self.link.stops.contains_key(&session_id) {
                        self.notice = Some(self.text().stop_queue_full.as_str().into());
                        return;
                    }
                    let confirmed = self.online() && !self.link.restoring;
                    self.link.stops.entry(session_id).or_insert(StopIntent { pid, started_ms: session.started_ms, confirmed, sent: false });
                    self.notice = Some(self.text().stop_waiting.as_str().into());
                    self.flush_stops();
                    return;
                }
            }
        }
        let (kind, operation) = match action {
            "restart-task" => (TaskAction::Restart, Operation::Restart),
            "stop-task" => (TaskAction::Stop, Operation::Stop),
            _ => (TaskAction::Kill, Operation::Kill),
        };
        let Some(session) = self.sessions.get(&session_id) else { return };
        if self.link.task_actions.len() >= PENDING_LIMIT {
            self.notice = Some(self.text().task_action_queue_full.as_str().into());
            return;
        }
        let sent = session.task_action(kind).and_then(|message| {
            self.send(&message)?;
            if let ClientMsg::TaskAction { request_id, .. } = message {
                self.link.task_actions.insert(request_id, (session_id, operation));
            }
            Ok(())
        });
        if let Err(error) = sent { self.record_io(operation, error); }
    }

    fn flush_launch_stops(&mut self) -> bool {
        if self.link.restoring || !self.online() { return false; }
        let requests: Vec<_> = self.link.sent_starts.iter().filter_map(|(id, start)| match (&start.state, &start.message) {
            (LaunchState::StopObserved, ClientMsg::SpawnGroup { receipt: Some(receipt), .. }) => Some((id.clone(), receipt.clone())),
            _ => None,
        }).collect();
        let mut changed = false;
        for (session_id, receipt) in requests {
            if let Err(error) = self.send(&ClientMsg::StopLaunch { session_id: session_id.clone(), receipt }) {
                self.record_io(Operation::Stop, error);
                break;
            }
            if let Some(start) = self.link.sent_starts.get_mut(&session_id) { start.state = LaunchState::StopSent; }
            self.notice = Some(self.text().stop_sent.as_str().into());
            changed = true;
        }
        changed
    }

    fn flush_starts(&mut self) -> bool {
        if self.link.restoring || !self.online() { return false; }
        let mut changed = false;
        while let Some(request) = self.link.pending.pop_front() {
            changed = true;
            if let Err((request, error)) = self.send_start(request) {
                self.link.pending.push_front(request);
                self.record_io(Operation::Start, error);
                break;
            }
        }
        changed
    }

    fn observe_stop(&mut self, session: &SessionInfo) {
        let Some(intent) = self.link.stops.get_mut(&session.session_id) else { return; };
        if intent.matches(session) && session.status == SessionStatus::Running {
            intent.confirmed = true;
        } else {
            let requested = intent.matches(session) && session.status == SessionStatus::Stopping
                || intent.sent && !session.status.live();
            self.link.stops.remove(&session.session_id);
            self.notice = Some(if requested { self.text().stop_sent } else { self.text().stop_expired }.as_str().into());
        }
    }

    fn observe_start(&mut self, session: &SessionInfo) {
        let Some(start) = self.link.sent_starts.get_mut(&session.session_id) else { return; };
        if matches!(start.state, LaunchState::StopPending | LaunchState::StopObserved | LaunchState::StopSent)
            && matches!(session.status, SessionStatus::Pending | SessionStatus::Running) {
            if start.state == LaunchState::StopPending { start.state = LaunchState::StopObserved; }
        } else {
            self.link.sent_starts.remove(&session.session_id);
        }
    }

    fn clear_daemon_link(&mut self) {
        self.link.connection = None;
        self.link.receiving_sessions = false;
        for window in &mut self.windows { window.pane.follow_session_end = false; }
        self.link.launch_epoch = None;
        self.link.task_actions.clear();
        self.link.archive_request |= std::mem::take(&mut self.link.archive_restore);
        for intent in self.link.stops.values_mut() { intent.confirmed = false; intent.sent = false; }
        for start in self.link.sent_starts.values_mut() {
            if matches!(start.state, LaunchState::StopObserved | LaunchState::StopSent) { start.state = LaunchState::StopPending; }
        }
        self.link.replaying.clear();
        self.link.replay_observed.clear();
        self.fleet.clear();
        self.agent_jobs_current = false;
    }

    fn finish_unconfirmed_start(&mut self, tui: &mut Tui, id: &str, status: SessionStatus, detail: Option<&str>) {
        if let Some(mut info) = self.sessions.get(id).cloned() {
            info.status = status;
            if status == SessionStatus::Exited { info.code = Some(130); }
            info.ended_ms = Some(dashboard_wire::ipc::now_ms());
            self.update_session(tui, info);
            if let (Some(detail), Some(index)) = (detail, self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == id))) {
                self.feed(tui, index, detail);
            }
        }
    }

    /// 📥️ Folds a durable preference event into the live view: language, appearance, keymap and launchers.
    fn adopt_preference(&mut self, tui: &mut Tui, change: &Change) {
        self.preferences.apply(change);
        self.locale = self.preferences.locale().expect("resolved preference language");
        self.set_appearance(tui, self.preferences.appearance == "light");
        let (keymap, problems) = self.preferences.keymap();
        self.keymap = keymap;
        self.notice = Some(problems.first().map_or_else(|| self.text().prefs_saved.as_str().to_string(), |problem| self.text().prefs_keymap_problem.fill(&[("problem", problem)]).into_string()));
        for window in &mut self.windows {
            let (Body::Launcher(launcher), Some(node)) = (&mut window.body, window.tree) else { continue };
            launcher.set_locale(self.locale);
            launcher.set_preferences(self.preferences.clone());
            let mut found = tui.scene.node_mut(node);
            if let Some(WidgetState::Tree(tree)) = found.widget() { *tree = launcher.rebuild_tree(Some(tree)); }
        }
        self.remount(tui);
    }
}
