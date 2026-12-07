//! ⌨️ How input becomes behavior: keys are resolved through the declarative keymap into action ids,
//! pointer and paste events are routed through the engine's signals, and every action is one
//! method. A terminal that owns the keyboard sees every key except the prefix key.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/⚙️preferences/⌨️keymap/🔣️.json

use super::launcher::{Input, LauncherState, Outcome};
use super::windows::{Body, ContextMenu, Dashboard, Effect, Kind, LinkState, Place};
use dashboard_preferences::Change;
use dashboard_preferences::keymap::{KeyName, KeySpec, Scope};
use semio_ui_tui_engine::Tui;
use semio_ui_tui_core::event::{mods, Event, Key, KeyEvent, KeypadKey, MouseButton, MouseEvent, MouseKind};
use semio_ui_tui_frame::layout::{dock_window, Axis, reorder_stack_tab, resize_split, resize_window, zoom_window};
use semio_ui_tui_core::docking::{DockPlacement};
use semio_ui_tui_frame::scene::NodeId;
use semio_ui_tui_core::signal::WidgetSignal;
use semio_ui_tui_widgets::widget::WidgetState;

const GROW_STEP: f64 = 0.1;
const PREFIX_PATIENCE: std::time::Duration = std::time::Duration::from_secs(3);
const ARMED_FIRST: &[&str] = &["show-help", "new-task", "show-tasks", "split-right", "split-down", "next-window", "zoom", "close-window", "detach"];

/// 🎬️ One authored action table emits enum, ids and exact match parsing.
macro_rules! actions{($( $variant:ident => $id:literal ),+ $(,)?)=>{#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Action{$($variant),+} impl Action{pub fn id(self)->&'static str{match self{$(Self::$variant=>$id),+}}pub fn parse(id:&str)->Option<Self>{match id{$($id=>Some(Self::$variant)),+, _=>None}}}}}
actions!{
    InspectHistory => "inspect-history",
    ReconcileHistory => "reconcile-history",
    ArchiveHistory => "archive-history",
    NextHistoryPage => "next-history-page",
    InspectRecovery => "inspect-recovery",
    CreateFile => "create-file",
    CreateDirectory => "create-directory",
    RenameEntry => "rename-entry",
    RetainEntry => "retain-entry",
    ShowFiles => "show-files",
    SaveDocument => "save-document",
    ReloadDocument => "reload-document",
    DiscardDocument => "discard-document",
    CancelSource => "cancel-source",
    NewTask => "new-task",
    ShowTasks => "show-tasks",
    ShowSettings => "show-settings",
    ShowDiagnostics => "show-diagnostics",
    ShowFleet => "show-fleet",
    TestOnWorker => "test-on-worker",
    ShowHelp => "show-help",
    ShowHiddenTasks => "show-hidden-tasks",
    FilterRows => "filter-rows",
    SearchOutput => "search-output",
    RefreshCommands => "refresh-commands",
    CancelDiscovery => "cancel-discovery",
    RestartTask => "restart-task",
    StopTask => "stop-task",
    StopGroup => "stop-group",
    KillTask => "kill-task",
    OpenReady => "open-ready",
    CancelOpenReady => "cancel-open-ready",
    CopySelection => "copy-selection",
    ToggleInput => "toggle-input",
    ToggleAppearance => "toggle-appearance",
    ToggleLanguage => "toggle-language",
    NextWindow => "next-window",
    PreviousWindow => "previous-window",
    SplitDown => "split-down",
    SplitRight => "split-right",
    GrowWindow => "grow-window",
    ShrinkWindow => "shrink-window",
    Zoom => "zoom",
    CloseWindow => "close-window",
    Detach => "detach",
    Shutdown => "shutdown",
    CancelPrefix => "cancel-prefix",
    TabTopLeft => "tab-top-left",
    TabTopRight => "tab-top-right",
    TabBottomLeft => "tab-bottom-left",
    TabBottomRight => "tab-bottom-right",
    SendPrefix => "send-prefix",
    DockLeft => "dock-left",
    DockRight => "dock-right",
    DockTop => "dock-top",
    DockBottom => "dock-bottom",
    JoinWindow => "join-window",
    TabLeft => "tab-left",
    TabRight => "tab-right",
}

/// 🧩️ How a window takes input.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class { Files, Document, Launcher, Pane, Terminal }

fn class_of(body: &Body) -> Class {
    match body { Body::Files(_) => Class::Files, Body::Document(_) => Class::Document, Body::Launcher(_) => Class::Launcher, Body::Overview | Body::Settings | Body::Help | Body::Diagnostics | Body::KeymapEditor(_) | Body::Fleet(_) => Class::Pane, Body::Output { .. } => Class::Terminal }
}

/// 🚦️ Whether the dashboard goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow { Continue, Quit }

/// 📏️ The leading hints that fit whole beside a status that keeps a third of the row, and up to two thirds while a notice needs them (the footer draws ` key ` and `label ` per hint).
pub fn fit_hints(hints: Vec<semio_ui_tui_frame::chrome::KeyHint>, width: u16, notice_cells: u16) -> Vec<semio_ui_tui_frame::chrome::KeyHint> {
    let mut room = i32::from(width) - i32::from(notice_cells.saturating_add(1).clamp(width / 3, width / 3 * 2)) - 1;
    hints.into_iter().take_while(|hint| {
        room -= i32::from(semio_ui_tui_core::text::display_width(&hint.key)) + i32::from(semio_ui_tui_core::text::display_width(&hint.label)) + 3;
        room >= 0
    }).collect()
}

// #region 🔖️Keys
/// 🔑️ The keymap's spelling of a key event (a keypad key is spelled like the main block key it types); `None` for a combination no binding can name.
pub fn spec_of(event: &KeyEvent) -> Option<KeySpec> {
    let name = match event.key {
        Key::Char(c) => KeyName::Char(c),
        Key::Enter => KeyName::Named("enter".into()),
        Key::Esc => KeyName::Named("esc".into()),
        Key::Tab => KeyName::Named("tab".into()),
        Key::BackTab => KeyName::Named("backtab".into()),
        Key::Backspace => KeyName::Named("backspace".into()),
        Key::Delete => KeyName::Named("delete".into()),
        Key::Insert => KeyName::Named("insert".into()),
        Key::Up => KeyName::Named("up".into()),
        Key::Down => KeyName::Named("down".into()),
        Key::Left => KeyName::Named("left".into()),
        Key::Right => KeyName::Named("right".into()),
        Key::Home => KeyName::Named("home".into()),
        Key::End => KeyName::Named("end".into()),
        Key::PageUp => KeyName::Named("pageup".into()),
        Key::PageDown => KeyName::Named("pagedown".into()),
        Key::F(number) => KeyName::Named(format!("f{number}")),
        Key::Keypad(KeypadKey::Enter) => KeyName::Named("enter".into()),
        Key::Keypad(key) => KeyName::Char(key.character()),
    };
    let held = |flag: u8| event.mods & flag != 0;
    let spec = KeySpec { name, ctrl: held(mods::CTRL), alt: held(mods::ALT), shift: held(mods::SHIFT) };
    spec.clone().canonical().or_else(|_| KeySpec { shift: false, ..spec }.canonical()).ok()
}

/// 🎹️ The key event a keymap key stands for, used to send the prefix key itself to a terminal.
pub fn event_of(spec: &KeySpec) -> KeyEvent {
    let key = match &spec.name {
        KeyName::Char(c) => Key::Char(*c),
        KeyName::Named(name) => match name.as_str() {
            "enter" => Key::Enter, "esc" => Key::Esc, "tab" => Key::Tab, "backtab" => Key::BackTab, "backspace" => Key::Backspace, "delete" => Key::Delete, "insert" => Key::Insert,
            "up" => Key::Up, "down" => Key::Down, "left" => Key::Left, "right" => Key::Right, "home" => Key::Home, "end" => Key::End, "pageup" => Key::PageUp, "pagedown" => Key::PageDown,
            other => Key::F(other.trim_start_matches('f').parse().unwrap_or(1)),
        },
    };
    KeyEvent { key, mods: if spec.ctrl { mods::CTRL } else { 0 } | if spec.alt { mods::ALT } else { 0 } | if spec.shift { mods::SHIFT } else { 0 } }
}

fn input_of(action: &str) -> Option<Input> {
    Some(match action {
        "suggest-previous" => Input::SuggestPrevious, "suggest-next" => Input::SuggestNext, "suggest-accept" => Input::SuggestAccept, "suggest-refresh" => Input::SuggestRefresh, "suggest-cancel" => Input::SuggestCancel,
        "up" => Input::Up, "down" => Input::Down, "left" => Input::Left, "right" => Input::Right, "page-up" => Input::PageUp, "page-down" => Input::PageDown, "first" => Input::First, "last" => Input::Last, "delete-word" => Input::DeleteWord, "activate" => Input::Activate, "clear" => Input::Clear, "back" => Input::Back,
        _ => return None,
    })
}
// #endregion 🔖️Keys

// #region 🔖️Events
impl Dashboard {
    /// 🎮️ Routes one event; the only entry point of input, with or without a real terminal.
    pub fn handle(&mut self, tui: &mut Tui, event: &Event) -> Flow {
        if matches!(event, Event::Key(KeyEvent { key: Key::Esc, .. })) && tui.dragging_window() && tui.cancel_pointer() { return Flow::Continue; }
        match event {
            Event::Key(key) => self.on_key(tui, key),
            Event::Mouse(mouse) => { self.on_mouse(tui, event, mouse); Flow::Continue }
            Event::Paste(text) => { self.on_paste(tui, event, text); Flow::Continue }
            Event::Resize(_) | Event::FocusGained | Event::FocusLost => { let signals = tui.dispatch(event); self.on_signals(tui, signals); Flow::Continue }
            Event::Wake => Flow::Continue,
        }
    }

    fn on_key(&mut self, tui: &mut Tui, key: &KeyEvent) -> Flow {
        if !tui.overlays().is_empty() {
            let signals = tui.dispatch(&Event::Key(*key));
            self.on_signals(tui, signals);
            return if self.quit_requested { Flow::Quit } else { Flow::Continue };
        }
        let editor_index=self.focused_index(tui);
        if self.editor_key(tui,editor_index,key){return Flow::Continue;}
        let Some(spec) = spec_of(key) else { return self.pass_key(tui, key) };
        if let Some(chord) = self.escape_then_prefix(&spec) {
            if self.terminal_has_keyboard(tui) { let _ = self.pass_key(tui, &KeyEvent { key: Key::Esc, mods: 0 }); } else { self.view_key(tui, &KeyEvent { key: Key::Esc, mods: 0 }, &KeySpec { name: KeyName::Named("esc".into()), ctrl: false, alt: false, shift: false }); }
            return self.arm(chord);
        }
        if self.armed {
            self.armed = false;
            self.armed_at = None;
            self.notice = None;
            return match self.keymap.resolve(Scope::Prefix, &spec).map(str::to_string) {
                Some(id) => self.run_action(tui, &id).unwrap_or(Flow::Continue),
                None => { self.notice = Some(self.text().key_unbound.fill(&[("keys", &spec.label())]).into_string()); Flow::Continue }
            };
        }
        if self.keymap.is_prefix(&spec) { return self.arm(spec); }
        if self.windows.get(editor_index).is_some_and(|window| window.pane.filter.editing()) {
            let action = self.keymap.resolve(Scope::View, &spec).and_then(input_of);
            if matches!(action, Some(Input::Activate | Input::Back)) {
                self.close_filter(tui, editor_index, action == Some(Input::Back));
            } else {
                let signals = tui.dispatch(&Event::Key(*key));
                self.on_signals(tui, signals);
            }
            return Flow::Continue;
        }
        if self.terminal_has_keyboard(tui) { return self.pass_key(tui, key); }
        if self.windows.get(self.focused_index(tui)).is_some_and(|window| matches!(window.body, Body::Document(_))) && key.key == Key::Tab { self.view_key(tui, key, &spec); return Flow::Continue; }
        if let Some(flow) = self.keymap.resolve(Scope::Window, &spec).map(str::to_string).and_then(|id| self.run_action(tui, &id)) { return flow; }
        self.view_key(tui, key, &spec);
        Flow::Continue
    }

    fn arm(&mut self, _prefix: KeySpec) -> Flow {
        self.armed = true;
        self.armed_at = Some(std::time::Instant::now());
        self.notice = Some(self.text().key_armed.as_str().into());
        Flow::Continue
    }

    /// 🧲️ A terminal reports Esc followed at once by the prefix key as one Alt chord; when no binding owns that chord it was two key presses.
    fn escape_then_prefix(&self, spec: &KeySpec) -> Option<KeySpec> {
        if !spec.alt || self.keymap.prefix().alt { return None; }
        let plain = KeySpec { alt: false, ..spec.clone() };
        let owned = Scope::ALL.into_iter().any(|scope| self.keymap.resolve(scope, spec).is_some());
        (self.keymap.is_prefix(&plain) && !owned).then_some(plain)
    }

    /// ⏱️ Disarms the prefix when the next key did not come in time; true when the screen must change.
    pub fn expire_prefix(&mut self, now: std::time::Instant) -> bool {
        if self.armed && self.armed_at.is_some_and(|at| now.duration_since(at) >= PREFIX_PATIENCE) {
            self.armed = false;
            self.armed_at = None;
            self.notice = None;
            return true;
        }
        false
    }

    /// ⏳️ How long until the armed prefix gives up, if it is armed.
    pub fn prefix_wait(&self, now: std::time::Instant) -> Option<std::time::Duration> {
        self.armed_at.filter(|_| self.armed).map(|at| PREFIX_PATIENCE.saturating_sub(now.duration_since(at)))
    }

    fn pass_key(&mut self, tui: &mut Tui, key: &KeyEvent) -> Flow {
        let index = self.focused_index(tui);
        if let Some(node) = self.terminal_node(index) {
            let signal = tui.scene.node_mut(node).widget().and_then(|widget| widget.on_key(key));
            if let Some(signal) = signal { self.on_signals(tui, vec![(node, signal)]); }
        }
        Flow::Continue
    }

    fn view_key(&mut self, tui: &mut Tui, key: &KeyEvent, spec: &KeySpec) {
        let index = self.focused_index(tui);
        if let Some(input) = self.keymap.resolve(Scope::View, spec).filter(|action| action.starts_with("suggest-")).and_then(input_of) { if matches!(&self.windows[index].body, Body::Launcher(_)) { self.launcher_input(tui, index, input); } return; }
        if matches!(&self.windows[index].body, Body::Launcher(launcher) if launcher.editing()) && matches!(key.key, Key::Char(_) | Key::Backspace | Key::Delete | Key::Left | Key::Right | Key::Home | Key::End | Key::Keypad(_)) {
            let event = Event::Key(event_of(spec));
            let signals = tui.dispatch(&event);
            self.on_signals(tui, signals);
            return;
        }
        match &self.windows[index].body {
            Body::Files(_) => { self.files_key(tui, index, key); return; }
            Body::Document(_) => { if self.management_blocks_edit(index){self.notice=Some(self.text().source_busy.as_str().into());return;} if key.key == Key::Esc { if !self.dirty_close(index) { self.discard_document(tui, index); } } else { let signals = tui.dispatch(&Event::Key(*key)); self.on_signals(tui, signals); } return; }
            _ => {}
        }
        let action = self.keymap.resolve(Scope::View, spec).map(str::to_string);
        let typed = match key.key { Key::Char(c) if key.mods & (mods::CTRL | mods::ALT) == 0 => Some(Input::Char(c)), Key::Backspace => Some(Input::Backspace), _ => None };
        let input = action.as_deref().and_then(input_of).or(typed);
        let Some(input) = input else { return };
        match class_of(&self.windows[index].body) {
            Class::Files | Class::Document => {}
            Class::Launcher => self.launcher_input(tui, index, input),
            Class::Pane => self.pane_input(tui, index, input),
            Class::Terminal => { if input == Input::Activate { self.input_mode = true; } else { let _ = self.pass_key(tui, key); } }
        }
    }

    /// 🚀️ Applies an input to the launcher of a window and carries out what it asks.
    pub fn launcher_input(&mut self, tui: &mut Tui, index: usize, input: Input) {
        let outcome = self.with_launcher(tui, index, |launcher, widget| launcher.apply(widget, input));
        self.carry_out(tui, index, outcome);
    }

    /// 🌳️ Runs something on the launcher model of a window together with its tree widget.
    fn with_launcher(&mut self, tui: &mut Tui, index: usize, act: impl FnOnce(&mut LauncherState, &mut WidgetState) -> Outcome) -> Outcome {
        let Some(tree) = self.windows[index].tree else { return Outcome::Idle };
        let mut node = tui.scene.node_mut(tree);
        match (node.widget(), &mut self.windows[index].body) {
            (Some(widget), Body::Launcher(launcher)) => act(launcher, widget),
            _ => Outcome::Idle,
        }
    }

    fn pane_input(&mut self, tui: &mut Tui, index: usize, input: Input) {
        let page = self.windows[index].pane.page.max(1) as isize;
        let overview = matches!(self.windows[index].body, Body::Overview);
        if input == Input::Back && self.can_filter_rows(index) && self.close_filter(tui, index, true) { return; }
        if matches!(self.windows[index].body, Body::Fleet(_)) && self.fleet_input(tui, index, &input) { self.refresh_pane(tui, index); return; }
        match input {
            Input::Up => self.windows[index].pane.select(-1),
            Input::Down => self.windows[index].pane.select(1),
            Input::PageUp => self.windows[index].pane.select(-page),
            Input::PageDown => self.windows[index].pane.select(page),
            Input::First => self.windows[index].pane.select(isize::MIN / 2),
            Input::Last => self.windows[index].pane.select_last(overview && self.link.receiving_sessions),
            Input::Activate => {
                self.windows[index].pane.follow_session_end = false;
                self.activate_row(tui, index);
            }
            Input::Back => { if !overview { let kind=if matches!(self.windows[index].body,Body::KeymapEditor(_)){Kind::Settings}else{Kind::Overview};self.set_body(tui,index,kind,None); } }
            Input::Char(c) if overview => { self.set_body(tui, index, Kind::Launcher, None); self.launcher_input(tui, index, Input::Char(c)); }
            _ => {}
        }
        if self.windows.get(index).is_some_and(|window| class_of(&window.body) == Class::Pane) { self.refresh_pane(tui, index); }
    }

    fn on_paste(&mut self, tui: &mut Tui, event: &Event, text: &str) {
        let index = self.focused_index(tui);
        if self.windows[index].pane.filter.editing() { let signals = tui.dispatch(event); self.on_signals(tui, signals); return; }
        if let Body::KeymapEditor(editor)=&mut self.windows[index].body{if editor.editing.is_some(){editor.push(text);self.refresh_pane(tui,index);}return;}
        if self.management_paste(tui,index,text){return;}
        if self.management_blocks_edit(index){self.notice=Some(self.text().source_busy.as_str().into());return;}
        if let Body::Files(files) = &mut self.windows[index].body {
            for cluster in semio_ui_tui_core::text::clusters(text) { if files.query.len() + cluster.len() <= 256 && !cluster.chars().any(char::is_control) { files.query.push_str(cluster); } }
            self.paint_files(tui, index); return;
        }
        if matches!(self.windows[index].body, Body::Document(_)) || self.terminal_has_keyboard(tui) || matches!(&self.windows[index].body, Body::Launcher(launcher) if launcher.editing()) { let signals = tui.dispatch(event); self.on_signals(tui, signals); return; }
        if matches!(self.windows[index].body, Body::Launcher(_)) { for c in text.chars().filter(|c| !c.is_control()) { self.launcher_input(tui, index, Input::Char(c)); } }
    }

    fn on_mouse(&mut self, tui: &mut Tui, event: &Event, mouse: &MouseEvent) {
        let before = self.focused_index(tui);
        let signals = tui.dispatch(event);
        let target = tui.scene.hit(mouse.pos).and_then(|node| self.window_of(tui, node));
        if let (MouseKind::Down(_), Some(index)) = (mouse.kind, target) {
            if index != before || tui.focus().is_none() { tui.set_focus(Some(self.windows[index].focus())); self.input_mode = self.windows[index].is_output(); }
        }
        if let Some(index) = target {
            if matches!(mouse.kind, MouseKind::Down(MouseButton::Left)) && self.can_filter_rows(index) {
                if let Some(node) = self.windows[index].input {
                    if tui.scene.node(node).visible && tui.scene.rect(node).contains(mouse.pos) { self.edit_filter(tui, index); }
                }
            }
            let rect = tui.scene.rect(self.windows[index].list);
            let row = usize::from(mouse.pos.y.saturating_sub(rect.y));
            let inside = rect.contains(mouse.pos);
            match (mouse.kind, class_of(&self.windows[index].body)) {
                (MouseKind::Down(MouseButton::Left), Class::Launcher) if inside => {
                    let outcome = self.with_launcher(tui, index, |launcher, widget| launcher.click(widget, row));
                    self.carry_out(tui, index, outcome);
                }
                (MouseKind::Down(MouseButton::Left), Class::Pane) if inside => {
                    let line = self.windows[index].pane.offset + row;
                    if line < self.windows[index].pane.rows.len() {
                        let again = self.windows[index].pane.selected == line;
                        self.windows[index].pane.follow_session_end = false;
                        self.windows[index].pane.selected = line;
                        if again { self.activate_row(tui, index); }
                        if self.windows.get(index).is_some_and(|window| class_of(&window.body) == Class::Pane) { self.refresh_pane(tui, index); }
                    }
                }
                (MouseKind::Scroll { dy, .. }, Class::Pane) if inside => { self.windows[index].pane.select(isize::from(dy.signum()) * 3); self.refresh_pane(tui, index); }
                _ => {}
            }
        }
        self.on_signals(tui, signals);
    }

    fn carry_out(&mut self, tui: &mut Tui, index: usize, outcome: Outcome) {
        match outcome {
            Outcome::Idle => {}
            Outcome::Leave => self.set_body(tui, index, Kind::Overview, None),
            Outcome::Start(request) => { if let Err(error) = self.start(tui, index, &request) { self.notice = Some(self.text().form_problem.fill(&[("problem", &error)]).into_string()); } }
        }
        self.paint_launcher(tui, index);
        self.follow_stage(tui, self.focused_index(tui));
    }

    /// 📣️ Acts on what widgets and window chrome reported.
    pub fn on_signals(&mut self, tui: &mut Tui, signals: Vec<(NodeId, WidgetSignal)>) {
        for (node, signal) in signals {
            let window = self.window_of(tui, node);
            match (signal, window) {
                (WidgetSignal::TextEdited, Some(index)) => {
                    if let Body::Document(Some(document)) = &mut self.windows[index].body { document.edited(); }
                }
                (WidgetSignal::Activated(row), Some(index)) if matches!(self.windows[index].body, Body::Files(_)) => self.activate_file(tui, index, row),
                (WidgetSignal::ValueChanged(value), Some(index)) if self.windows[index].input == Some(node) => {
                    if let Body::Launcher(launcher) = &mut self.windows[index].body { launcher.edited(value); }
                    else if self.windows[index].pane.filter.editing() { self.change_filter(tui, index, value); }
                }
                (WidgetSignal::TerminalInput(data), Some(index)) => {
                    if let Some(session_id) = self.windows[index].session().map(|session| session.session_id.clone()) { self.send_input(&session_id, data); }
                }
                (WidgetSignal::Copy(text), _) => self.effects.push(Effect::Copy(text)),
                (WidgetSignal::ContextMenu { pos, item }, window) => self.open_context_menu(tui, pos, item, window),
                (WidgetSignal::Activated(row), _) if self.menu.as_ref().is_some_and(|menu| menu.node == node) => {
                    let Some(menu) = self.menu.take() else { continue };
                    if let Some(Some(action)) = menu.actions.get(row).copied() {
                        if menu.window < self.windows.len() { self.focus_window(tui, menu.window); }
                        if self.perform(tui, action) == Flow::Quit { self.quit_requested = true; }
                    }
                }
                (WidgetSignal::Dismissed, _) if self.menu.as_ref().is_some_and(|menu| menu.node == node) => self.menu = None,
                (WidgetSignal::WindowClose(tab), Some(index)) => { if let Some(target) = self.tab_window(index, tab) { if self.close_window(tui, target) { self.quit_requested = true; } } }
                (WidgetSignal::WindowMaximize(tab), Some(index)) => { if let Some(target) = self.tab_window(index, tab) { self.focus_window(tui, target); self.toggle_zoom(tui, target); } }
                (WidgetSignal::WindowNewTab(tab), Some(index)) => {
                    let host = self.tab_window(index, tab).map_or_else(|| self.windows[index].id.clone(), |target| self.windows[target].id.clone());
                    let created = self.create_window(tui, Kind::Launcher, Place::Stack(&host));
                    self.focus_window(tui, created);
                }
                (WidgetSignal::WindowTabActivated(tab), Some(index)) => { if let Some(target) = self.tab_window(index, tab) { self.focus_window(tui, target); } }
                (WidgetSignal::Activated(item), Some(index)) if self.windows[index].tree == Some(node) => {
                    if let Body::Launcher(launcher) = &mut self.windows[index].body { launcher.activated(item); }
                    self.paint_launcher(tui, index);
                    tui.set_focus(Some(self.windows[index].focus()));
                }
                (WidgetSignal::WindowFocus, Some(index)) => self.focus_window(tui, index),
                (WidgetSignal::WindowDocked { source, target, placement, tab_index }, _) => {
                    if dock_window(&mut self.layout, &source, &target, placement, tab_index) {
                        if let Some(index) = self.window_index(&source) { self.focus_window(tui, index); }
                    }
                }
                (WidgetSignal::SplitterDragged { path, delta }, _) => { let area = tui.scene.rect(self.shell.canvas); if resize_split(&mut self.layout, area, &path, delta) { self.remount(tui); } }
                _ => {}
            }
        }
    }

    /// 📋️ Opens the context menu of a window, a tab chip or a terminal; every row names its keys from the keymap.
    fn open_context_menu(&mut self, tui: &mut Tui, pos: semio_ui_tui_core::geometry::Pos, item: Option<usize>, window: Option<usize>) {
        use semio_ui_tui_widgets::menu::MenuItem;
        let Some(window) = window else { return };
        let target = item.and_then(|tab| self.tab_window(window, tab)).unwrap_or(window);
        let output = self.windows[target].is_output();
        let rows: Vec<Option<Action>> = if output {
            let mut rows = vec![Some(Action::CopySelection), Some(Action::ToggleInput)];
            if self.ready_address(target).is_some() { rows.push(Some(Action::OpenReady)); }
            if self.opening_url.is_some() { rows.push(Some(Action::CancelOpenReady)); }
            rows.extend([None, Some(Action::RestartTask), Some(Action::StopTask)]);
            if self.selected_active_group(target).is_some() { rows.push(Some(Action::StopGroup)); }
            rows.extend([Some(Action::KillTask), None, Some(Action::SplitRight), Some(Action::SplitDown), Some(Action::Zoom), Some(Action::CloseWindow)]);
            rows
        } else {
            let filter = self.can_filter_rows(target).then_some(Some(Action::FilterRows));
            filter.into_iter().chain([Some(Action::NewTask), None, Some(Action::SplitRight), Some(Action::SplitDown), Some(Action::Zoom), Some(Action::CloseWindow)]).collect()
        };
        let text = self.text();
        let items: Vec<MenuItem> = rows.iter().map(|row| match row {
            None => MenuItem::separator(),
            Some(action) => {
                let scope = if self.keymap.keys_label(Scope::Prefix, action.id()).is_some() { Scope::Prefix } else { Scope::Window };
                MenuItem::new(text.action(action.id())).with_shortcut(self.keymap.keys_label(scope, action.id()).unwrap_or_default())
            }
        }).collect();
        let node = tui.open_menu(pos, items);
        self.menu = Some(ContextMenu { node, window: target, actions: rows });
    }

    fn tab_window(&self, index: usize, tab: usize) -> Option<usize> {
        let id = super::windows::stack_of(&self.layout, &self.windows[index].id).get(tab)?.clone();
        self.window_index(&id)
    }

    fn toggle_zoom(&mut self, tui: &mut Tui, index: usize) {
        if self.windows.len() < 2 && self.layout.zoomed.is_none() { return; }
        if self.layout.zoomed.is_some() { zoom_window(&mut self.layout, None); } else { zoom_window(&mut self.layout, Some(&self.windows[index].id.clone())); }
        self.remount(tui);
    }
}
// #endregion 🔖️Events

// #region 🔖️Actions
impl Dashboard {
    fn show(&mut self, tui: &mut Tui, kind: Kind) {
        let existing = self.windows.iter().position(|window| matches!((&window.body, kind), (Body::Overview, Kind::Overview) | (Body::Settings, Kind::Settings) | (Body::Help, Kind::Help) | (Body::Diagnostics, Kind::Diagnostics) | (Body::Fleet(_), Kind::Fleet)));
        let index = existing.unwrap_or_else(|| self.create_window(tui, kind, Place::Preference));
        self.focus_window(tui, index);
    }

    /// ⚙️ Runs the action a keymap binding names; `None` when this build knows no such action.
    pub fn run_action(&mut self, tui: &mut Tui, id: &str) -> Option<Flow> { Action::parse(id).map(|action| self.perform(tui, action)) }

    /// 🕹️ Performs one action on the focused window.
    pub fn perform(&mut self, tui: &mut Tui, action: Action) -> Flow {
        let index = self.focused_index(tui);
        match action {
            Action::CreateFile=>self.begin_management(tui,index,dashboard_source_view::EntryAction::CreateFile),
            Action::CreateDirectory=>self.begin_management(tui,index,dashboard_source_view::EntryAction::CreateDirectory),
            Action::RenameEntry=>self.begin_management(tui,index,dashboard_source_view::EntryAction::Rename),
            Action::RetainEntry=>self.begin_management(tui,index,dashboard_source_view::EntryAction::Retain),
            Action::InspectHistory=>self.begin_history(tui,index,None),
            Action::ReconcileHistory=>self.begin_history(tui,index,Some(semio_framework_filesystem_workspace::commands::HistoryAction::Reconcile)),
            Action::ArchiveHistory=>self.begin_history(tui,index,Some(semio_framework_filesystem_workspace::commands::HistoryAction::Archive)),
            Action::NextHistoryPage=>self.next_history_page(index),
            Action::InspectRecovery => self.inspect_recovery(tui, index),
            Action::ShowFiles => self.open_files(tui),
            Action::SaveDocument => self.save_document(tui, index),
            Action::ReloadDocument => self.reload_document(index),
            Action::DiscardDocument => self.discard_document(tui, index),
            Action::CancelSource => self.cancel_source(),
            Action::NewTask => { let created = self.create_window(tui, Kind::Launcher, Place::Preference); self.focus_window(tui, created); }
            Action::ShowTasks => self.show(tui, Kind::Overview),
            Action::ShowSettings => self.show(tui, Kind::Settings),
            Action::ShowDiagnostics => self.show(tui,Kind::Diagnostics),
            Action::ShowFleet => self.show(tui, Kind::Fleet),
            Action::TestOnWorker => self.test_on_worker(tui, index),
            Action::ShowHelp => self.show(tui, Kind::Help),
            Action::ShowHiddenTasks => self.show_hidden_sessions(tui),
            Action::FilterRows => self.edit_filter(tui, index),
            Action::SearchOutput => {
                if let Some(node) = self.terminal_node(index) {
                    let mut found = tui.scene.node_mut(node);
                    if let Some(WidgetState::Terminal(terminal)) = found.widget() { terminal.begin_search(); }
                }
            }
            Action::RefreshCommands => self.refresh_inventory(),
            Action::CancelDiscovery => self.cancel_inventory(),
            Action::RestartTask => self.control_session(tui, index, "restart-task"),
            Action::StopTask => self.control_session(tui, index, "stop-task"),
            Action::StopGroup => self.stop_selected_group(index),
            Action::KillTask => self.control_session(tui, index, "kill-task"),
            Action::OpenReady => {
                if let Some(id) = self.selected_session_id(index).map(str::to_string) { self.request_open_ready(&id); } else { self.notice = Some(self.text().open_unavailable.as_str().into()); }
            }
            Action::CancelOpenReady => self.cancel_open_ready(),
            Action::CopySelection => {
                let signal = self.terminal_node(index).and_then(|node| match tui.scene.node_mut(node).widget() { Some(WidgetState::Terminal(terminal)) => terminal.copy_selection(), _ => None });
                if let Some(WidgetSignal::Copy(text)) = signal { self.effects.push(Effect::Copy(text)); }
            }
            Action::ToggleInput => { if self.windows[index].is_output() { self.input_mode = !self.input_mode; tui.set_focus(Some(self.windows[index].focus())); } }
            Action::ToggleAppearance => self.queue_preference(Change { appearance: Some(if self.light { "dark" } else { "light" }.into()), ..Default::default() }),
            Action::ToggleLanguage => self.queue_preference(Change { language: Some(if self.preferences.language.as_deref() == Some("en") { "de" } else { "en" }.into()), ..Default::default() }),
            Action::NextWindow => self.cycle_window(tui, 1),
            Action::PreviousWindow => self.cycle_window(tui, -1),
            Action::SplitDown | Action::SplitRight => { let created = self.create_window(tui, Kind::Launcher, Place::Split(if action == Action::SplitDown { Axis::Vertical } else { Axis::Horizontal })); self.focus_window(tui, created); }
            Action::DockLeft | Action::DockRight | Action::DockTop | Action::DockBottom | Action::JoinWindow => {
                let source = self.windows[index].id.clone();
                let order = self.window_order();
                if order.len() > 1 {
                    let from = order.iter().position(|id| id == &source).unwrap_or(0);
                    let target = order[(from + 1) % order.len()].clone();
                    let placement = match action { Action::DockLeft => DockPlacement::Left, Action::DockRight => DockPlacement::Right, Action::DockTop => DockPlacement::Top, Action::DockBottom => DockPlacement::Bottom, _ => DockPlacement::Tabs };
                    if dock_window(&mut self.layout, &source, &target, placement, None) { self.focus_window(tui, index); }
                }
            }
            Action::TabTopLeft | Action::TabTopRight | Action::TabBottomLeft | Action::TabBottomRight => {
                use semio_ui_tui_core::docking::WindowStackCorner::*;
                let source = self.windows[index].id.clone();
                let corner = match action { Action::TabTopLeft => TopLeft, Action::TabTopRight => TopRight, Action::TabBottomLeft => BottomLeft, _ => BottomRight };
                if dock_window(&mut self.layout, &source, &source, DockPlacement::Corner(corner), None) { self.focus_window(tui, index); }
            }
            Action::TabLeft | Action::TabRight => {
                let source = self.windows[index].id.clone();
                let tabs = super::windows::stack_of(&self.layout, &source);
                if let Some(from) = tabs.iter().position(|id| id == &source) {
                    let to = if action == Action::TabLeft { from.saturating_sub(1) } else { (from + 1).min(tabs.len() - 1) };
                    if reorder_stack_tab(&mut self.layout, &source, from, to) { self.remount(tui); }
                }
            }
            Action::GrowWindow | Action::ShrinkWindow => { let window = self.windows[index].id.clone(); resize_window(&mut self.layout, &window, if action == Action::GrowWindow { GROW_STEP } else { -GROW_STEP }); self.remount(tui); }
            Action::Zoom => self.toggle_zoom(tui, index),
            Action::CloseWindow => { if self.close_window(tui, index) { return Flow::Quit; } }
            Action::Detach => { if let Some(index) = self.windows.iter().position(|window| matches!(&window.body, Body::Document(Some(document)) if document.dirty)) { self.focus_window(tui, index); self.dirty_close(index); } else { return Flow::Quit; } }
            Action::Shutdown => { if let Some(index) = self.windows.iter().position(|window| matches!(&window.body, Body::Document(Some(document)) if document.dirty)) { self.focus_window(tui, index); self.dirty_close(index); } else { self.begin_shutdown(); } }
            Action::CancelPrefix => {}
            Action::SendPrefix => { let key = event_of(self.keymap.prefix()); if self.terminal_has_keyboard(tui) { let _ = self.pass_key(tui, &key); } }
        }
        Flow::Continue
    }
}
// #endregion 🔖️Actions

// #region 🔖️Frame
impl Dashboard {
    /// 🖼️ Brings everything that depends on layout up to date before painting: sizes, list slices,
    /// launcher screens, focus marks, the footer.
    pub fn poll_source_suggestions(&mut self) -> bool { self.windows.iter_mut().fold(false, |changed, window| match &mut window.body { Body::Launcher(launcher) => launcher.poll_suggestions() || changed, _ => changed }) }

    pub fn frame(&mut self, tui: &mut Tui) {
        self.flush_source_effects(tui);
        let (focused, input) = (self.focused_index(tui), self.input_mode);
        for (index, window) in self.windows.iter().enumerate() {
            if !window.is_output() { continue; }
            if let Some(WidgetState::Terminal(terminal)) = tui.scene.node_mut(window.list).widget() { terminal.set_passthrough(input && index == focused); }
        }
        for message in self.sync_sizes(tui) { let _ = self.send(&message); }
        self.sync_fleet(tui);
        self.refresh_panes(tui);
        self.refresh_documents(tui);
        for index in 0..self.windows.len() { self.paint_launcher(tui, index); }
        self.follow_stage(tui, focused);
        self.sync_chrome(tui);
        self.sync_footer(tui);
    }

    fn paint_launcher(&mut self, tui: &mut Tui, index: usize) {
        let window = &mut self.windows[index];
        let (Body::Launcher(launcher), Some(tree)) = (&mut window.body, window.tree) else { return };
        let browse = launcher.stage() == super::launcher::Stage::Browse;
        let editor_slot = launcher.editor_slot();
        let (list, input, caption) = (window.list, window.input, window.caption);
        for (node, shown) in [(Some(tree), browse), (Some(list), !browse), (input, !browse)] {
            if let Some(node) = node { if tui.scene.node(node).visible != shown { tui.scene.node_mut(node).set_visible(shown); } }
        }
        let caption_text = if browse {
            match &tui.scene.node(tree).content { semio_ui_tui_frame::scene::NodeContent::Widget(WidgetState::Tree(state)) => launcher.caption(state), _ => String::new() }
        } else {
            launcher.set_page(usize::from(tui.scene.rect(list).height).max(1));
            let screen = launcher.screen();
            if let Some(WidgetState::List(state)) = tui.scene.node_mut(list).widget() { state.marks = vec![false; screen.items.len()]; state.items = screen.items; state.selected = screen.selected; state.offset = 0; }
            if let Some(node) = input { if let Some(WidgetState::Input(state)) = tui.scene.node_mut(node).widget() { if window.editor_slot != editor_slot || state.value != screen.input { state.set_value(screen.input); } state.placeholder = screen.placeholder; } }
            screen.caption
        };
        window.editor_slot = editor_slot;
        if let Some(node) = caption {
            let changed = matches!(&tui.scene.node(node).content, semio_ui_tui_frame::scene::NodeContent::Widget(WidgetState::Label(label)) if label.text != caption_text);
            if changed { if let Some(WidgetState::Label(label)) = tui.scene.node_mut(node).widget() { label.text = caption_text; } }
        }
    }

    /// 🎯️ Keeps the engine's focus on the node of the focused window that takes the keys now, as the launcher moves between its stages.
    fn follow_stage(&mut self, tui: &mut Tui, index: usize) {
        if !tui.overlays().is_empty() { return; }
        let Some(window) = self.windows.get(index) else { return };
        let want = window.focus();
        if tui.focus() != Some(want) && tui.focus().is_none_or(|node| self.window_of(tui, node) == Some(index)) { tui.set_focus(Some(want)); }
    }

    fn sync_footer(&mut self, tui: &mut Tui) {
        let hints = self.footer_hints(tui);
        let status = self.footer_status(tui);
        let node = self.shell.footer;
        let same = matches!(&tui.scene.node(node).content, semio_ui_tui_frame::scene::NodeContent::Chrome(semio_ui_tui_frame::chrome::ChromeState::Footer(footer)) if footer.status == status && footer.hints.len() == hints.len() && footer.hints.iter().zip(&hints).all(|(a, b)| a.key == b.key && a.label == b.label));
        if same { return; }
        if let Some(semio_ui_tui_frame::chrome::ChromeState::Footer(footer)) = tui.scene.node_mut(node).chrome() { footer.hints = hints; footer.status = status; }
    }

    /// 💡️ The footer hints, generated from the keymap and the text catalogue; nothing is spelled twice. Only
    /// hints that fit whole next to the status are returned, most important first, so none is ever cut.
    pub fn footer_hints(&self, tui: &Tui) -> Vec<semio_ui_tui_frame::chrome::KeyHint> {
        use semio_ui_tui_frame::chrome::KeyHint;
        let text = self.text();
        let hint = |scope: Scope, action: &str| self.keymap.keys_label(scope, action).map(|keys| KeyHint { key: keys, label: text.action(action).to_string() });
        use dashboard_wire::ipc::SessionStatus;
        let focus = self.focused_index(tui);
        let status = self.selected_session_id(focus).and_then(|id| self.sessions.get(id)).map(|session| session.status);
        let stop = match status {
            Some(SessionStatus::Pending | SessionStatus::Running) => hint(Scope::Prefix, "stop-task"),
            _ => None,
        };
        let wanted: Vec<KeyHint> = if self.armed {
            let strip = |hint: KeyHint| KeyHint { key: hint.key.strip_prefix(&format!("{} ", self.keymap.prefix().label())).unwrap_or(&hint.key).to_string(), label: hint.label };
            stop.map(strip).into_iter().chain(ARMED_FIRST.iter().filter_map(|action| hint(Scope::Prefix, action).map(strip))).chain(hint(Scope::Prefix, "cancel-prefix").map(strip)).collect()
        } else {
            let controls = KeyHint { key: self.keymap.prefix().label(), label: text.hint_controls.as_str().into() };
            let group = self.selected_active_group(focus).and_then(|(_, count)| hint(Scope::Prefix, "stop-group")
                .map(|found| KeyHint { label: text.stop_group_count.fill(&[("count", &count.to_string())]).into_string(), ..found }));
            if self.windows.get(focus).is_some_and(|window| matches!(window.body, Body::Files(_))) { std::iter::once(controls).chain(["create-file","create-directory","rename-entry","retain-entry","inspect-recovery","cancel-source"].into_iter().filter_map(|action|hint(Scope::Prefix,action))).collect() } else if self.windows.get(focus).is_some_and(|window| matches!(window.body, Body::Document(_))) { std::iter::once(controls).chain(["save-document", "discard-document", "inspect-recovery", "cancel-source"].into_iter().filter_map(|action| hint(Scope::Prefix, action))).collect() } else if self.terminal_has_keyboard(tui) {
                let ready = hint(Scope::Prefix, if self.opening_url.is_some() { "cancel-open-ready" } else { "open-ready" })
                    .filter(|_| self.opening_url.is_some() || self.ready_address(focus).is_some());
                stop.into_iter().chain(std::iter::once(controls)).chain(ready).chain(group).collect()
            } else {
                let overview = self.windows.get(focus).is_some_and(|window| matches!(window.body, Body::Overview));
                let restart = hint(Scope::Prefix, "restart-task").filter(|_| {
                    overview && status.is_some_and(|status| !status.live()) && self.online() && !self.link.restoring
                });
                let fleet = if overview && stop.is_none() {
                    hint(Scope::Prefix, "show-fleet").map(|found| KeyHint { label: text.title_fleet.as_str().into(), ..found })
                } else { None };
                let activate = hint(Scope::View, "activate").map(|found| KeyHint { label: text.hint_activate.as_str().into(), ..found });
                let worker_test = self.selected_worker(focus).and_then(|_| hint(Scope::Prefix, "test-on-worker"));
                stop.into_iter().chain(std::iter::once(controls)).chain(group).chain(restart).chain(worker_test).chain(activate).chain(hint(Scope::View, "back")).chain(fleet)
                    .chain(hint(Scope::Prefix, "filter-rows").filter(|_| self.can_filter_rows(focus)))
                    .chain([(Scope::View, "up"), (Scope::View, "down"), (Scope::Window, "next-window")].into_iter().filter_map(|(scope, action)| hint(scope, action))).collect()
            }
        };
        fit_hints(wanted, tui.size().width, semio_ui_tui_core::text::display_width(&self.footer_summary()))
    }

    fn footer_summary(&self) -> String {
        let text = self.text();
        let link = match &self.state {
            LinkState::Connecting => text.state_connecting.as_str().to_string(),
            LinkState::Connected => text.state_connected.as_str().to_string(),
            LinkState::Reconnecting => text.state_reconnecting.as_str().to_string(),
            LinkState::Stopped => text.state_daemon_stopped.as_str().to_string(),
            LinkState::Failed(message) => message.clone(),
        };
        let running = text.state_running.fill(&[("count", &self.running().to_string())]).into_string();
        [self.notice.as_deref(), Some(running.as_str()), Some(link.as_str())].into_iter().flatten().collect::<Vec<_>>().join(" · ")
    }

    fn footer_status(&self, tui: &Tui) -> String {
        let text = self.text();
        if let Some((placement, _)) = tui.docking_preview() {
            let action = match placement { DockPlacement::Tabs => text.dock_tabs, DockPlacement::Corner(corner) => match corner { semio_ui_tui_core::docking::WindowStackCorner::TopLeft => text.dock_top_left, semio_ui_tui_core::docking::WindowStackCorner::TopRight => text.dock_top_right, semio_ui_tui_core::docking::WindowStackCorner::BottomLeft => text.dock_bottom_left, semio_ui_tui_core::docking::WindowStackCorner::BottomRight => text.dock_bottom_right }, DockPlacement::Left => text.dock_left, DockPlacement::Right => text.dock_right, DockPlacement::Top => text.dock_top, DockPlacement::Bottom => text.dock_bottom };
            return text.dock_preview.fill(&[("action", action.as_str())]).into_string();
        }
        let discovery = match (&self.inventory, &self.registry) {
            (Some(job), _) => text.state_discovering_progress.fill(&[("seconds", &job.started.elapsed().as_secs().to_string()), ("cancel", &self.keymap.keys_label(Scope::Prefix, "cancel-discovery").unwrap_or_default())]).into_string(),
            (None, Some(registry)) => text.state_commands.fill(&[("count", &registry.entries().len().to_string())]).into_string(),
            (None, None) => String::new(),
        };
        let phase = self.phase.map(|phase| match phase { dashboard_inventory::Phase::Known => text.phase_known, dashboard_inventory::Phase::Sources => text.phase_sources, dashboard_inventory::Phase::Walk => text.phase_walk, dashboard_inventory::Phase::Complete => text.phase_complete }.as_str().to_string()).filter(|_| self.inventory.is_some());
        [Some(self.footer_summary()), self.focus_title(tui), Some(discovery).filter(|value| !value.is_empty()), phase].into_iter().flatten().collect::<Vec<_>>().join(" · ")
    }
}
// #endregion 🔖️Frame
