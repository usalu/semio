//! 🗂️ The control-plane windows for human developers: Tickets (open and closed, by goal, one ticket in detail), Goals (the goal
//! forest), Claims (who edits what) and Agent sessions. Each window is a list whose rows are a pure function of what was read, so
//! the same data renders the same text on every terminal; every state is written as a word next to its symbol. The data is read
//! in process off the UI thread, can be cancelled, and is read again when its sources change or a started task ends. Starting
//! anything goes through the launcher, so the daemon's spawn path is the only way work begins.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/📊️fleet/🦀️.rs
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🏛️repo-domain/🦀️.rs

use super::launcher::Input;
use super::panes::RowAction;
use super::windows::{Body, Dashboard, Kind, Place};
use dashboard_labels::DashboardLabels;
use semio_ui_tui_core::theme::{GlyphSet, Status};
use semio_ui_tui_engine::Tui;
use semio_ui_tui_terminal::backend::Waker;
use std::collections::BTreeSet;
use semio_framework_filesystem_folder_watch as folder_watch;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;
use std::time::Instant;

use semio_framework_repo_dashboard_plane_read as read;

pub use read::{AgentRow, ClaimRow, Claims, Conflict, Domain, Work};


// #region 🔖️Views
/// 🔭️ Which tickets the Tickets window lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TicketScope { #[default] Open, Closed, All }

impl TicketScope {
    fn next(self) -> Self { match self { Self::Open => Self::Closed, Self::Closed => Self::All, Self::All => Self::Open } }
    fn matches(self, status: &str) -> bool { match self { Self::Open => status == "open", Self::Closed => status == "closed", Self::All => true } }
    fn label(self, text: &DashboardLabels) -> &'static str { (match self { Self::Open => text.plane_scope_open, Self::Closed => text.plane_scope_closed, Self::All => text.plane_scope_all }).as_str() }
}

/// 🎫️ What one Tickets window shows: the scope, the grouping and the ticket it has open in detail.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TicketsView { pub scope: TicketScope, pub by_goal: bool, pub detail: Option<String> }

/// 🎯️ What one Goals window shows: the folded goals and whether closed goals are listed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GoalsView { pub collapsed: BTreeSet<String>, pub show_closed: bool }

/// 🏷️ What one Claims window shows: claims by path or grouped by the agent holding them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClaimsView { pub by_agent: bool }
// #endregion 🔖️Views

// #region 🔖️State
pub struct Job<T> { receiver: Receiver<Result<T, String>>, cancel: Arc<AtomicBool>, started: Instant }

/// 📦️ One source's latest value, the read in flight and why a new read is wanted.
pub struct Slot<T> { value: Option<T>, error: Option<String>, job: Option<Job<T>>, stale: bool, cancelled: bool }

impl<T> Default for Slot<T> { fn default() -> Self { Self { value: None, error: None, job: None, stale: false, cancelled: false } } }

impl<T: Send + 'static> Slot<T> {
    fn cancel(&mut self) { if let Some(job) = self.job.take() { job.cancel.store(true, Ordering::Release); self.cancelled = true; } }

    fn start(&mut self, waker: Option<Waker>, read: impl FnOnce(&AtomicBool) -> Result<T, String> + Send + 'static) {
        let (sender, receiver) = std::sync::mpsc::sync_channel(1);
        let cancel = Arc::new(AtomicBool::new(false));
        let worker = Arc::clone(&cancel);
        self.stale = false;
        self.cancelled = false;
        let spawned = std::thread::Builder::new().name("dashboard plane".into()).spawn(move || {
            let result = read(&worker);
            if !worker.load(Ordering::Acquire) && sender.send(result).is_ok() { if let Some(waker) = waker { waker.wake(); } }
        });
        match spawned { Ok(_) => self.job = Some(Job { receiver, cancel, started: Instant::now() }), Err(error) => self.error = Some(error.to_string()) }
    }

    fn poll(&mut self) -> bool {
        let Some(job) = &self.job else { return false };
        let result = match job.receiver.try_recv() { Ok(result) => result, Err(TryRecvError::Empty) => return false, Err(TryRecvError::Disconnected) => Err("the reader stopped".into()) };
        self.job = None;
        match result { Ok(value) => { self.value = Some(value); self.error = None; } Err(error) => self.error = Some(error) }
        true
    }

    fn feed(&mut self, value: T) { self.value = Some(value); self.error = None; self.job = None; self.stale = false; }

    fn seconds(&self) -> Option<u64> { self.job.as_ref().map(|job| job.started.elapsed().as_secs()) }
}

/// 👀️ One folder watch per source an open window shows, each told apart by the domain it feeds; dropping a watch unsubscribes it.
pub struct Watches { running: [Option<folder_watch::Watch>; 3], changes: Arc<AtomicU8> }

impl Watches {
    fn new() -> Self { Self { running: [None, None, None], changes: Arc::new(AtomicU8::new(0)) } }

    fn sync(&mut self, wanted: u8, root: &std::path::Path, waker: &Option<Waker>) {
        for domain in Domain::ALL {
            let slot = &mut self.running[domain as usize];
            if wanted & domain.bit() == 0 { *slot = None; continue; }
            if slot.is_some() { continue; }
            let (changes, waker) = (Arc::downgrade(&self.changes), waker.clone());
            *slot = Some(read::watch(domain, root, move || {
                if changes.upgrade().is_some_and(|pending| pending.fetch_or(domain.bit(), Ordering::Release) == 0) {
                    if let Some(waker) = &waker { waker.wake(); }
                }
            }));
        }
    }
}

/// 🗂️ What the dashboard knows for the control-plane windows: the three sources and the watch that tells when one changed.
pub struct Plane {
    work: Slot<Work>,
    claims: Slot<Claims>,
    agents: Slot<Vec<AgentRow>>,
    watches: Watches,
    revision: u64,
    pub enabled: bool,
}

impl Default for Plane { fn default() -> Self { Self { work: Slot::default(), claims: Slot::default(), agents: Slot::default(), watches: Watches::new(), revision: 0, enabled: true } } }

impl Plane {
    pub fn work(&self) -> Option<&Work> { self.work.value.as_ref() }
    pub fn claims(&self) -> Option<&Claims> { self.claims.value.as_ref() }
    pub fn agents(&self) -> Option<&[AgentRow]> { self.agents.value.as_deref() }
    pub fn loading(&self, domain: Domain) -> bool { match domain { Domain::Work => self.work.job.is_some(), Domain::Claims => self.claims.job.is_some(), Domain::Agents => self.agents.job.is_some() } }
    pub fn any_loading(&self) -> bool { Domain::ALL.into_iter().any(|domain| self.loading(domain)) }
    pub fn invalidate(&mut self) { self.work.stale = true; self.claims.stale = true; self.agents.stale = true; }

    fn mark(&mut self, domain: Domain) { match domain { Domain::Work => self.work.stale = true, Domain::Claims => self.claims.stale = true, Domain::Agents => self.agents.stale = true } }
}

pub fn domain_of(body: &Body) -> Option<Domain> {
    match body { Body::Tickets(_) | Body::Goals(_) => Some(Domain::Work), Body::Claims(_) => Some(Domain::Claims), Body::Agents => Some(Domain::Agents), _ => None }
}

/// 🔑️ The inputs to one control-plane row projection, independent of cursor, scroll offset and focus.
#[derive(PartialEq, Eq)]
pub struct PlaneProjection { revision: u64, locale: ui_locale::Locale, glyphs: GlyphSet, width: u16, query: String, view: String }
// #endregion 🔖️State

// #region 🔖️Loading
impl Dashboard {
    fn plane_wanted(&self) -> u8 { self.windows.iter().filter_map(|window| domain_of(&window.body)).fold(0, |mask, domain| mask | domain.bit()) }

    /// 🔄️ Starts what the open windows need, cancels what no window needs any more and runs each watch only while a window shows its source.
    pub fn sync_plane(&mut self) {
        if !self.plane.enabled { return; }
        let wanted = self.plane_wanted();
        let (root, waker) = (self.root.clone(), self.waker.clone());
        let plane = &mut self.plane;
        plane.watches.sync(wanted, &root, &waker);
        macro_rules! sync { ($slot:expr, $domain:expr, $read:expr) => {{
            let slot = &mut $slot;
            if wanted & $domain.bit() == 0 { slot.cancel(); slot.stale = true; }
            else if slot.job.is_none() && (slot.stale || (slot.value.is_none() && slot.error.is_none() && !slot.cancelled)) { let root = root.clone(); slot.start(waker.clone(), move |cancel| ($read)(&root, cancel)); }
        }}; }
        sync!(plane.work, Domain::Work, |root: &std::path::Path, cancel: &AtomicBool| read::read_work(root, cancel).ok_or_else(|| "cancelled".to_string()));
        sync!(plane.claims, Domain::Claims, |root: &std::path::Path, _: &AtomicBool| read::read_claims(root));
        sync!(plane.agents, Domain::Agents, |root: &std::path::Path, _: &AtomicBool| Ok(read::read_agents(root)));
    }

    /// 📥️ Takes what the readers finished and which sources the watch saw change; true when a window must repaint.
    pub fn poll_plane(&mut self, tui: &mut Tui) -> bool {
        let changes = self.plane.watches.changes.swap(0, Ordering::AcqRel);
        let mut changed = changes != 0;
        for domain in Domain::ALL { if changes & domain.bit() != 0 { self.plane.mark(domain); } }
        changed |= self.plane.work.poll() | self.plane.claims.poll() | self.plane.agents.poll();
        if changed { self.plane.revision = self.plane.revision.wrapping_add(1); self.sync_plane(); self.refresh_panes(tui); }
        changed
    }

    pub fn feed_work(&mut self, tui: &mut Tui, work: Work) { self.plane.work.feed(work); self.plane_fed(tui); }
    pub fn feed_claims(&mut self, tui: &mut Tui, claims: Claims) { self.plane.claims.feed(claims); self.plane_fed(tui); }
    pub fn feed_agents(&mut self, tui: &mut Tui, agents: Vec<AgentRow>) { self.plane.agents.feed(agents); self.plane_fed(tui); }

    fn plane_fed(&mut self, tui: &mut Tui) { self.plane.revision = self.plane.revision.wrapping_add(1); self.refresh_panes(tui); }

    fn plane_slot_state(&self, domain: Domain) -> (bool, Option<&str>, Option<u64>, bool) {
        let plane = &self.plane;
        match domain {
            Domain::Work => (plane.work.value.is_some(), plane.work.error.as_deref(), plane.work.seconds(), plane.work.cancelled),
            Domain::Claims => (plane.claims.value.is_some(), plane.claims.error.as_deref(), plane.claims.seconds(), plane.claims.cancelled),
            Domain::Agents => (plane.agents.value.is_some(), plane.agents.error.as_deref(), plane.agents.seconds(), plane.agents.cancelled),
        }
    }

    pub fn plane_projection(&self, index: usize, query: &str, width: u16) -> Option<PlaneProjection> {
        let window = self.windows.get(index)?;
        let domain = domain_of(&window.body)?;
        let view = match &window.body { Body::Tickets(view) => format!("{view:?}"), Body::Goals(view) => format!("{view:?}"), Body::Claims(view) => format!("{view:?}"), _ => String::new() };
        let (_, error, seconds, cancelled) = self.plane_slot_state(domain);
        Some(PlaneProjection { revision: self.plane.revision, locale: self.locale, glyphs: self.glyphs, width, query: query.into(), view: format!("{view}{error:?}{seconds:?}{cancelled}") })
    }
}
// #endregion 🔖️Loading

// #region 🔖️Rows
pub fn age(milliseconds: u64, text: &DashboardLabels) -> String {
    let seconds = milliseconds / 1000;
    if seconds < 60 { format!("{seconds} {}", text.plane_unit_second.as_str()) } else if seconds < 3600 { format!("{} {}", seconds / 60, text.plane_unit_minute.as_str()) } else { format!("{} {}", seconds / 3600, text.plane_unit_hour.as_str()) }
}

pub fn status_word(status: &str, text: &DashboardLabels) -> String {
    match status { "open" => text.plane_open.as_str().into(), "closed" => text.plane_closed.as_str().into(), "live" => text.plane_live.as_str().into(), "idle" => text.plane_idle.as_str().into(), other => other.into() }
}

pub fn glyph(unicode: bool, wide: &'static str, narrow: &'static str) -> &'static str { if unicode { wide } else { narrow } }

impl Dashboard {
    fn plane_notice(&self, domain: Domain, what: &str) -> Option<Vec<(String, RowAction)>> {
        let text = self.text();
        let (loaded, error, seconds, cancelled) = self.plane_slot_state(domain);
        if let Some(seconds) = seconds.filter(|_| !loaded) { return Some(vec![(text.plane_loading.fill(&[("what", what), ("seconds", &seconds.to_string())]).into_string(), RowAction::None)]); }
        if loaded { return None; }
        if let Some(error) = error { return Some(vec![(text.plane_failed.fill(&[("problem", error)]).into_string(), RowAction::None)]); }
        Some(vec![(if cancelled { text.plane_cancelled.as_str() } else { text.plane_waiting.as_str() }.into(), RowAction::None)])
    }

    /// 🧾️ The rows of the control-plane window `index`.
    pub fn plane_rows(&self, index: usize, width: u16) -> Vec<(String, RowAction)> {
        let text = self.text();
        let filter = &self.windows[index].pane.filter;
        let unicode = self.glyphs == GlyphSet::Unicode;
        match &self.windows[index].body {
            Body::Tickets(view) => {
                if let Some(rows) = self.plane_notice(Domain::Work, text.plane_what_work.as_str()) { return rows; }
                let work = self.plane.work().expect("loaded work");
                if let Some(id) = &view.detail { return self.ticket_detail_rows(work, id, width); }
                let mut chosen: Vec<&dashboard_repo_domain::TicketEntry> = work.tickets.iter().filter(|ticket| view.scope.matches(&ticket.status) && filter.matches(&[&ticket.id, &ticket.title, &ticket.goal, &status_word(&ticket.status, text)])).collect();
                chosen.sort_by(|left, right| if view.by_goal { (&left.goal, std::cmp::Reverse(&left.id)).cmp(&(&right.goal, std::cmp::Reverse(&right.id))) } else { right.id.cmp(&left.id) });
                let mut rows = vec![(text.plane_tickets_head.fill(&[("scope", view.scope.label(text)), ("count", &chosen.len().to_string())]).into_string(), RowAction::None), (text.plane_tickets_keys.as_str().into(), RowAction::None)];
                let mut group: Option<&str> = None;
                for ticket in &chosen {
                    if view.by_goal && group != Some(ticket.goal.as_str()) {
                        group = Some(ticket.goal.as_str());
                        let title = work.goals.iter().find(|goal| goal.id == ticket.goal).map_or_else(|| text.plane_no_goal.as_str(), |goal| goal.title.as_str());
                        let name = if ticket.goal.is_empty() { text.plane_no_goal.as_str().to_string() } else { format!("{} · {title}", ticket.goal) };
                        rows.push((name, RowAction::Goal(ticket.goal.clone())));
                    }
                    let goal = if ticket.goal.is_empty() { text.plane_no_goal.as_str() } else { ticket.goal.as_str() };
                    let lead = if view.by_goal { "  " } else { "" };
                    rows.push((format!("{lead}{} {}  {}{}", status_word(&ticket.status, text), ticket.id, ticket.title, if view.by_goal { String::new() } else { format!("  {goal}") }), RowAction::Ticket(ticket.id.clone())));
                }
                if chosen.is_empty() { rows.push((text.plane_empty_tickets.as_str().into(), RowAction::None)); }
                rows
            }
            Body::Goals(view) => {
                if let Some(rows) = self.plane_notice(Domain::Work, text.plane_what_work.as_str()) { return rows; }
                let work = self.plane.work().expect("loaded work");
                let mut rows = vec![(text.plane_goals_head.fill(&[("count", &work.goals.len().to_string())]).into_string(), RowAction::None), (text.plane_goals_keys.as_str().into(), RowAction::None)];
                let mut hidden_below: Option<usize> = None;
                for (position, goal) in work.goals.iter().enumerate() {
                    if hidden_below.is_some_and(|depth| goal.depth > depth) { continue; }
                    hidden_below = None;
                    if goal.status == "closed" && !view.show_closed { hidden_below = Some(goal.depth); continue; }
                    let has_children = work.goals.get(position + 1).is_some_and(|next| next.depth > goal.depth);
                    let collapsed = view.collapsed.contains(&goal.id);
                    if collapsed { hidden_below = Some(goal.depth); }
                    let mark = if !has_children { "  " } else if collapsed { glyph(unicode, "\u{25b8} ", "+ ") } else { glyph(unicode, "\u{25be} ", "- ") };
                    let leaf = goal.id.rsplit('/').next().unwrap_or(&goal.id);
                    let due = if goal.due.is_empty() { String::new() } else { format!("  {}", goal.due) };
                    let line = format!("{}{mark}{leaf}  {}  {}{due}  {}", "  ".repeat(goal.depth), status_word(&goal.status, text), goal.title, text.plane_goal_tickets.fill(&[("open", &goal.open_tickets.to_string()), ("total", &goal.total_tickets.to_string())]).as_str());
                    if filter.matches(&[&goal.id, &goal.title, &goal.status]) { rows.push((line, RowAction::Goal(goal.id.clone()))); }
                }
                if rows.len() == 2 { rows.push((text.plane_empty_goals.as_str().into(), RowAction::None)); }
                rows
            }
            Body::Claims(view) => {
                if let Some(rows) = self.plane_notice(Domain::Claims, text.plane_what_claims.as_str()) { return rows; }
                let claims = self.plane.claims().expect("loaded claims");
                let mut rows = vec![(text.plane_claims_head.fill(&[("count", &claims.rows.len().to_string())]).into_string(), RowAction::None), (text.plane_claims_keys.as_str().into(), RowAction::None)];
                if let Some(access) = &claims.skipped { rows.push((text.plane_store_skipped.fill(&[("reason", &read::skipped_text(access, self.locale.as_str()))]).into_string(), RowAction::None)); }
                let mut chosen: Vec<&ClaimRow> = claims.rows.iter().filter(|claim| filter.matches(&[&claim.path, &claim.agent, claim.ticket.as_deref().unwrap_or_default(), claim.note.as_deref().unwrap_or_default()])).collect();
                if view.by_agent { chosen.sort_by(|left, right| (&left.agent, &left.path).cmp(&(&right.agent, &right.path))); }
                let mut group: Option<&str> = None;
                for claim in &chosen {
                    if view.by_agent && group != Some(claim.agent.as_str()) { group = Some(claim.agent.as_str()); rows.push((claim.agent.clone(), RowAction::None)); }
                    let held = age(claims.at_ms.saturating_sub(claim.since_ms), text);
                    let ticket = claim.ticket.as_deref().map(|ticket| format!("  {ticket}")).unwrap_or_default();
                    let note = claim.note.as_deref().map(|note| format!("  {note}")).unwrap_or_default();
                    let line = if view.by_agent { format!("  {}  {held}{ticket}{note}", claim.path) } else { format!("{}  {}  {held}{ticket}{note}", claim.path, claim.agent) };
                    rows.push((line, RowAction::Claim(claim.agent.clone(), claim.path.clone())));
                }
                if chosen.is_empty() { rows.push((text.plane_empty_claims.as_str().into(), RowAction::None)); }
                if !claims.conflicts.is_empty() {
                    rows.push((text.plane_conflicts_head.fill(&[("count", &claims.conflicts.len().to_string())]).into_string(), RowAction::None));
                    for (position, conflict) in claims.conflicts.iter().enumerate() {
                        rows.push((text.plane_conflict.fill(&[("agent", &conflict.agent), ("path", &conflict.path), ("holder", &conflict.held_by), ("held", &conflict.held_path)]).into_string(), RowAction::Conflict(position)));
                    }
                }
                rows
            }
            Body::Agents => {
                if let Some(rows) = self.plane_notice(Domain::Agents, text.plane_what_agents.as_str()) { return rows; }
                let agents = self.plane.agents().expect("loaded agents");
                let mut rows = vec![(text.plane_agents_head.fill(&[("count", &agents.len().to_string())]).into_string(), RowAction::None), (text.plane_agents_keys.as_str().into(), RowAction::None)];
                for agent in agents.iter().filter(|agent| filter.matches(&[&agent.agent, &agent.session, &agent.client, &status_word(&agent.state, text)])) {
                    let seen = text.plane_seen.fill(&[("age", &age(agent.at_ms.saturating_sub(agent.last_seen_ms), text))]).into_string();
                    rows.push((format!("{}/{}  {}  {}  {seen}  {}%  {}", agent.agent, agent.session, agent.client, status_word(&agent.state, text), agent.share_basis_points / 100, agent.scopes.join(",")), RowAction::AgentSession(agent.session.clone())));
                }
                if rows.len() == 2 { rows.push((text.plane_empty_agents.as_str().into(), RowAction::None)); }
                rows
            }
            _ => Vec::new(),
        }
    }

    fn ticket_detail_rows(&self, work: &Work, id: &str, _width: u16) -> Vec<(String, RowAction)> {
        let text = self.text();
        let Some(ticket) = work.tickets.iter().find(|ticket| ticket.id == id) else { return vec![(text.plane_ticket_gone.fill(&[("id", id)]).into_string(), RowAction::None)] };
        let goal = if ticket.goal.is_empty() { text.plane_no_goal.as_str() } else { ticket.goal.as_str() };
        let mut rows = vec![
            (ticket.title.clone(), RowAction::None),
            (format!("{}: {}", text.plane_field_id.as_str(), ticket.id), RowAction::None),
            (format!("{}: {}", text.plane_field_status.as_str(), status_word(&ticket.status, text)), RowAction::None),
            (format!("{}: {goal}", text.plane_field_goal.as_str()), RowAction::None),
            (format!("{}: {}", text.plane_field_folder.as_str(), ticket.folder_path), RowAction::None),
            (text.plane_detail_keys.as_str().into(), RowAction::None),
            (text.plane_field_files.as_str().into(), RowAction::None),
        ];
        let files = read::ticket_folder_files(&ticket.folder_path);
        if files.is_empty() { rows.push((format!("  {}", text.plane_no_files.as_str()), RowAction::None)); }
        rows.extend(files.into_iter().map(|name| (format!("  {name}"), RowAction::None)));
        rows
    }

    /// 🚦️ The status symbol a control-plane row carries next to its word.
    pub fn plane_status(&self, action: &RowAction) -> Option<Status> {
        match action {
            RowAction::Ticket(id) => self.plane.work()?.tickets.iter().find(|ticket| &ticket.id == id).map(|ticket| if ticket.status == "open" { Status::Running } else { Status::Success }),
            RowAction::Goal(id) => self.plane.work()?.goals.iter().find(|goal| &goal.id == id).map(|goal| if goal.status == "open" { Status::Running } else { Status::Success }),
            RowAction::Conflict(_) => Some(Status::Warning),
            RowAction::AgentSession(id) => self.plane.agents()?.iter().find(|agent| &agent.session == id).map(|agent| match agent.state.as_str() { "live" => Status::Running, "idle" => Status::Waiting, _ => Status::Info }),
            _ => None,
        }
    }
}
// #endregion 🔖️Rows

// #region 🔖️Input
impl Dashboard {
    /// ⌨️ Keys of the control-plane windows; true when the key was one of them.
    pub fn plane_input(&mut self, tui: &mut Tui, index: usize, input: &Input) -> bool {
        let Some(domain) = domain_of(&self.windows[index].body) else { return false };
        if matches!(input, Input::Char('r')) { self.plane.mark(domain); self.sync_plane(); self.plane_fed(tui); return true; }
        if *input == Input::Back {
            if let Body::Tickets(view) = &mut self.windows[index].body { if view.detail.take().is_some() { return true; } }
            if self.plane_slot_state(domain).2.is_some() { match domain { Domain::Work => self.plane.work.cancel(), Domain::Claims => self.plane.claims.cancel(), Domain::Agents => self.plane.agents.cancel() } self.plane_fed(tui); return true; }
            return false;
        }
        let current = self.windows[index].pane.current().cloned();
        match (&mut self.windows[index].body, input) {
            (Body::Tickets(view), Input::Char('o')) => view.scope = view.scope.next(),
            (Body::Tickets(view), Input::Char('g')) => view.by_goal = !view.by_goal,
            (Body::Goals(view), Input::Char('o')) => view.show_closed = !view.show_closed,
            (Body::Claims(view), Input::Char('g')) => view.by_agent = !view.by_agent,
            (Body::Goals(view), Input::Left | Input::Right) => {
                let Some(RowAction::Goal(id)) = current else { return true };
                if matches!(input, Input::Left) { view.collapsed.insert(id); } else { view.collapsed.remove(&id); }
            }
            (Body::Tickets(_), Input::Char('n')) | (Body::Goals(_), Input::Char('n')) => {
                let goal = self.plane_selected_goal(index).unwrap_or_default();
                self.plane_command(tui, "repo:ticket.open", Some(("goal", goal)));
                return true;
            }
            (Body::Tickets(_), Input::Char('t')) => {
                let Some(id) = self.plane_selected_ticket(index) else { return true };
                let slug = id.rsplit('/').next().unwrap_or(&id).to_string();
                let launcher = self.create_window(tui, Kind::Launcher, Place::Preference);
                self.focus_window(tui, launcher);
                for character in slug.chars() { self.launcher_input(tui, launcher, Input::Char(character)); }
                return true;
            }
            (Body::Tickets(_), Input::Char('c')) => {
                let Some(id) = self.plane_selected_ticket(index) else { return true };
                let open = self.plane.work().and_then(|work| work.tickets.iter().find(|ticket| ticket.id == id)).is_some_and(|ticket| ticket.status == "open");
                if open { self.plane_command(tui, &format!("repo:ticket.close:{id}"), None); } else { self.plane_command(tui, &format!("repo:ticket.reopen:{id}"), Some(("prompt", String::new()))); }
                return true;
            }
            (Body::Tickets(view), Input::Activate) if view.detail.is_none() => {
                let Some(RowAction::Ticket(id)) = current else { return false };
                view.detail = Some(id);
            }
            _ => return false,
        }
        self.windows[index].pane.selected = 0;
        self.windows[index].pane.offset = 0;
        self.plane_fed(tui);
        true
    }

    fn plane_selected_ticket(&self, index: usize) -> Option<String> {
        if let Body::Tickets(TicketsView { detail: Some(id), .. }) = &self.windows[index].body { return Some(id.clone()); }
        match self.windows[index].pane.current() { Some(RowAction::Ticket(id)) => Some(id.clone()), _ => None }
    }

    fn plane_selected_goal(&self, index: usize) -> Option<String> {
        match self.windows[index].pane.current() {
            Some(RowAction::Goal(id)) if !id.is_empty() => Some(id.clone()),
            Some(RowAction::Ticket(id)) => self.plane.work()?.tickets.iter().find(|ticket| &ticket.id == id).map(|ticket| ticket.goal.clone()).filter(|goal| !goal.is_empty()),
            _ => None,
        }
    }

    /// 🚀️ Opens the launcher on one declared command, with one value of its form filled in; the daemon's spawn path starts it from there.
    fn plane_command(&mut self, tui: &mut Tui, command: &str, value: Option<(&str, String)>) {
        let known = self.registry.as_ref().is_some_and(|registry| registry.entries().iter().any(|entry| entry.id == command));
        if !known { self.notice = Some(self.text().plane_command_missing.fill(&[("command", command)]).into_string()); return; }
        let launcher = self.create_window(tui, Kind::Launcher, Place::Preference);
        if let (Body::Launcher(view), Some((parameter, value))) = (&mut self.windows[launcher].body, value) { view.open_with(command, parameter, value); } else if let Body::Launcher(view) = &mut self.windows[launcher].body { view.open_with(command, "", String::new()); }
        self.focus_window(tui, launcher);
    }

    /// 🔎️ Shows a control-plane window with its filter set to `query`.
    pub fn plane_show_filtered(&mut self, tui: &mut Tui, kind: Kind, query: &str, detail: Option<String>) {
        self.show(tui, kind);
        let index = self.focused_index(tui);
        if let Body::Tickets(view) = &mut self.windows[index].body { view.detail = detail; }
        self.windows[index].pane.filter.set(query.to_string());
        self.windows[index].pane.selected = 0;
        self.windows[index].pane.offset = 0;
        self.refresh_pane(tui, index);
    }

    /// 👆️ Performs what activating a control-plane row stands for.
    pub fn plane_activate(&mut self, tui: &mut Tui, action: RowAction) {
        match action {
            RowAction::Ticket(id) => { let index = self.focused_index(tui); if let Body::Tickets(view) = &mut self.windows[index].body { view.detail = Some(id); } self.windows[index].pane.selected = 0; self.refresh_pane(tui, index); }
            RowAction::Goal(id) => self.plane_show_filtered(tui, Kind::Tickets, &id, None),
            RowAction::Claim(agent, path) => {
                let ticket = self.plane.claims().and_then(|claims| claims.rows.iter().find(|claim| claim.agent == agent && claim.path == path)).and_then(|claim| claim.ticket.clone());
                match ticket { Some(ticket) => self.plane_show_filtered(tui, Kind::Tickets, "", Some(ticket)), None => self.notice = Some(self.text().plane_no_ticket.as_str().into()) }
            }
            RowAction::AgentSession(session) => {
                let agent = self.plane.agents().and_then(|agents| agents.iter().find(|row| row.session == session)).map(|row| row.agent.clone()).unwrap_or_default();
                self.plane_show_filtered(tui, Kind::Claims, &agent, None);
            }
            _ => {}
        }
    }
}
// #endregion 🔖️Input
