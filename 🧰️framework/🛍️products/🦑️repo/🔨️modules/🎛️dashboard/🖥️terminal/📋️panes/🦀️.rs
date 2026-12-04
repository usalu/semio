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
pub enum RowAction { None, Files, NewTask, Settings, Help, Refresh, CancelDiscovery, Session(String), OpenReady(String), CancelOpenReady, Language, Appearance, Terminology, Renderer, Layout, SaveScope, Diagnostics, Diagnostic(usize), EditKeymap, EditPrefix, Editor(dashboard_keymap_editor::Action), CancelPreference, Back, FleetOrigin(String) }

/// 🪧️ The rows of one list window and where the selection and the visible slice are.
#[derive(Default)]
pub struct Pane {
    pub(super) filter: Filter,
    pub rows: Vec<(String, RowAction)>,
    pub selected: usize,
    pub offset: usize,
    pub page: usize,
    fleet_projection: Option<super::fleet::FleetProjection>,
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
    pub(super) fn matches(&self, fields: &[&str]) -> bool {
        if !self.active() { return true; }
        let fields = fields.iter().map(|value| value.to_lowercase()).collect::<Vec<_>>();
        self.terms.iter().all(|term| fields.iter().any(|field| field.contains(term)))
    }
}

impl Pane {
    fn reveal(&mut self) {
        let page = self.page.max(1);
        self.offset = self.offset.min(self.rows.len().saturating_sub(page));
        if self.selected < self.offset { self.offset = self.selected; } else if self.selected >= self.offset + page { self.offset = self.selected + 1 - page; }
    }

    pub fn select(&mut self, delta: isize) {
        self.selected = (self.selected as isize + delta).clamp(0, self.rows.len().saturating_sub(1) as isize) as usize;
        self.reveal();
    }

    pub fn current(&self) -> Option<&RowAction> { self.rows.get(self.selected).map(|(_, action)| action) }

    fn first_result(&self) -> Option<usize> {
        self.rows.iter().position(|(_, action)| matches!(action, RowAction::Session(_) | RowAction::FleetOrigin(_)))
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
        tui.set_focus(Some(window.list));
        self.refresh_pane(tui, index);
        true
    }

    pub(super) fn change_filter(&mut self, tui: &mut Tui, index: usize, mut value: String) {
        const MAX_BYTES: usize = 256;
        if value.len() > MAX_BYTES { value.truncate(semio_ui_tui_core::text::boundary_at_or_before(&value, MAX_BYTES)); }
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
                for session in self.sessions.values() {
                    let rendered = self.session_row(session);
                    if !filter.matches(&[&rendered, &session.session_id, &session.command.label.subject, &session.command.cmd]) { continue; }
                    rows.push((rendered, RowAction::Session(session.session_id.clone())));
                    if let Some(url) = dashboard_cli::browser::ready_url(session.status, session.ready_url.as_deref()) { rows.push((format!("  {}: {url}", text.action_open_ready.as_str()), RowAction::OpenReady(session.session_id.clone()))); }
                }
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

    fn session_row(&self, session: &dashboard_wire::ipc::SessionInfo) -> String {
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
        let label = &session.command.label;
        let name = if label.verb.is_empty() && label.subject.is_empty() { session.command.cmd.clone() } else { dashboard_labels::tab_text(label, self.locale, 48) };
        format!("{name}   {}{code}", word.as_str())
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
        let rows = (fleet_projection.is_none() || fleet_projection != window.pane.fleet_projection)
            .then(|| self.pane_rows(index, area.width));
        let age = rows.is_none().then(|| self.fleet_observation_age(index)).flatten();
        let page = usize::from(area.height).max(1);
        let window = &mut self.windows[index];
        if let Some(rows) = rows {
            let keep = window.pane.current().cloned();
            window.pane.rows = rows;
            window.pane.fleet_projection = fleet_projection;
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
        window.pane.reveal();
        let (offset, selected) = (window.pane.offset, window.pane.selected);
        let items: Vec<String> = window.pane.rows.iter().skip(offset).take(page).map(|(text, _)| text.clone()).collect();
        let statuses: Vec<Option<semio_ui_tui_core::theme::Status>> = window.pane.rows.iter().skip(offset).take(page).map(|(_, action)| match action { RowAction::Session(id) => self.sessions.get(id).map(Self::status_of), _ => None }).collect();
        let dims: Vec<bool> = self.windows[index].pane.rows.iter().skip(offset).take(page).map(|(_, action)| self.fleet_marks(action).1).collect();
        let statuses: Vec<Option<semio_ui_tui_core::theme::Status>> = statuses.into_iter().zip(self.windows[index].pane.rows.iter().skip(offset).take(page)).map(|(status, (_, action))| status.or(self.fleet_marks(action).0)).collect();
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
