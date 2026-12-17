//! 📋️ The list windows: the task overview, the settings and the keyboard help. Every row carries the
//! action activating it performs, so a row is never recognized by its text.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/⚙️preferences/🦀️.rs

use super::windows::{Body, Dashboard, Kind};
use dashboard_preferences::Change;
use dashboard_preferences::keymap::{Scope, SEND_PREFIX};
use dashboard_wire::ipc::SessionStatus;
use semio_ui_tui_engine::Tui;
use semio_ui_tui_widgets::widget::WidgetState;

/// 🎬️ What activating a row does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowAction { None, Files, NewTask, Settings, Help, Refresh, CancelDiscovery, Session(String), AgentJob(String), OpenReady(String), CancelOpenReady, Language, Appearance, Terminology, Renderer, Layout, SaveScope, Diagnostics, Diagnostic(usize), EditKeymap, EditPrefix, Editor(dashboard_keymap_editor::Action), CancelPreference, Back, FleetOrigin(String), Ticket(String), Goal(String), Claim(String, String), Conflict(usize), AgentSession(String) }

/// 🪧️ The rows of one list window and where the selection and the visible slice are.
#[derive(Default)]
pub struct Pane {
    pub filter: Filter,
    pub rows: Vec<(String, RowAction)>,
    pub selected: usize,
    pub offset: usize,
    pub page: usize,
    pub follow_session_end: bool,
    fleet_projection: Option<super::fleet::FleetProjection>,
    fleet_worker: Option<String>,
    removed_task: bool,
    plane_projection: Option<super::plane::PlaneProjection>,
    tasks_projection: Option<TasksProjection>,
    session_search: Option<SessionSearch>,
}

pub struct SessionSearch {
    key: (u64, ui_locale::Locale, u16),
    fields: Vec<String>,
}

#[derive(PartialEq, Eq)]
pub struct TasksProjection {
    sessions: u64,
    agent_jobs: u64,
    agent_jobs_current: bool,
    agent_jobs_aged: usize,
    discovering: bool,
    opening_url: bool,
    locale: ui_locale::Locale,
    width: u16,
    query: String,
}

#[derive(Default)]
pub struct Filter { query: String, original: Option<String>, terms: Vec<String> }

impl Filter {
    pub fn editing(&self) -> bool { self.original.is_some() }
    pub fn set(&mut self, query: String) {
        self.terms = query.split_whitespace().map(str::to_lowercase).collect();
        self.query = query;
    }
    pub fn active(&self) -> bool { !self.terms.is_empty() }
    pub fn matches(&self, fields: &[&str]) -> bool { self.matches_with(fields, |_| None) }

    fn matches_with(&self, fields: &[&str], select: impl Fn(&str) -> Option<bool>) -> bool {
        if !self.active() { return true; }
        let fields = fields.iter().map(|value| value.to_lowercase()).collect::<Vec<_>>();
        self.terms.iter().all(|term| select(term).unwrap_or_else(|| fields.iter().any(|field| field.contains(term))))
    }
}

enum TaskTerm<'a> {
    Status(&'a str),
    Worker(&'a str),
    Text(&'a str),
}

impl<'a> TaskTerm<'a> {
    fn parse(term: &'a str) -> Self {
        match term.split_once('=') {
            Some(("status", value)) => Self::Status(value),
            Some(("worker", value)) => Self::Worker(value),
            _ => Self::Text(term),
        }
    }
}

impl super::fleet::RowFilter for Filter {
    fn active(&self) -> bool { Filter::active(self) }
    fn matches(&self, fields: &[&str]) -> bool { Filter::matches(self, fields) }
}

impl Pane {
    fn reveal(&mut self) {
        let page = self.page.max(1);
        self.offset = self.offset.min(self.rows.len().saturating_sub(page));
        if self.selected < self.offset { self.offset = self.selected; } else if self.selected >= self.offset + page { self.offset = self.selected + 1 - page; }
    }

    pub fn select_row(&mut self, mut position: usize) {
        if self.removed_task {
            if position == 0 { return; }
            self.removed_task = false;
            self.rows.remove(0);
            self.tasks_projection = None;
            position -= 1;
        }
        self.follow_session_end = false;
        self.fleet_worker = None;
        self.selected = position.min(self.rows.len().saturating_sub(1));
        self.reveal();
    }

    pub fn select(&mut self, delta: isize) {
        self.select_row(self.selected.saturating_add_signed(delta));
    }

    pub fn select_last(&mut self, follow_session_end: bool) {
        self.select_row(self.rows.len().saturating_sub(1));
        self.follow_session_end = follow_session_end;
    }

    fn set_filter(&mut self, query: String) {
        if self.filter.query != query {
            self.fleet_worker = None;
            self.fleet_projection = None;
            self.removed_task = false;
            self.filter.set(query);
        }
    }

    fn restore_fleet_worker(&mut self, origin: Option<String>) -> Option<usize> {
        if let Some(origin) = origin { self.fleet_worker = Some(origin); }
        let worker = self.fleet_worker.as_ref()?;
        if let Some(position) = self.rows.iter().position(|(_, action)| matches!(action, RowAction::FleetOrigin(origin) if origin == worker)) {
            self.fleet_worker = None;
            return Some(position);
        }
        Some(self.first_result().unwrap_or(1).saturating_sub(1))
    }

    pub fn current(&self) -> Option<&RowAction> { self.rows.get(self.selected).map(|(_, action)| action) }

    pub fn hold_removed_task(&mut self, session_id: &str) {
        if matches!(self.current(), Some(RowAction::Session(id) | RowAction::OpenReady(id)) if id == session_id) {
            self.removed_task = true;
            self.follow_session_end = false;
            self.tasks_projection = None;
        }
    }

    fn restore_selection(&self, action: Option<&RowAction>) -> Option<usize> {
        let action = action.filter(|candidate| **candidate != RowAction::None)?;
        self.rows.iter().position(|(_, candidate)| candidate == action).or_else(|| {
            let RowAction::OpenReady(id) = action else { return None };
            self.rows.iter().position(|(_, candidate)| matches!(candidate, RowAction::Session(session) if session == id))
        })
    }

    fn first_result(&self) -> Option<usize> {
        self.rows.iter().position(|(_, action)| matches!(action, RowAction::Session(_) | RowAction::AgentJob(_) | RowAction::FleetOrigin(_) | RowAction::Ticket(_) | RowAction::Goal(_) | RowAction::Claim(..) | RowAction::AgentSession(_)))
    }
}

pub struct PreferenceJob { pub receiver:std::sync::mpsc::Receiver<(Change,std::io::Result<u64>)>, pub cancel:std::sync::Arc<std::sync::atomic::AtomicBool> }

impl Dashboard {
    pub fn record_failure(&mut self,failure:dashboard_feedback::Failure) {
        self.notice=Some(failure.display(self.text()));self.diagnostics.push(failure);
    }

    pub fn record_io(&mut self,operation:dashboard_feedback::Operation,error:std::io::Error) {
        self.record_failure(dashboard_feedback::Failure::io(operation,error));
    }

    pub fn editor_action(&mut self,tui:&mut Tui,index:usize,action:dashboard_keymap_editor::Action) {
        use dashboard_keymap_editor::{Action,Target};
        if action==Action::Cancel {self.set_body(tui,index,Kind::Settings,None);return;}
        if action==Action::Save {
            if self.saving_preferences.is_some(){self.notice=Some(self.text().prefs_busy.as_str().into());return;}
            let result=match &self.windows[index].body{Body::KeymapEditor(editor)=>editor.change(),_=>return};
            match result{
                Ok(Some(change))=>{self.queue_preference(change);self.set_body(tui,index,Kind::Settings,None);}
                Ok(None)=>self.set_body(tui,index,Kind::Settings,None),
                Err(problem)=>if let Body::KeymapEditor(editor)=&mut self.windows[index].body{editor.problem=Some(problem);}
            }
        }else if let Body::KeymapEditor(editor)=&mut self.windows[index].body{
            match action{
                Action::Edit(target)=>editor.begin(target),
                Action::Add(id)=>{let index=editor.bindings.get(&id).map_or(0,Vec::len);editor.begin(Target::Alias(id,index));}
                Action::Remove(id,index)=>if let Some(keys)=editor.bindings.get_mut(&id){if keys.len()>1&&index<keys.len(){keys.remove(index);}},
                Action::Reset(id)=>editor.reset(Some(&id)),
                Action::ResetAll=>editor.reset(None),
                Action::Save|Action::Cancel=>{}
            }
        }
        self.refresh_pane(tui,index);
    }

    pub fn editor_key(&mut self,tui:&mut Tui,index:usize,key:&semio_ui_tui_core::event::KeyEvent)->bool {
        use semio_ui_tui_core::event::{Key,mods};
        let Body::KeymapEditor(editor)=&mut self.windows[index].body else{return false};
        if editor.editing.is_none(){return false;}
        match key.key{
            Key::Esc=>{editor.editing=None;editor.problem=None;}
            Key::Enter=>if let Err(problem)=editor.commit(){editor.problem=Some(problem);},
            Key::Backspace=>{editor.input.pop();}
            Key::Char('u') if key.mods&mods::CTRL!=0=>editor.input.clear(),
            Key::Char(c) if key.mods&(mods::CTRL|mods::ALT)==0=>editor.push(&c.to_string()),
            _=>{}
        }
        self.refresh_pane(tui,index);true
    }

    pub fn can_filter_rows(&self, index: usize) -> bool {
        match self.windows.get(index).map(|window| &window.body) { Some(Body::Overview) => true, Some(Body::Fleet(view)) => view.drill.is_none(), Some(Body::Tickets(view)) => view.detail.is_none(), Some(Body::Goals(_) | Body::Claims(_) | Body::Agents) => true, _ => false }
    }

    pub fn edit_filter(&mut self, tui: &mut Tui, index: usize) {
        if !self.can_filter_rows(index) { return; }
        let window = &mut self.windows[index];
        if window.pane.filter.editing() { return; }
        window.pane.follow_session_end = false;
        window.pane.filter.original = Some(window.pane.filter.query.clone());
        self.refresh_pane(tui, index);
        tui.set_focus(self.windows[index].input);
    }

    pub fn close_filter(&mut self, tui: &mut Tui, index: usize, cancel: bool) -> bool {
        let window = &mut self.windows[index];
        if let Some(original) = window.pane.filter.original.take() {
            if cancel { window.pane.set_filter(original); }
        } else if cancel && window.pane.filter.active() { window.pane.set_filter(String::new()); }
        else { return false; }
        window.pane.follow_session_end = false;
        tui.set_focus(Some(window.list));
        self.refresh_pane(tui, index);
        true
    }

    pub fn change_filter(&mut self, tui: &mut Tui, index: usize, mut value: String) {
        const MAX_BYTES: usize = 256;
        if value.len() > MAX_BYTES { value.truncate(semio_ui_tui_core::text::boundary_at_or_before(&value, MAX_BYTES)); }
        self.windows[index].pane.follow_session_end = false;
        self.windows[index].pane.set_filter(value);
        self.refresh_pane(tui, index);
    }

    fn pane_rows(&self, index: usize, width:u16) -> Vec<(String, RowAction)> {
        let text = self.text();
        match &self.windows[index].body {
            Body::Overview => {
                let mut rows = vec![(text.action_show_files.as_str().into(), RowAction::Files), (text.row_new_task.as_str().into(), RowAction::NewTask), (text.row_settings.as_str().into(), RowAction::Settings), (text.row_keyboard.as_str().into(), RowAction::Help), (text.row_refresh.as_str().into(), RowAction::Refresh), (text.diagnostics_title.as_str().into(),RowAction::Diagnostics)];
                if self.inventory.is_some() { rows.push((text.row_cancel_discovery.as_str().into(), RowAction::CancelDiscovery)); }
                if self.sessions.is_empty() { rows.push((text.row_no_tasks.as_str().into(), RowAction::None)); }
                if self.opening_url.is_some() { rows.push((text.action_cancel_open_ready.as_str().into(), RowAction::CancelOpenReady)); }
                let filter = &self.windows[index].pane.filter;
                if filter.active() { rows.clear(); }
                let search = self.windows[index].pane.session_search.as_ref();
                for (position, session) in self.sessions.values().enumerate() {
                    let matches = filter.terms.iter().all(|term| match TaskTerm::parse(term) {
                        TaskTerm::Status(wanted) => self.session_status(session).0 == wanted,
                        TaskTerm::Worker(wanted) => super::fleet::requested_test(session)
                            .is_some_and(|(worker, _)| worker.eq_ignore_ascii_case(wanted)),
                        TaskTerm::Text(term) => search.is_some_and(|index| index.fields[position].contains(term)),
                    });
                    if !matches { continue; }
                    rows.push((String::new(), RowAction::Session(session.session_id.clone())));
                    if let Some(url) = dashboard_cli::browser::ready_url(session.status, session.ready_url.as_deref()) { rows.push((format!("  {}: {url}", text.action_open_ready.as_str()), RowAction::OpenReady(session.session_id.clone()))); }
                }
                let start = rows.len();
                let now = dashboard_wire::ipc::now_ms();
                for observed in &self.agent_jobs {
                    use dashboard_wire::agent_jobs::{POLICY, Status};
                    let job = &observed.job;
                    let recent = self.agent_jobs_current && now.saturating_sub(observed.observed_ms) < POLICY.observation_stale_ms;
                    let (key, status) = match job.status {
                        Status::Running if recent => ("running", text.status_running.as_str().into()),
                        Status::Running => ("unobserved", text.agent_job_unseen.as_str().into()),
                        Status::Finished => ("finished", text.exit_code.fill(&[("code", &job.exit_code.unwrap_or_default().to_string())]).into_string()),
                        Status::Cancelled => ("cancelled", text.agent_job_cancelled.as_str().into()),
                        Status::FailedToStart => ("failed_to_start", text.agent_job_failed_start.as_str().into()),
                        Status::OutcomeUnavailable => ("outcome_unavailable", text.agent_job_unsettled.as_str().into()),
                    };
                    let rendered = text.agent_job_line.fill(&[("tool", &job.tool), ("agent", &job.agent), ("status", &status), ("updates", &job.updates.to_string())]).into_string();
                    if filter.matches_with(&[&rendered, &job.id], |term| match TaskTerm::parse(term) {
                        TaskTerm::Status(wanted) => Some(key == wanted),
                        TaskTerm::Worker(_) => Some(false),
                        TaskTerm::Text(_) => None,
                    }) {
                        rows.push((rendered, RowAction::AgentJob(job.id.clone())));
                    }
                }
                if rows.len() > start { rows.insert(start, (text.agent_jobs_title.as_str().into(), RowAction::None)); }
                if rows.is_empty() { rows.push((text.filter_no_matches.as_str().into(), RowAction::None)); }
                if self.windows[index].pane.removed_task { rows.insert(0, (text.stop_expired.as_str().into(), RowAction::None)); }
                rows
            }
            Body::Settings => {
                let scope = if self.shared_preferences { text.scope_workspace } else { text.scope_local };
                let setting = |name: &str, value: &str, action: RowAction| (format!("{name}: {value}"), action);
                vec![
                    setting(text.setting_language.as_str(), self.preferences.language.as_deref().expect("resolved dashboard language"), RowAction::Language),
                    setting(text.setting_appearance.as_str(), &self.preferences.appearance, RowAction::Appearance),
                    setting(text.setting_terminology.as_str(), &self.preferences.terminology, RowAction::Terminology),
                    setting(text.setting_renderer.as_str(), &self.preferences.renderer, RowAction::Renderer),
                    setting(text.setting_layout.as_str(), &self.preferences.layout, RowAction::Layout),
                    setting(text.setting_scope.as_str(), scope.as_str(), RowAction::SaveScope),
                    setting(text.setting_prefix.as_str(), &self.keymap.prefix().label(), RowAction::EditPrefix),
                    (text.keymap_bindings.as_str().into(),RowAction::EditKeymap),
                    (text.keymap_cancel_save.as_str().into(),RowAction::CancelPreference),
                    (text.row_back.as_str().into(), RowAction::Back),
                ].into_iter().filter(|(_,action)|*action!=RowAction::CancelPreference||self.saving_preferences.is_some()).collect()
            }
            Body::Help => self.help_rows(),
            Body::Fleet(_) => self.fleet_rows(index, width),
            Body::Tickets(_) | Body::Goals(_) | Body::Claims(_) | Body::Agents => self.plane_rows(index, width),
            Body::KeymapEditor(editor)=>editor.rows(text).into_iter().map(|(label,action)|(label,RowAction::Editor(action))).collect(),
            Body::Diagnostics=>{
                let mut rows=vec![(text.diagnostics_hint.as_str().into(),RowAction::None)];
                for (index,failure) in self.diagnostics.events().enumerate().rev(){
                    let mut line=String::new();
                    for cluster in semio_ui_tui_core::text::clusters(&failure.display(text)){
                        if cluster=="\n"||semio_ui_tui_core::text::display_width(&(line.clone()+cluster))>width.max(1){if !line.is_empty(){rows.push((std::mem::take(&mut line),RowAction::Diagnostic(index)));}}
                        if cluster!="\n"{line.push_str(cluster);}
                    }
                    if !line.is_empty(){rows.push((line,RowAction::Diagnostic(index)));}
                }
                if self.diagnostics.len()==0{rows.push((text.diagnostics_empty.as_str().into(),RowAction::None));}
                rows.push((text.row_back.as_str().into(),RowAction::Back));rows
            },
            _ => Vec::new(),
        }
    }

    /// ⏱️ Repaints visible live task ages without waking hidden or finished views.
    pub fn tick_task_elapsed(&self, tui: &Tui) -> bool {
        if self.plane.any_loading() { return true; }
        self.windows.iter().any(|window| {
            let area = tui.scene.rect(window.list);
            matches!(window.body, Body::Overview) && area.width > 0 && area.height > 0 &&
                tui.scene.lineage(window.list).iter().all(|id| tui.scene.node(*id).visible) &&
                window.pane.rows.iter().skip(window.pane.offset).take(window.pane.page).any(|(_, action)|
                    matches!(action, RowAction::Session(id) if self.sessions.get(id).is_some_and(|session| session.status.live() && session.started_ms != 0 && session.pid.is_some())))
        })
    }

    fn session_status(&self, session: &dashboard_wire::ipc::SessionInfo) -> (&'static str, ui_locale::LabelText) {
        let text = self.text();
        match session.status {
            SessionStatus::Pending => ("pending", text.status_pending),
            SessionStatus::Running if dashboard_cli::browser::ready_url(session.status, session.ready_url.as_deref()).is_some() => ("ready", text.status_ready),
            SessionStatus::Running => ("running", text.status_running),
            SessionStatus::Stopping => ("stopping", text.status_stopping),
            SessionStatus::Exited => ("exited", text.status_exited),
            SessionStatus::Failed => ("failed", text.status_failed),
            SessionStatus::Interrupted => ("interrupted", text.status_interrupted),
            SessionStatus::TimedOut => ("timed_out", text.status_timed_out),
        }
    }

    fn session_row(&self, session: &dashboard_wire::ipc::SessionInfo, requested_test: Option<(&str, &str)>, width: u16) -> String {
        let text = self.text();
        let (_, word) = self.session_status(session);
        let code = session.code.map(|code| format!(" · {}", text.exit_code.fill(&[("code", &code.to_string())]).as_str())).unwrap_or_default();
        let elapsed = task_elapsed_seconds(session, dashboard_wire::ipc::now_ms()).map(|seconds| format!(" · {}", text.task_elapsed.fill(&[("seconds", &seconds.to_string())]).as_str())).unwrap_or_default();
        let label = &session.command.label;
        let name = if label.verb.is_empty() && label.subject.is_empty() { session.command.cmd.clone() } else { dashboard_labels::tab_text(label, self.locale, 48) };
        if let Some((worker, file)) = requested_test {
            use semio_ui_tui_core::text::{display_width, elide_middle};
            let requested = text.task_requested_worker.fill(&[("worker", worker)]);
            let mut row = format!("{requested} · {}{code}{elapsed} · {name}", word.as_str());
            let room = width.saturating_sub(display_width(&row).saturating_add(5));
            if room > 0 {
                row.push_str(" · ");
                row.push_str(&elide_middle(file, room, (room / 2).min(18)));
            }
            row
        } else {
            format!("{name}   {}{code}{elapsed}", word.as_str())
        }
    }

    fn help_rows(&self) -> Vec<(String, RowAction)> {
        let text = self.text();
        let mut rows: Vec<(String, RowAction)> = Vec::new();
        let sections = [(Scope::Prefix, text.help_prefix.fill(&[("prefix", &self.keymap.prefix().label())]).into_string()), (Scope::Window, text.help_window.as_str().to_string()), (Scope::View, text.help_view.as_str().to_string())];
        for (scope, heading) in sections {
            rows.push((heading, RowAction::None));
            for action in self.keymap.actions(scope) {
                let keys = self.keymap.keys_label(scope, &action).unwrap_or_default();
                let keys = if scope == Scope::Prefix && action != SEND_PREFIX { keys.strip_prefix(&format!("{} ", self.keymap.prefix().label())).unwrap_or(&keys).to_string() } else { keys };
                rows.push((format!("  {keys:<16} {}", text.action(&action)), RowAction::None));
            }
        }
        for hint in [text.help_task_filter, text.help_task_filter_status, text.help_agent_filter_status] {
            rows.extend(hint.as_str().lines().map(|line| (line.into(), RowAction::None)));
        }
        rows.push((text.help_terminal.as_str().into(), RowAction::None));
        rows.push((text.help_customize.as_str().into(), RowAction::None));
        rows
    }

    /// 🔁️ Recomputes the rows of every list window and paints the visible slice.
    pub fn refresh_panes(&mut self, tui: &mut Tui) { for index in 0..self.windows.len() { self.refresh_pane(tui, index); } }

    pub fn refresh_pane(&mut self, tui: &mut Tui, index: usize) {
        if !matches!(self.windows[index].body, Body::Overview | Body::Settings | Body::Help | Body::Diagnostics | Body::KeymapEditor(_) | Body::Fleet(_) | Body::Tickets(_) | Body::Goals(_) | Body::Claims(_) | Body::Agents) { return; }
        let text = self.text();
        let filterable = self.can_filter_rows(index);
        let window = &self.windows[index];
        if let Some(input) = window.input {
            let filter = &window.pane.filter;
            let visible = filterable && (filter.active() || filter.editing());
            let placeholder = (match window.body { Body::Overview => text.filter_tasks, Body::Tickets(_) => text.filter_tickets, Body::Goals(_) => text.filter_goals, Body::Claims(_) => text.filter_claims, Body::Agents => text.filter_agents, _ => text.filter_fleet }).as_str();
            if tui.scene.node(input).visible != visible { tui.scene.node_mut(input).set_visible(visible); }
            if matches!(&tui.scene.node(input).content, semio_ui_tui_frame::scene::NodeContent::Widget(WidgetState::Input(state)) if state.value != filter.query || state.placeholder != placeholder) {
                if let Some(WidgetState::Input(state)) = tui.scene.node_mut(input).widget() {
                    state.placeholder = placeholder.into();
                    if state.value != filter.query { state.set_value(filter.query.clone()); }
                }
            }
        }
        let area = tui.scene.rect(window.list);
        let fleet_projection = self.fleet_projection(index, &window.pane.filter.query, area.width);
        let tasks_projection = matches!(window.body, Body::Overview).then(|| TasksProjection {
            sessions: self.sessions.revision(),
            agent_jobs: self.agent_jobs_revision,
            agent_jobs_current: self.agent_jobs_current,
            agent_jobs_aged: self.agent_jobs_aged,
            discovering: self.inventory.is_some(),
            opening_url: self.opening_url.is_some(),
            locale: self.locale,
            width: area.width,
            query: window.pane.filter.query.clone(),
        });
        let plane_projection = self.plane_projection(index, &window.pane.filter.query, area.width);
        let changed = match (&fleet_projection, &tasks_projection) {
            _ if plane_projection.is_some() => window.pane.plane_projection != plane_projection,
            (Some(projection), _) => window.pane.fleet_projection.as_ref() != Some(projection),
            (_, Some(projection)) => window.pane.tasks_projection.as_ref() != Some(projection),
            _ => true,
        };
        if let Some(projection) = &tasks_projection {
            let key = (projection.sessions, projection.locale, projection.width);
            let needs_search = window.pane.filter.terms.iter().any(|term| matches!(TaskTerm::parse(term), TaskTerm::Text(_)));
            if needs_search && window.pane.session_search.as_ref().is_none_or(|search| search.key != key) {
                let fields = self.sessions.values().map(|session| {
                    let requested = super::fleet::requested_test(session);
                    let mut fields = self.session_row(session, requested, area.width);
                    let file = requested.map_or("", |(_, file)| file);
                    fields.reserve(session.session_id.len() + session.command.label.subject.len() + session.command.cmd.len() + file.len() + 4);
                    for value in [session.session_id.as_str(), &session.command.label.subject, &session.command.cmd, file] {
                        fields.push(' ');
                        fields.push_str(value);
                    }
                    if fields.is_ascii() { fields.make_ascii_lowercase(); fields } else { fields.to_lowercase() }
                }).collect();
                self.windows[index].pane.session_search = Some(SessionSearch { key, fields });
            } else if !needs_search && window.pane.session_search.as_ref().is_some_and(|search| search.key != key) {
                self.windows[index].pane.session_search = None;
            }
        }
        let rows = changed.then(|| self.pane_rows(index, area.width));
        let age = rows.is_none().then(|| self.fleet_observation_age(index)).flatten();
        let page = usize::from(area.height).max(1);
        let window = &mut self.windows[index];
        if let Some(rows) = rows {
            let keep = window.pane.current().cloned();
            let previous_fleet = window.pane.fleet_projection.is_some();
            window.pane.rows = rows;
            window.pane.fleet_projection = fleet_projection;
            window.pane.plane_projection = plane_projection;
            window.pane.tasks_projection = tasks_projection;
            let restored = window.pane.restore_selection(keep.as_ref());
            let fleet = match &mut window.body {
                Body::Fleet(view) if view.drill.is_none() && (restored.is_none() || view.back_to.is_some()) => {
                    let origin = view.back_to.take().or(match keep {
                        Some(RowAction::FleetOrigin(origin)) if previous_fleet => Some(origin),
                        _ => None,
                    });
                    window.pane.restore_fleet_worker(origin)
                }
                _ => None,
            };
            window.pane.selected = if window.pane.removed_task { 0 } else {
                fleet.or(restored).or_else(|| if window.pane.filter.active() { window.pane.first_result() } else { None }).unwrap_or_else(|| window.pane.selected.min(window.pane.rows.len().saturating_sub(1)))
            };
        } else if let Some((position, age)) = age {
            if let Some((line, _)) = window.pane.rows.get_mut(position) { *line = age; }
        }
        if !window.pane.removed_task && window.pane.fleet_worker.is_none() && window.pane.filter.active()
            && matches!(window.pane.current(), None | Some(RowAction::None)) {
            if let Some(first) = window.pane.first_result() { window.pane.selected = first; }
        }
        window.pane.page = page;
        if window.pane.follow_session_end {
            window.pane.select_last(self.link.receiving_sessions);
        } else {
            window.pane.reveal();
        }
        let (offset, selected) = (window.pane.offset, window.pane.selected);
        let visible = self.windows[index].pane.rows.iter().skip(offset).take(page);
        let mut items = Vec::with_capacity(page);
        let mut statuses = Vec::with_capacity(page);
        let mut dims = Vec::with_capacity(page);
        for (text, action) in visible {
            let (item, status, dim) = match action {
                RowAction::FleetOrigin(origin) => self.fleet_worker_row(index, origin, text),
                RowAction::Session(id) => {
                    let session = self.sessions.get(id);
                    let item = if text.is_empty() || session.is_some_and(|row| row.status.live()) {
                        session.map(|row| self.session_row(row, super::fleet::requested_test(row), area.width)).unwrap_or_default()
                    } else { text.clone() };
                    (item, session.map(Self::status_of), false)
                }
                RowAction::Ticket(_) | RowAction::Goal(_) | RowAction::Conflict(_) | RowAction::AgentSession(_) => (text.clone(), self.plane_status(action), false),
                _ => (text.clone(), None, false),
            };
            items.push(item);
            statuses.push(status);
            dims.push(dim);
        }
        let visible = self.windows[index].pane.rows.iter_mut().skip(offset).take(page);
        for ((text, action), item) in visible.zip(&items) {
            if matches!(action, RowAction::FleetOrigin(_) | RowAction::Session(_)) && text.is_empty() { text.clone_from(item); }
        }
        let node = self.windows[index].list;
        let unchanged = matches!(&tui.scene.node(node).content, semio_ui_tui_frame::scene::NodeContent::Widget(WidgetState::List(list)) if list.items == items && list.selected == selected - offset && list.statuses == statuses && list.dimmed == dims);
        if unchanged { return; }
        if let Some(WidgetState::List(list)) = tui.scene.node_mut(node).widget() {
            list.marks = vec![false; items.len()];
            list.items = items;
            list.statuses = statuses;
            list.dimmed = dims;
            list.selected = selected - offset;
            list.offset = 0;
        }
    }

}

// #region 🔖️Preferences
impl Dashboard {
    /// 💾️ Publishes one preference event off the UI thread; the projection follows when it is durable.
    pub fn queue_preference(&mut self, change: Change) {
        if self.saving_preferences.is_some() { self.notice = Some(self.text().prefs_busy.as_str().into()); return; }
        let path = if self.shared_preferences { dashboard_preferences::shared_path(&self.root) } else { self.preference_path.clone() };
        let (sender, receiver) = std::sync::mpsc::channel();
        let cancel=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let writer_cancel=cancel.clone();
        std::thread::spawn(move || { let result = dashboard_preferences::append_cancellable(&path, &change,&writer_cancel); let _ = sender.send((change, result)); });
        self.saving_preferences = Some(PreferenceJob{receiver,cancel});
        self.notice = Some(self.text().prefs_saving.as_str().into());
    }

}
// #endregion 🔖️Preferences

/// ⏱️ Returns the process lifetime without inventing timestamps for pending or incomplete sessions.
pub fn task_elapsed_seconds(session: &dashboard_wire::ipc::SessionInfo, now: u64) -> Option<u64> {
    if session.started_ms == 0 || session.pid.is_none() { return None; }
    let end = if session.status.live() { now } else { session.ended_ms? };
    end.checked_sub(session.started_ms).map(|ms| ms / 1000)
}

#[cfg(test)]
mod elapsed_tests {
    use super::*;

    #[test]
    fn process_age_matches_neutral_lifecycle_cases() {
        for line in include_str!("🧬️elapsed.tsv").lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let status = match fields[0] {
                "pending" => SessionStatus::Pending, "running" => SessionStatus::Running,
                "stopping" => SessionStatus::Stopping, "exited" => SessionStatus::Exited,
                "failed" => SessionStatus::Failed, "interrupted" => SessionStatus::Interrupted,
                _ => panic!("unknown status"),
            };
            let number = |value: &str| value.parse::<u64>().ok();
            let session = dashboard_wire::ipc::SessionInfo {
                status, pid: (status != SessionStatus::Failed && status != SessionStatus::Pending).then_some(1), started_ms: number(fields[1]).unwrap(), ended_ms: number(fields[2]), ..Default::default()
            };
            assert_eq!(task_elapsed_seconds(&session, number(fields[3]).unwrap()), number(fields[4]));
        }
    }
}
