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
use dashboard_wire::ipc::{self, task_language, ClientMsg, ServerMsg, SessionCommand, SessionInfo, SessionStatus, SpawnGroup, TaskAction, TaskActionOutcome};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::{Duration, Instant};
use semio_ui_tui_engine::Tui;
use semio_ui_tui_core::geometry::Size;
use semio_ui_tui_frame::layout::activate_stack_tab;
use semio_ui_tui_widgets::widget::WidgetState;

pub const PENDING_LIMIT: usize = 128;
const TASK_ACTION_ACK_PATIENCE: Duration = Duration::from_secs(30);
pub(super) const MAX_STARTS_PER_TURN: usize = 8;
const MAX_TRANSCRIPT_SUBSCRIPTIONS_PER_TURN: usize = 8;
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
    overview_revision: u64,
    activity: TaskActivity,
}

#[derive(Default)]
pub struct TaskActivity {
    pub running: usize,
    pub pending: usize,
    pub stopping: usize,
    stoppable_groups: BTreeMap<String, usize>,
}

impl TaskActivity {
    fn count_mut(&mut self, status: SessionStatus) -> Option<&mut usize> {
        match status {
            SessionStatus::Running => Some(&mut self.running),
            SessionStatus::Pending => Some(&mut self.pending),
            SessionStatus::Stopping => Some(&mut self.stopping),
            _ => None,
        }
    }

    fn move_status(&mut self, previous: Option<SessionStatus>, current: Option<SessionStatus>) {
        if previous == current { return; }
        if let Some(count) = previous.and_then(|status| self.count_mut(status)) { *count -= 1; }
        if let Some(count) = current.and_then(|status| self.count_mut(status)) { *count += 1; }
    }

    fn move_group(&mut self, previous: Option<&str>, current: Option<&str>) {
        if previous == current { return; }
        if let Some(group) = previous {
            let count = self.stoppable_groups.get_mut(group).expect("stoppable group count");
            *count -= 1;
            if *count == 0 { self.stoppable_groups.remove(group); }
        }
        if let Some(group) = current {
            if let Some(count) = self.stoppable_groups.get_mut(group) {
                *count += 1;
            } else {
                self.stoppable_groups.insert(group.into(), 1);
            }
        }
    }

    fn stoppable_members(&self, group: &str) -> usize {
        self.stoppable_groups.get(group).copied().unwrap_or(0)
    }
}

fn stoppable_group(session: &SessionInfo) -> Option<&str> {
    match session.status {
        SessionStatus::Pending | SessionStatus::Running => session.group.as_deref(),
        _ => None,
    }
}

#[path = "🔎️run-lookups/🦀️.rs"]
mod run_lookups;
pub(super) use run_lookups::RunLookups;

fn same_overview_session(left: &SessionInfo, right: &SessionInfo) -> bool {
    let SessionInfo { session_id, incarnation, command, status, pid, code, started_ms, ended_ms, ready_url, title: _, group, run_id: _ } = left;
    session_id == &right.session_id && incarnation == &right.incarnation && command == &right.command
        && status == &right.status && pid == &right.pid && code == &right.code
        && started_ms == &right.started_ms && ended_ms == &right.ended_ms
        && ready_url == &right.ready_url && group == &right.group
}

impl Sessions {
    pub fn revision(&self) -> u64 { self.revision }

    pub(super) fn overview_revision(&self) -> u64 { self.overview_revision }

    pub fn activity(&self) -> &TaskActivity { &self.activity }

    pub fn insert(&mut self, id: String, mut session: SessionInfo) {
        let previous = self.rows.get(&id);
        if session.run_id.is_none() {
            session.run_id = previous.filter(|old| old.incarnation == session.incarnation && old.started_ms == session.started_ms).and_then(|old| old.run_id.clone());
        }
        let overview_changed = previous.is_none_or(|old| !same_overview_session(old, &session));
        if !overview_changed && previous.is_some_and(|old| old.title == session.title && old.run_id == session.run_id) { return; }
        self.activity.move_status(previous.map(|old| old.status), Some(session.status));
        self.activity.move_group(previous.and_then(stoppable_group), stoppable_group(&session));
        self.rows.insert(id, session);
        self.revision = self.revision.wrapping_add(1);
        if overview_changed { self.overview_revision = self.overview_revision.wrapping_add(1); }
    }

    fn clear_readiness(&mut self) {
        let mut changed = false;
        for session in self.rows.values_mut() {
            if session.ready_url.take().is_some() { changed = true; }
        }
        if changed { self.invalidate_overview(); }
    }

    pub fn remove(&mut self, id: &str) {
        if let Some(session) = self.rows.remove(id) {
            self.activity.move_status(Some(session.status), None);
            self.activity.move_group(stoppable_group(&session), None);
            self.invalidate_overview();
        }
    }

    fn invalidate_overview(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.overview_revision = self.overview_revision.wrapping_add(1);
    }
}

#[cfg(test)]
#[test]
fn stoppable_group_counts_exclude_retained_history() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🌀️control-plane/stoppable-group-counts.json")).unwrap();
    let mut sessions = Sessions::default();
    for index in 0..fixture["archivedRows"].as_u64().unwrap() {
        let id = format!("archive-{index}");
        sessions.insert(id.clone(), SessionInfo {
            session_id: id, group: Some(format!("old-{index}")), status: SessionStatus::Exited, ..Default::default()
        });
    }
    assert!(sessions.activity.stoppable_groups.is_empty());
    for event in fixture["events"].as_array().unwrap() {
        let id = event["id"].as_str().unwrap();
        if event["status"].is_null() {
            sessions.remove(id);
        } else {
            let status = serde_json::from_value(event["status"].clone()).unwrap();
            sessions.insert(id.into(), SessionInfo {
                session_id: id.into(), group: event["group"].as_str().map(str::to_owned), status, ..Default::default()
            });
        }
        assert_eq!(serde_json::json!(sessions.activity.stoppable_groups), event["groups"], "{event}");
    }
}

impl std::ops::Deref for Sessions {
    type Target = BTreeMap<String, SessionInfo>;
    fn deref(&self) -> &Self::Target { &self.rows }
}

pub struct StopIntent {
    incarnation: String,
    pid: u32,
    started_ms: u64,
    confirmed: bool,
    sent: bool,
}

impl StopIntent {
    fn matches(&self, session: &SessionInfo) -> bool {
        session.incarnation == self.incarnation && session.pid == Some(self.pid) && session.started_ms == self.started_ms
    }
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

struct PendingTaskAction {
    session_id: String,
    incarnation: String,
    operation: Operation,
    deadline: Instant,
}

/// ⏳ A visible transcript waiting for a subscription or for its attach replay.
enum PendingSubscription { Subscribe, Resume }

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
    task_actions: BTreeMap<String, PendingTaskAction>,
    pub restoring: bool,
    pub receiving_sessions: bool,
    attach_unseen: Option<BTreeSet<String>>,
    attach_roster_confirmed: bool,
    pub archive_restore: bool,
    pub archive_request: bool,
    replaying: BTreeMap<String, u64>,
    replay_subscribed: BTreeSet<String>,
    pending_unsubscribes: BTreeSet<String>,
    pending_subscribes: BTreeMap<String, PendingSubscription>,
    pub enabled: bool,
    pub outbox: Vec<ClientMsg>,
    backoff: Duration,
    #[cfg(feature = "testkit")]
    pub online_for_test: bool,
    #[cfg(feature = "testkit")]
    pub fail_sends: bool,
}

impl Default for Link {
    fn default() -> Self { Self { connection: None, connecting: None, next_reconnect: Instant::now(), pending: VecDeque::new(), sent_starts: BTreeMap::new(), launch_epoch: None, launch_sequence: 0, stops: BTreeMap::new(), task_actions: BTreeMap::new(), restoring: true, receiving_sessions: false, attach_unseen: None, attach_roster_confirmed: false, archive_restore: false, archive_request: false, replaying: BTreeMap::new(), replay_subscribed: BTreeSet::new(), pending_unsubscribes: BTreeSet::new(), pending_subscribes: BTreeMap::new(), enabled: true, outbox: Vec::new(), backoff: RECONNECT_FIRST, #[cfg(feature = "testkit")] online_for_test: false, #[cfg(feature = "testkit")] fail_sends: false } }
}

impl Link {
    pub(super) fn release_replay_view(&mut self, session_id: &str) {
        self.replay_subscribed.remove(session_id);
        self.pending_subscribes.remove(session_id);
    }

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

#[derive(Default)]
struct SessionRefresh {
    changed: bool,
    projected: bool,
    terminal_changed: bool,
}

impl SessionRefresh {
    fn include(&mut self, update: Self) {
        self.changed |= update.changed;
        self.projected |= update.projected;
        self.terminal_changed |= update.terminal_changed;
    }
}



pub fn without_graph_reuse(command: &SessionCommand) -> SessionCommand {
    let mut command = command.clone();
    command.env.retain(|(key, _)| key != dashboard_registry::GRAPH_REUSE.0);
    command
}


// #region 🔖️Starts
fn same_pending_launch(group: &SpawnGroup, request: &ClientMsg) -> bool {
    use dashboard_wire::ipc::GroupMember;

    let ClientMsg::SpawnGroup { stop, members, requires, .. } = request else { return false };
    let members_match = |wanted: &[GroupMember], offered: &[GroupMember]| {
        wanted.len() == offered.len() && wanted.iter().zip(offered).all(|(want, have)| {
            let (want, have) = (&want.command, &have.command);
            want.command_id == have.command_id && want.label == have.label && want.ready == have.ready
                && want.group.is_some() == have.group.is_some() && want.same_task(have)
        })
    };
    group.stop == *stop && members_match(&group.members, members) && members_match(&group.requires, requires)
}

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
        let existing = if group.members.len() == 1 && group.requires.is_empty() && primary.command.group.is_none() {
            let task = without_graph_reuse(&primary.command);
            let bound = std::cell::OnceCell::new();
            let same = |session: &&SessionInfo| {
                if !session.status.live() || session.command.cmd != task.cmd || session.command.args != task.args {
                    return false;
                }
                let observed = without_graph_reuse(&session.command);
                if observed.same_task(&task) { return true; }
                if !self.online() || self.link.restoring { return false; }
                let normalized = bound.get_or_init(|| {
                    let mut normalized = task.clone();
                    let inherited = self.link.connection.as_ref().and_then(Connection::build_tool);
                    ipc::bind_build_tools(&self.root, inherited, std::iter::once(&mut normalized)).ok()?;
                    normalized.cwd = ipc::canonical_path(&self.root.join(&normalized.cwd)).display().to_string();
                    Some(normalized)
                });
                normalized.as_ref().is_some_and(|normalized| observed.same_task(normalized))
            };
            self.sessions.values().find(same).map(|session| session.session_id.clone())
        } else {
            let awaiting = self.link.sent_starts.values()
                .filter(|start| start.state == LaunchState::Awaiting)
                .map(|start| &start.message);
            self.link.pending.iter().chain(awaiting).find_map(|message| {
                let ClientMsg::SpawnGroup { members, .. } = message else { return None };
                let primary = members.first()?;
                (self.sessions.get(&primary.session_id).is_some_and(|session| session.status.live())
                    && same_pending_launch(&group, message)).then(|| primary.session_id.clone())
            })
        };
        if let Some(id) = existing {
            if let Some(index) = self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == id)) {
                self.focus_window(tui, index);
            } else {
                self.reveal_session(tui, &id);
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
                    self.diagnostics.push(Failure::io(Operation::Start, error));
                    self.link.pending.push_back(message);
                }
            }
        } else {
            self.link.pending.push_back(message);
            let line = self.text().pane_waiting.as_str().to_string();
            self.feed(tui, index, &line);
        }
        self.remount(tui);
        Ok(())
    }

    pub(super) fn unsubscribe_hidden_replay(&mut self, session_id: &str) {
        self.link.release_replay_view(session_id);
        self.link.replaying.remove(session_id);
        if self.online() {
            self.link.pending_unsubscribes.insert(session_id.into());
            self.retry_hidden_replays();
        }
    }

    fn retry_hidden_replays(&mut self) {
        while let Some(session_id) = self.link.pending_unsubscribes.first().cloned() {
            if self.send(&ClientMsg::Unsubscribe { session_id }).is_err() { break; }
            self.link.pending_unsubscribes.pop_first();
        }
    }

    /// 🖨️ Writes a line into the terminal of a window.
    pub fn feed(&mut self, tui: &mut Tui, index: usize, line: &str) { self.feed_output(tui, index, format!("{line}\r\n").as_bytes()); }

    /// 📼️ Counts transcript bytes received for a window's current replay.
    pub fn replay_received_bytes(&self, index: usize) -> Option<u64> {
        let session = self.windows.get(index)?.session()?;
        self.link.replaying.get(&session.session_id).copied()
    }

    /// 📥️ Feeds child output into the terminal of a window; replayed history is not answered, live output is.
    pub fn feed_output(&mut self, tui: &mut Tui, index: usize, data: &[u8]) {
        let Some(node) = self.terminal_node(index) else { return };
        let replay = self.windows[index].session().is_some_and(|session| self.link.replaying.contains_key(&session.session_id));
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

    fn can_send_stop_run(&self) -> bool {
        self.online() && self.link.attach_unseen.is_none() && (!self.link.restoring || self.link.attach_roster_confirmed)
    }

    pub fn flush_stops(&mut self) -> bool {
        if !self.can_send_stop_run() { return false; }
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
            changed = true;
        }
        changed
    }

    /// ⏹️ The selected task's Stop request while its owning process is still the observed one.
    pub fn selected_stop_status(&self, index: usize) -> Option<ui_locale::LabelText> {
        let id = self.selected_session_id(index)?;
        let intent = self.link.stops.get(id)?;
        let session = self.sessions.get(id)?;
        if session.status != SessionStatus::Running || !intent.matches(session) { return None; }
        let text = self.text();
        let can_send = self.can_send_stop_run();
        Some(if intent.sent && (!self.link.restoring || can_send) {
            text.stop_sent
        } else if self.online() && !self.link.restoring && self.link.attach_unseen.is_some() {
            text.stop_roster_waiting
        } else if !can_send || !intent.confirmed {
            text.stop_waiting
        } else {
            text.stop_queued
        })
    }

    /// 🧾️ The id of the run the selected task recorded, the argument of `repo run-record show`.
    pub fn selected_run_id(&self, index: usize) -> Option<&str> {
        self.sessions.get(self.selected_session_id(index)?)?.run_id.as_deref()
    }

    /// 🚀️ Reads the selected launch phase from its current queue, receipt, or daemon observation.
    pub fn selected_start_status(&self, index: usize) -> Option<ui_locale::LabelText> {
        let id = self.selected_session_id(index)?;
        let session = self.sessions.get(id)?;
        if !session.status.live() { return None; }
        let text = self.text();
        if let Some(start) = self.link.sent_starts.get(id) {
            return Some(match start.state {
                LaunchState::Awaiting => text.start_submitted,
                LaunchState::Withdrawn => text.start_withdrawn,
                LaunchState::StopPending | LaunchState::StopObserved => text.launch_stop_waiting,
                LaunchState::StopSent => text.stop_sent,
            });
        }
        if session.status != SessionStatus::Pending { return None; }
        if self.link.pending.iter().any(|message| matches!(message, ClientMsg::SpawnGroup { members, .. }
            if members.first().is_some_and(|member| member.session_id == id))) {
            return Some(text.start_queued);
        }
        (!session.incarnation.is_empty() && self.can_send_stop_run()).then_some(text.start_accepted)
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
        let count = self.sessions.activity().stoppable_members(group);
        (count > 0).then_some((group, count))
    }

    /// 🛑️ Stops the selected compound through the daemon that owns its launch queue.
    pub fn stop_selected_group(&mut self, index: usize) {
        let Some((group, _)) = self.selected_active_group(index) else { return };
        let message = ClientMsg::StopGroup { group_id: group.to_owned() };
        if let Err(error) = self.send(&message) { self.record_io(Operation::Stop, error); }
    }

    /// 🌐️ Reads a ready address while its daemon connection is current.
    pub(super) fn ready_url_for<'a>(&self, session: &'a SessionInfo) -> Option<&'a str> {
        if !matches!(self.state, LinkState::Connected) { return None; }
        dashboard_cli::browser::ready_url(session.status, session.ready_url.as_deref())
    }

    pub fn ready_address(&self, index: usize) -> Option<&str> {
        self.ready_url_for(self.sessions.get(self.selected_session_id(index)?)?)
    }

    fn opening_notice(&self) -> String {
        let cancel = self.keymap.keys_label(dashboard_preferences::keymap::Scope::Prefix, "cancel-open-ready").unwrap_or_else(|| self.text().action_cancel_open_ready.as_str().into());
        self.text().open_starting.fill(&[("cancel", &cancel)]).into_string()
    }

    /// 🌐️ Queues a verified address once without starting a process inside event dispatch.
    pub fn request_open_ready(&mut self, session_id: &str) {
        if self.opening_url.is_some() || self.effects.iter().any(|effect| matches!(effect, super::windows::Effect::OpenReady(_))) { self.notice = Some(self.opening_notice()); return; }
        let address = self.sessions.get(session_id).and_then(|session| self.ready_url_for(session).map(|url| super::windows::ReadyRequest { session_id: session_id.to_owned(), incarnation: session.incarnation.clone(), pid: session.pid, started_ms: session.started_ms, url: url.to_owned() }));
        match address {
            Some(request) => { self.effects.push(super::windows::Effect::OpenReady(request)); self.notice = Some(self.opening_notice()); }
            None => self.notice = Some(self.text().open_unavailable.as_str().into()),
        }
    }

    /// ▶️ Starts the opener outside the UI loop and reports its completion through the wake queue.
    pub fn begin_open_ready(&mut self, request: &super::windows::ReadyRequest, start: impl FnOnce(&str, Option<semio_ui_tui_terminal::backend::Waker>) -> std::io::Result<dashboard_cli::browser::Job>) {
        let current = self.sessions.get(&request.session_id).is_some_and(|session| session.incarnation == request.incarnation && session.pid == request.pid && session.started_ms == request.started_ms && self.ready_url_for(session) == Some(request.url.as_str()));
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
        if !self.sessions.get(session_id).is_some_and(|session| matches!(session.status, SessionStatus::Running | SessionStatus::Stopping)) {
            return;
        }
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
        self.link.pending_unsubscribes.clear();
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
        if let Some(index) = open.filter(|_| self.link.replay_subscribed.contains(session_id)) {
            self.focus_window(tui, index);
            return;
        }
        self.hidden.remove(session_id);
        self.link.pending_unsubscribes.remove(session_id);
        self.link.replay_subscribed.remove(session_id);
        if let Some(info) = self.sessions.get(session_id).cloned() { self.update_session(tui, info); }
        if let Some(index) = self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == session_id)) {
            self.focus_window(tui, index);
            if !self.link.pending_subscribes.contains_key(session_id) {
                self.link.pending_subscribes.insert(session_id.into(), PendingSubscription::Subscribe);
                if self.online() && !self.link.restoring {
                    if let Err(error) = self.send_replay_subscription(session_id) { self.record_io(Operation::Attach, error); }
                }
            }
        }
    }

    fn send_replay_subscription(&mut self, session_id: &str) -> std::io::Result<()> {
        self.send(&ClientMsg::Subscribe { session_id: session_id.into() })?;
        self.link.pending_subscribes.remove(session_id);
        self.link.replay_subscribed.insert(session_id.into());
        Ok(())
    }

    /// 📜️ Retries a bounded number of unsent subscriptions after attach settles.
    pub fn flush_replay_subscriptions(&mut self) {
        if self.link.restoring || !self.online() { return; }
        for _ in 0..MAX_TRANSCRIPT_SUBSCRIPTIONS_PER_TURN {
            let Some(session_id) = self.link.pending_subscribes.first_key_value().map(|(id, _)| id.clone()) else { break };
            if self.send_replay_subscription(&session_id).is_err() { break; }
        }
    }

    /// 🪟️ Projects one session change onto its window, creating the window for a task seen first.
    pub fn update_session(&mut self, tui: &mut Tui, info: SessionInfo) {
        let refresh = self.stage_session(tui, info);
        self.refresh_session_views(tui, refresh);
    }

    fn stage_session(&mut self, tui: &mut Tui, info: SessionInfo) -> SessionRefresh {
        let revision = self.sessions.revision();
        let terminal = !info.status.live();
        let projected = self.project_session(tui, info);
        let changed = self.sessions.revision() != revision;
        SessionRefresh { changed, projected, terminal_changed: changed && terminal }
    }

    fn observe_session_change(&mut self, tui: &mut Tui, session: SessionInfo) -> SessionRefresh {
        if let Some(unseen) = &mut self.link.attach_unseen { unseen.remove(&session.session_id); }
        self.observe_start(&session);
        self.observe_stop(&session);
        self.stage_session(tui, session)
    }

    fn refresh_session_views(&mut self, tui: &mut Tui, refresh: SessionRefresh) {
        if refresh.terminal_changed { self.plane.invalidate(); }
        if refresh.projected { self.remount(tui); }
        if refresh.changed || refresh.projected { self.refresh_panes(tui); }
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
        if !self.agent_jobs_current { return false; }
        let now = dashboard_wire::ipc::now_ms();
        if self.agent_jobs_age_check.is_some_and(|(checked, next)| now >= checked && next.is_none_or(|deadline| now < deadline)) {
            return false;
        }
        self.update_agent_jobs_age(now)
    }

    fn update_agent_jobs_age(&mut self, now: u64) -> bool {
        use dashboard_wire::agent_jobs::{POLICY, Status};
        let mut aged = 0;
        let mut next: Option<u64> = None;
        for row in self.agent_jobs.iter().filter(|row| row.job.status == Status::Running) {
            let Some(deadline) = row.observed_ms.checked_add(POLICY.observation_stale_ms) else { continue };
            if now >= deadline { aged += 1; }
            else { next = Some(next.map_or(deadline, |known| known.min(deadline))); }
        }
        self.agent_jobs_age_check = Some((now, next));
        std::mem::replace(&mut self.agent_jobs_aged, aged) != aged
    }

}
// #endregion 🔖️Sessions

// #region 🔖️Discovery
impl Dashboard {
    pub fn discover_inventory(&mut self, refresh: bool) {
        self.inventory = Some(dashboard_inventory::start_projected(&self.root, refresh, self.locale, LauncherCatalogue::prepare));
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
            Message::Control(ServerMsg::LaunchEpoch { epoch }) => {
                self.link.launch_epoch = Some(epoch);
                self.clear_observed_readiness(tui);
                self.begin_authoritative_session_roster();
            }
            Message::Control(ServerMsg::Sessions { sessions, more }) => {
                let revision = self.sessions.revision();
                let settled = self.link.receiving_sessions && !more;
                self.link.receiving_sessions = more;
                let mut projected = false;
                for session in sessions {
                    if let Some(unseen) = &mut self.link.attach_unseen { unseen.remove(&session.session_id); }
                    self.observe_start(&session);
                    self.observe_stop(&session);
                    if self.link.archive_restore || session.status.live() || self.windows.iter().any(|window| window.session().is_some_and(|open| open.session_id == session.session_id)) {
                        projected |= self.project_session(tui, session);
                    } else {
                        self.sessions.insert(session.session_id.clone(), session);
                    }
                }
                if !more {
                    if let Some(unseen) = self.link.attach_unseen.take().filter(|_| self.link.launch_epoch.is_some()) {
                        projected |= self.interrupt_unseen_sessions(tui, unseen);
                        self.link.attach_roster_confirmed = true;
                    }
                }
                if projected { self.remount(tui); }
                if self.sessions.revision() != revision || projected || settled { self.refresh_panes(tui); }
                if !more && self.restore_focus {
                    self.focus_newest_session(tui);
                }
            }
            Message::Control(ServerMsg::ReplayStart { session_id, truncated }) => {
                if self.hidden.contains(&session_id) {
                    self.unsubscribe_hidden_replay(&session_id);
                    return false;
                }
                if let Some(index) = self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == session_id)) {
                    self.reset_terminal(tui, index);
                    if self.link.restoring && matches!(self.link.pending_subscribes.get(&session_id), Some(PendingSubscription::Resume)) {
                        self.link.pending_subscribes.remove(&session_id);
                    }
                    self.link.replay_subscribed.insert(session_id.clone());
                }
                self.link.replaying.insert(session_id, 0);
                if truncated { self.notice = Some(self.text().replay_truncated.as_str().into()); }
            }
            Message::Control(ServerMsg::TaskActionResult { request_id, session_id, outcome }) => {
                if self.link.task_actions.get(&request_id).is_some_and(|action| action.session_id == session_id) {
                    let Some(target) = self.link.task_actions.remove(&request_id) else { return false };
                    if let TaskActionOutcome::Refused { code, message } = outcome {
                        let text = self.text();
                        let detail = if code == dashboard_wire::ipc::ErrorCode::StaleTask {
                            text.task_action_expired.as_str().into()
                        } else { text.error(Some(code), &message) };
                        self.record_task_action_failure(target, &detail);
                    }
                }
            }
            Message::Control(ServerMsg::SessionChanged { session }) => {
                let refresh = self.observe_session_change(tui, *session);
                self.refresh_session_views(tui, refresh);
            }
            Message::Control(ServerMsg::AgentJobs { workspace, jobs }) if workspace == self.agent_scope => {
                self.agent_jobs = jobs;
                self.agent_jobs_revision = self.agent_jobs_revision.wrapping_add(1);
                self.agent_jobs_current = true;
                self.update_agent_jobs_age(dashboard_wire::ipc::now_ms());
            }
            Message::Control(ServerMsg::Fleet { snapshot }) => self.apply_fleet(tui, *snapshot),
            Message::Control(ServerMsg::FleetStatus { status }) => self.apply_fleet_status(tui, *status),
            Message::Control(ServerMsg::SessionRemoved { session_id }) => {
                self.hidden.remove(&session_id);
                self.link.pending_unsubscribes.remove(&session_id);
                self.link.replaying.remove(&session_id);
                self.link.release_replay_view(&session_id);
                self.link.sent_starts.remove(&session_id);
                if self.link.stops.remove(&session_id).is_some() { self.notice = Some(self.text().stop_expired.as_str().into()); }
                self.sessions.remove(&session_id);
                self.refresh_panes(tui);
            }
            Message::Output { session_id, data } => {
                let found = self.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == session_id));
                if let Some(index) = found {
                    if let Some(bytes) = self.link.replaying.get_mut(&session_id) {
                        *bytes = bytes.saturating_add(data.len() as u64);
                    }
                    self.feed_output(tui, index, &data);
                }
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
                retries.sort_unstable_by_key(|(sequence, _)| *sequence);
                for (_, request) in retries.into_iter().rev() { self.link.pending.push_front(request); }
                self.flush_launch_stops();
                for window in &mut self.windows { if let Body::Output { sent, .. } = &mut window.body { *sent = Size::default(); } }
                if std::mem::take(&mut self.link.archive_request) { self.restore_sessions(); }
            }
            Message::Control(ServerMsg::ReplayComplete { session_id: Some(id) }) => { self.link.replaying.remove(&id); }
            Message::Control(ServerMsg::Error { message, code: Some(dashboard_wire::ipc::ErrorCode::ViewLimit), .. }) => {
                let text = self.text().error(Some(dashboard_wire::ipc::ErrorCode::ViewLimit), &message);
                self.link.schedule_reconnect(false, Instant::now());
                self.state = LinkState::Failed(text.clone());
                self.diagnostics.push(Failure::text(Operation::Attach, text.clone()));
                self.notice = Some(text);
                self.clear_daemon_link(tui);
            }
            Message::Control(ServerMsg::Error { message, code: Some(dashboard_wire::ipc::ErrorCode::InputBacklog), session_id }) => {
                let text = self.text();
                let detail = text.error(Some(dashboard_wire::ipc::ErrorCode::InputBacklog), &message);
                let detail = match session_id {
                    Some(id) => text.input_task_failure.fill(&[("id", &id), ("detail", &detail)]).into_string(),
                    None => detail,
                };
                self.record_failure(Failure::text(Operation::Input, detail));
            }
            Message::Control(ServerMsg::Error { message, code, session_id }) => {
                if code == Some(dashboard_wire::ipc::ErrorCode::UnknownSession) {
                    if let Some(id) = &session_id { self.link.release_replay_view(id); }
                }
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
            Message::Disconnected(message) => { if self.shutdown_since.is_none(){self.diagnostics.push(Failure::text(Operation::Attach,message.clone()));}self.clear_daemon_link(tui); self.link.schedule_reconnect(false, Instant::now()); self.state = if self.shutdown_since.is_some() { LinkState::Stopped } else { LinkState::Failed(message) }; return self.shutdown_since.is_some(); }
            Message::Control(ServerMsg::Shutdown {}) => { self.clear_daemon_link(tui); self.state = LinkState::Stopped; return self.shutdown_since.is_some(); }
            Message::Control(_) => {}
        }
        false
    }

    /// 📜️ Requests replay for open transcripts the daemon still owns.
    pub fn attach_open_sessions(&self) -> ClientMsg {
        let open = self.windows.iter()
            .filter_map(|window| window.session())
            .filter(|session| self.sessions.contains_key(&session.session_id))
            .take(dashboard_wire::ipc::MAX_ATTACH_RESUME)
            .map(|session| session.session_id.clone())
            .collect();
        ClientMsg::Attach { client_id: format!("dashboard-{}", std::process::id()), resume: Some(open) }
    }

    /// 🔄️ Connects in the background, flushes waiting starts and applies what the daemon sent.
    pub fn poll_daemon(&mut self, tui: &mut Tui, spawn: fn(&std::path::Path, &std::path::Path) -> Result<Connection, String>) -> Polled {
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
                    spawn(&root, &executable).map_err(|error| std::io::Error::other(format!("{}: {error}", text.cli_daemon_startup_failed.as_str())))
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
                    if let Err(error) = connection.send(&self.attach_open_sessions()) {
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
                    self.begin_attach_sessions();
                    self.state = LinkState::Connected;
                }
                Err(error) => { let detail=error.to_string();self.record_io(Operation::Attach,error);self.state = LinkState::Failed(detail); self.link.schedule_reconnect(true, Instant::now()); }
            }
            polled.changed = true;
        }
        let Some(connection) = self.link.connection.as_mut() else { return polled };
        let messages = match connection.receive_interactive() {
            Ok(messages) => messages,
            Err(error) => { self.record_io(Operation::Attach,error); self.clear_daemon_link(tui); self.link.schedule_reconnect(false, Instant::now()); self.state = LinkState::Reconnecting; polled.changed = true; return polled; }
        };
        polled.changed |= !messages.is_empty();
        let mut refresh = SessionRefresh::default();
        for message in messages {
            match message {
                Message::Control(ServerMsg::SessionChanged { session })
                    if self.hidden.contains(&session.session_id)
                        || self.windows.iter().any(|window| window.session().is_some_and(|open| open.session_id == session.session_id)) => {
                    refresh.include(self.observe_session_change(tui, *session));
                }
                message => {
                    self.refresh_session_views(tui, std::mem::take(&mut refresh));
                    polled.quit |= self.apply(tui, message);
                }
            }
        }
        self.refresh_session_views(tui, refresh);
        polled.changed |= self.flush_stops();
        if !self.link.restoring && self.online() {
            polled.changed |= self.flush_launch_stops();
            polled.changed |= self.flush_starts();
        }
        self.retry_hidden_replays();
        self.flush_replay_subscriptions();
        polled
    }

    /// 🔃️ Takes what discovery and the preference writer have finished since the last poll.
    pub fn poll_background(&mut self, tui: &mut Tui) -> bool {
        let mut changed = self.expire_task_action_receipts(Instant::now());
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
        changed |= self.poll_run_lookups(tui);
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
                    return;
                }
                start.state = LaunchState::Withdrawn;
                if !self.online() || self.link.restoring { return; }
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
                    let confirmed = self.can_send_stop_run()
                        || self.link.attach_unseen.as_ref().is_some_and(|unseen| !unseen.contains(&session_id));
                    self.link.stops.entry(session_id).or_insert(StopIntent {
                        incarnation: session.incarnation.clone(), pid, started_ms: session.started_ms, confirmed, sent: false,
                    });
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
            if let ClientMsg::TaskAction { request_id, session_id, incarnation, .. } = message {
                let deadline = Instant::now() + TASK_ACTION_ACK_PATIENCE;
                self.link.task_actions.insert(request_id, PendingTaskAction { session_id, incarnation, operation, deadline });
            }
            Ok(())
        });
        if let Err(error) = sent { self.record_io(operation, error); }
    }

    pub fn flush_launch_stops(&mut self) -> bool {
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
            changed = true;
        }
        changed
    }

    /// 📬️ Offers one terminal turn's budget of queued starts to the daemon.
    pub fn flush_starts(&mut self) -> bool {
        if self.link.restoring || !self.online() { return false; }
        let mut changed = false;
        for _ in 0..MAX_STARTS_PER_TURN {
            let Some(request) = self.link.pending.pop_front() else { break };
            changed = true;
            if let Err((request, error)) = self.send_start(request) {
                self.link.pending.push_front(request);
                self.diagnostics.push(Failure::io(Operation::Start, error));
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
            if !requested { self.notice = Some(self.text().stop_expired.as_str().into()); }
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

    /// 🔌️ Starts attach replay without assuming a session roster arrived.
    pub fn begin_attach_sessions(&mut self) {
        self.link.attach_roster_confirmed = false;
        self.link.attach_unseen = None;
        self.link.receiving_sessions = true;
        for subscription in self.link.pending_subscribes.values_mut() { *subscription = PendingSubscription::Resume; }
    }

    fn begin_authoritative_session_roster(&mut self) {
        self.link.attach_roster_confirmed = false;
        for intent in self.link.stops.values_mut() { intent.confirmed = false; }
        let queued: BTreeSet<_> = self.link.pending.iter().filter_map(|message| match message {
            ClientMsg::SpawnGroup { members, requires, .. } => Some(members.iter().chain(requires)),
            _ => None,
        }).flatten().map(|member| member.session_id.as_str()).collect();
        self.link.attach_unseen = Some(self.sessions.values()
            .filter(|session| session.status.live() && !queued.contains(session.session_id.as_str())
                && !self.link.sent_starts.contains_key(&session.session_id))
            .map(|session| session.session_id.clone()).collect());
        self.link.receiving_sessions = true;
    }

    /// 🪦️ Settles missing live rows after the daemon's complete authoritative roster.
    fn interrupt_unseen_sessions(&mut self, tui: &mut Tui, unseen: BTreeSet<String>) -> bool {
        let now = ipc::now_ms();
        let mut projected = false;
        let mut changed = false;
        for id in unseen {
            let Some(mut session) = self.sessions.get(&id).filter(|session| session.status.live()).cloned() else { continue };
            dashboard_wire::journal::interrupt(&mut session, Some(now));
            self.observe_stop(&session);
            self.link.release_replay_view(&id);
            if self.windows.iter().any(|window| window.session().is_some_and(|open| open.session_id == id)) {
                projected |= self.project_session(tui, session);
            } else {
                self.sessions.insert(id, session);
            }
            changed = true;
        }
        if changed { self.plane.invalidate(); }
        projected
    }

    /// ⏱️ Retires a submitted action whose daemon acknowledgement did not arrive within its wait.
    pub fn expire_task_action_receipts(&mut self, now: Instant) -> bool {
        let expired: Vec<_> = self.link.task_actions.extract_if(.., |_, action| now >= action.deadline)
            .map(|(_, action)| action).collect();
        if expired.is_empty() { return false; }
        let detail = self.text().task_action_unconfirmed.as_str().to_owned();
        for action in expired { self.record_task_action_failure(action, &detail); }
        true
    }

    fn record_task_action_failure(&mut self, target: PendingTaskAction, detail: &str) {
        let session_id = target.session_id.escape_debug().to_string();
        let detail = self.text().task_action_target_failure.fill(&[
            ("id", &session_id), ("incarnation", &target.incarnation), ("detail", detail),
        ]).into_string();
        self.record_failure(Failure::text(target.operation, detail));
    }

    fn clear_observed_readiness(&mut self, tui: &mut Tui) {
        self.sessions.clear_readiness();
        for window in &mut self.windows {
            let Body::Output { session: Some(session), .. } = &mut window.body else { continue };
            let previous = Self::status_of(session);
            if session.ready_url.take().is_none() { continue; }
            let status = Self::status_of(session);
            if previous != status { self.shell.set_status(&mut tui.scene, &window.id, Some(status)); }
        }
    }

    fn clear_daemon_link(&mut self, tui: &mut Tui) {
        self.link.connection = None;
        self.link.receiving_sessions = false;
        self.link.attach_unseen = None;
        self.link.attach_roster_confirmed = false;
        self.clear_observed_readiness(tui);
        for window in &mut self.windows { window.pane.follow_session_end = false; }
        let queued = self.effects.len();
        self.effects.retain(|effect| !matches!(effect, super::windows::Effect::OpenReady(_)));
        if self.effects.len() != queued && self.opening_url.is_none() && self.notice.as_deref() == Some(self.opening_notice().as_str()) {
            self.notice = Some(self.text().open_unavailable.as_str().into());
        }
        self.link.launch_epoch = None;
        let actions = std::mem::take(&mut self.link.task_actions);
        if !actions.is_empty() {
            let detail = self.text().task_action_unknown.as_str().to_owned();
            for (_, target) in actions { self.record_task_action_failure(target, &detail); }
        }
        self.link.archive_request |= std::mem::take(&mut self.link.archive_restore);
        for intent in self.link.stops.values_mut() { intent.confirmed = false; intent.sent = false; }
        for start in self.link.sent_starts.values_mut() {
            if matches!(start.state, LaunchState::StopObserved | LaunchState::StopSent) { start.state = LaunchState::StopPending; }
        }
        self.link.replaying.clear();
        self.link.replay_subscribed.clear();
        self.link.pending_unsubscribes.clear();
        self.fleet.clear();
        self.agent_jobs_current = false;
        self.agent_jobs_aged = 0;
        self.agent_jobs_age_check = None;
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
