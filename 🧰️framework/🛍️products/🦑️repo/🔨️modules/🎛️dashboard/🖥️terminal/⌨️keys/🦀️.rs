//! ⌨️ The keys of the dashboard terminal: the action table, the keymap spelling of key events and the launcher input a key action stands for.
//!
//! @see ../⌨️controls/🦀️.rs

use dashboard_launcher::Input;
use dashboard_preferences::keymap::{KeyName, KeySpec};
use semio_ui_tui_core::event::{mods, Key, KeyEvent, KeypadKey};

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
    ShowTickets => "show-tickets",
    ShowGoals => "show-goals",
    ShowClaims => "show-claims",
    ShowAgents => "show-agents",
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

pub fn input_of(action: &str) -> Option<Input> {
    Some(match action {
        "suggest-previous" => Input::SuggestPrevious, "suggest-next" => Input::SuggestNext, "suggest-accept" => Input::SuggestAccept, "suggest-refresh" => Input::SuggestRefresh, "suggest-cancel" => Input::SuggestCancel,
        "up" => Input::Up, "down" => Input::Down, "left" => Input::Left, "right" => Input::Right, "page-up" => Input::PageUp, "page-down" => Input::PageDown, "first" => Input::First, "last" => Input::Last, "delete-word" => Input::DeleteWord, "activate" => Input::Activate, "clear" => Input::Clear, "back" => Input::Back,
        _ => return None,
    })
}
// #endregion 🔖️Keys
