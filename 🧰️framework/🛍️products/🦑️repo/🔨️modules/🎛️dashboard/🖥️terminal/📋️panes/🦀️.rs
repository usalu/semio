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
pub enum RowAction { None, Files, NewTask, Settings, Help, Refresh, CancelDiscovery, Session(String), AgentJob(String), OpenReady(String), CancelOpenReady, Language, Appearance, Terminology, Renderer, Layout, SaveScope, Diagnostics, Diagnostic(usize), EditKeymap, EditPrefix, Editor(dashboard_keymap_editor::Action), CancelPreference, Back, FleetOrigin(String) }

/// 🪧️ The rows of one list window and where the selection and the visible slice are.
#[derive(Default)]
pub struct Pane {
    pub(super) filter: Filter,
    pub rows: Vec<(String, RowAction)>,
    pub selected: usize,
    pub offset: usize,
    pub page: usize,
    pub(super) follow_session_end: bool,
    fleet_projection: Option<super::fleet::FleetProjection>,
    tasks_projection: Option<TasksProjection>,
    session_search: Option<SessionSearch>,
}

struct SessionSearch {
    key: (u64, ui_locale::Locale, u16),
    fields: Vec<String>,
}

#[derive(PartialEq, Eq)]
struct TasksProjection {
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
pub(super) struct Filter { query: String, original: Option<String>, terms: Vec<String> }

impl Filter {
    pub(super) fn editing(&self) -> bool { self.original.is_some() }
    fn set(&mut self, query: String) {
        self.terms = query.split_whitespace().map(str::to_lowercase).collect();
        self.query = query;
    }
    pub(super) fn active(&self) -> bool { !self.terms.is_empty() }
    pub(super) fn matches(&self, fields: &[&str]) -> bool { self.matches_with(fields, |_| None) }

    fn matches_with(&self, fields: &[&str], select: impl Fn(&str) -> Option<bool>) -> bool {
        if !self.active() { return true; }
        let fields = fields.iter().map(|value| value.to_lowercase()).collect::<Vec<_>>();
        self.terms.iter().all(|term| select(term).unwrap_or_else(|| fields.iter().any(|field| field.contains(term))))
    }
}

impl Pane {
    fn reveal(&mut self) {
        let page = self.page.max(1);
        self.offset = self.offset.min(self.rows.len().saturating_sub(page));
        if self.selected < self.offset { self.offset = self.selected; } else if self.selected >= self.offset + page { self.offset = self.selected + 1 - page; }
    }

    pub fn select(&mut self, delta: isize) {
        self.follow_session_end = false;
        self.selected = (self.selected as isize + delta).clamp(0, self.rows.len().saturating_sub(1) as isize) as usize;
        self.reveal();
    }

    pub(super) fn select_last(&mut self, follow_session_end: bool) {
        self.selected = self.rows.len().saturating_sub(1);
        self.follow_session_end = follow_session_end;
        self.reveal();
    }

    pub fn current(&self) -> Option<&RowAction> { self.rows.get(self.selected).map(|(_, action)| action) }

    fn first_result(&self) -> Option<usize> {
        self.rows.iter().position(|(_, action)| matches!(action, RowAction::Session(_) | RowAction::AgentJob(_) | RowAction::FleetOrigin(_)))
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

    pub(super) fn can_filter_rows(&self, index: usize) -> bool {
        match self.windows.get(index).map(|window| &window.body) { Some(Body::Overview) => true, Some(Body::Fleet(view)) => view.drill.is_none(), _ => false }
    }

    pub(super) fn edit_filter(&mut self, tui: &mut Tui, index: usize) {
        if !self.can_filter_rows(index) { return; }
        let window = &mut self.windows[index];
        if window.pane.filter.editing() { return; }
        window.pane.follow_session_end = false;
        window.pane.filter.original = Some(window.pane.filter.query.clone());
        self.refresh_pane(tui, index);
        tui.set_focus(self.windows[index].input);
    }

    pub(super) fn close_filter(&mut self, tui: &mut Tui, index: usize, cancel: bool) -> bool {
        let window = &mut self.windows[index];
        let filter = &mut window.pane.filter;
        if let Some(original) = filter.original.take() {
            if cancel { filter.set(original); }
        } else if cancel && filter.active() { filter.set(String::new()); }
        else { return false; }
        window.pane.follow_session_end = false;
        tui.set_focus(Some(window.list));
        self.refresh_pane(tui, index);
        true
    }

    pub(super) fn change_filter(&mut self, tui: &mut Tui, index: usize, mut value: String) {
        const MAX_BYTES: usize = 256;
        if value.len() > MAX_BYTES { value.truncate(semio_ui_tui_core::text::boundary_at_or_before(&value, MAX_BYTES)); }
        self.windows[index].pane.follow_session_end = false;
        self.windows[index].pane.filter.set(value);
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
                    let matches = filter.terms.iter().all(|term| {
                        if let Some(wanted) = term.strip_prefix("worker=") {
                            super::fleet::requested_test(session).is_some_and(|(worker, _)| worker.eq_ignore_ascii_case(wanted))
                        } else {
                            search.is_some_and(|index| index.fields[position].contains(term))
                        }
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
                    let status = match job.status {
                        Status::Running if recent => text.status_running.as_str().into(),
                        Status::Running => text.agent_job_unseen.as_str().into(),
                        Status::Finished => text.exit_code.fill(&[("code", &job.exit_code.unwrap_or_default().to_string())]).into_string(),
                        Status::Cancelled => text.agent_job_cancelled.as_str().into(),
                        Status::FailedToStart => text.agent_job_failed_start.as_str().into(),
                        Status::OutcomeUnavailable => text.agent_job_unsettled.as_str().into(),
                    };
                    let rendered = text.agent_job_line.fill(&[("tool", &job.tool), ("agent", &job.agent), ("status", &status), ("updates", &job.updates.to_string())]).into_string();
                    if filter.matches(&[&rendered, &job.id]) { rows.push((rendered, RowAction::AgentJob(job.id.clone()))); }
                }
                if rows.len() > start { rows.insert(start, (text.agent_jobs_title.as_str().into(), RowAction::None)); }
                if rows.is_empty() { rows.push((text.filter_no_matches.as_str().into(), RowAction::None)); }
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
        self.windows.iter().any(|window| {
            let area = tui.scene.rect(window.list);
            matches!(window.body, Body::Overview) && area.width > 0 && area.height > 0 &&
                tui.scene.lineage(window.list).iter().all(|id| tui.scene.node(*id).visible) &&
                window.pane.rows.iter().skip(window.pane.offset).take(window.pane.page).any(|(_, action)|
                    matches!(action, RowAction::Session(id) if self.sessions.get(id).is_some_and(|session| session.status.live() && session.started_ms != 0 && session.pid.is_some())))
        })
    }

    fn session_row(&self, session: &dashboard_wire::ipc::SessionInfo, requested_test: Option<(&str, &str)>, width: u16) -> String {
        let text = self.text();
        let word = match session.status {
            SessionStatus::Pending => text.status_pending,
            SessionStatus::Running if session.ready_url.is_some() => text.status_ready,
            SessionStatus::Running => text.status_running,
            SessionStatus::Stopping => text.status_stopping,
            SessionStatus::Exited => text.status_exited,
            SessionStatus::Failed => text.status_failed,
            SessionStatus::Interrupted => text.status_interrupted,
            SessionStatus::TimedOut => text.status_timed_out,
        };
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
        rows.push((text.help_terminal.as_str().into(), RowAction::None));
        rows.push((text.help_customize.as_str().into(), RowAction::None));
        rows
    }

    /// 🔁️ Recomputes the rows of every list window and paints the visible slice.
    pub fn refresh_panes(&mut self, tui: &mut Tui) { for index in 0..self.windows.len() { self.refresh_pane(tui, index); } }

    pub fn refresh_pane(&mut self, tui: &mut Tui, index: usize) {
        if !matches!(self.windows[index].body, Body::Overview | Body::Settings | Body::Help | Body::Diagnostics | Body::KeymapEditor(_) | Body::Fleet(_)) { return; }
        let text = self.text();
        let filterable = self.can_filter_rows(index);
        let window = &self.windows[index];
        if let Some(input) = window.input {
            let filter = &window.pane.filter;
            let visible = filterable && (filter.active() || filter.editing());
            let placeholder = (if matches!(window.body, Body::Overview) { text.filter_tasks } else { text.filter_fleet }).as_str();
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
        let changed = match (&fleet_projection, &tasks_projection) {
            (Some(projection), _) => window.pane.fleet_projection.as_ref() != Some(projection),
            (_, Some(projection)) => window.pane.tasks_projection.as_ref() != Some(projection),
            _ => true,
        };
        if let Some(projection) = &tasks_projection {
            let key = (projection.sessions, projection.locale, projection.width);
            let needs_search = window.pane.filter.terms.iter().any(|term| !term.starts_with("worker="));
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
            window.pane.rows = rows;
            window.pane.fleet_projection = fleet_projection;
            window.pane.tasks_projection = tasks_projection;
            let restored = keep.filter(|action| *action != RowAction::None).and_then(|action| window.pane.rows.iter().position(|(_, candidate)| *candidate == action));
            let origin = if let Body::Fleet(view) = &mut window.body {
                view.back_to.as_ref().and_then(|origin| window.pane.rows.iter().position(|(_, candidate)| matches!(candidate, RowAction::FleetOrigin(id) if id == origin))).inspect(|_| { view.back_to = None; })
            } else { None };
            window.pane.selected = origin.or(restored).or_else(|| if window.pane.filter.active() { window.pane.first_result() } else { None }).unwrap_or_else(|| window.pane.selected.min(window.pane.rows.len().saturating_sub(1)));
        } else if let Some((position, age)) = age {
            if let Some((line, _)) = window.pane.rows.get_mut(position) { *line = age; }
        }
        if window.pane.filter.active() && matches!(window.pane.current(), None | Some(RowAction::None)) {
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

    /// 👆️ Performs what the selected row of a list window stands for.
    pub fn activate_row(&mut self, tui: &mut Tui, index: usize) {
        let Some(action) = self.windows[index].pane.current().cloned() else { return };
        match action {
            RowAction::Diagnostics=>self.set_body(tui,index,Kind::Diagnostics,None),
            RowAction::FleetOrigin(_)=>{self.fleet_input(tui,index,&super::launcher::Input::Activate);}
            RowAction::Diagnostic(event)=>if let Some(failure)=self.diagnostics.get(event){self.effects.push(super::windows::Effect::Copy(failure.display(self.text())));},
            RowAction::EditKeymap|RowAction::EditPrefix=>{self.set_body(tui,index,Kind::KeymapEditor,None);if action==RowAction::EditPrefix{if let Body::KeymapEditor(editor)=&mut self.windows[index].body{editor.begin(dashboard_keymap_editor::Target::Prefix);}}}
            RowAction::Editor(action)=>self.editor_action(tui,index,action),
            RowAction::CancelPreference=>{if let Some(job)=&self.saving_preferences{job.cancel.store(true,std::sync::atomic::Ordering::Release);}self.notice=Some(self.text().prefs_cancel_requested.as_str().into());}
            RowAction::None => {}
            RowAction::Files => self.open_files(tui),
            RowAction::NewTask => self.set_body(tui, index, Kind::Launcher, None),
            RowAction::Settings => self.set_body(tui, index, Kind::Settings, None),
            RowAction::Help => self.set_body(tui, index, Kind::Help, None),
            RowAction::Back => self.set_body(tui, index, Kind::Overview, None),
            RowAction::Refresh => self.refresh_inventory(),
            RowAction::CancelDiscovery => self.cancel_inventory(),
            RowAction::Session(id) => self.reveal_session(tui, &id),
            RowAction::AgentJob(_) => self.notice = Some(self.text().agent_job_owner_controls.as_str().into()),
            RowAction::OpenReady(id) => self.request_open_ready(&id),
            RowAction::CancelOpenReady => self.cancel_open_ready(),
            RowAction::Language => self.queue_preference(Change { language: Some(if self.preferences.language.as_deref() == Some("en") { "de" } else { "en" }.into()), ..Default::default() }),
            RowAction::Appearance => self.queue_preference(Change { appearance: Some(if self.light { "dark" } else { "light" }.into()), ..Default::default() }),
            RowAction::Terminology => self.queue_preference(Change { terminology: Some(if self.preferences.terminology == "native" { "reuse" } else { "native" }.into()), ..Default::default() }),
            RowAction::Renderer => self.queue_preference(Change { renderer: Some(match self.preferences.renderer.as_str() { "react" => "wgpu-wasm", "wgpu-wasm" => "wgpu-native", _ => "react" }.into()), ..Default::default() }),
            RowAction::Layout => self.queue_preference(Change { layout: Some(match self.preferences.layout.as_str() { "tabs" => "columns", "columns" => "rows", _ => "tabs" }.into()), ..Default::default() }),
            RowAction::SaveScope => { self.shared_preferences = !self.shared_preferences; self.refresh_pane(tui, index); }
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

    /// 📥️ Folds a durable preference event into the live view: language, appearance, keymap and launchers.
    pub fn adopt_preference(&mut self, tui: &mut Tui, change: &Change) {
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
// #endregion 🔖️Preferences

/// ⏱️ Returns the process lifetime without inventing timestamps for pending or incomplete sessions.
fn task_elapsed_seconds(session: &dashboard_wire::ipc::SessionInfo, now: u64) -> Option<u64> {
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
