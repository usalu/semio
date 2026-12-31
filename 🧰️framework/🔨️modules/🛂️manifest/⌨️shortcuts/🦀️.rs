//! ⌨️ Shortcut catalogue of an app and its shell: one row per control with the chords in force, derived from the manifest's
//! keybindings, utility, tool, action and command keys, never from a second list. Twin of `🟦️.ts`; neutral cases:
//! `🧪️tests/🧫️fixtures/🔣️.json`; the shell's own rows: `🔣️shell.json`.

use std::collections::{BTreeMap, BTreeSet};

use semio_framework_manifest_actions::{ActionDefinition, ActionKind, CLEAR_SELECTION_ACTION_ID, SELECT_ALL_ACTION_ID, SET_ACTIVE_TOOL_ACTION_ID, SET_ACTIVE_UTILITY_ACTION_ID};
use semio_framework_manifest_arg_schema::{ActionArgDef, ArgSchema};
use semio_framework_value::DslValue;
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};

use super::AppDefinition;

/// 🔎️ The action of an app's own find: an app declares it as a keybinding with the panel tab that holds its search and the
/// key of the field to focus. A shell that runs it reveals the tab and focuses the field.
pub const APP_FIND_ACTION_ID: &str = "openAppFind";
/// 🪪️ The shell's own find control.
pub const SHELL_FIND_CONTROL_ID: &str = "ui.find.toggle";
/// ⌨️ The chord the shell's own find moves to while an app declares a find.
pub const SHELL_FIND_YIELD_KEYS: &str = "mod+shift+f";

/// 🔎️ A declared panel field or active-mode tool whose window publishes a query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppFind {
    Panel { panel_tab_id: String, field_key: String },
    Tool { tool_id: String, window_kind_id: String, input_id_prefix: String },
}

/// 🔎️ The find `binding` declares, `None` for every other binding.
pub fn app_find(action: &str, args: Option<&DslValue>) -> Option<AppFind> {
    (action == APP_FIND_ACTION_ID).then_some(())?;
    let DslValue::Object(entries) = args? else { return None };
    let text = |name: &str| {
        let mut values = entries.iter().filter(|(key, _)| key == name);
        let value = values.next()?.1.as_str().filter(|value| !value.is_empty())?;
        values.next().is_none().then(|| value.to_owned())
    };
    match entries.len() {
        2 => Some(AppFind::Panel { panel_tab_id: text("panelTabId")?, field_key: text("fieldKey")? }),
        3 => Some(AppFind::Tool { tool_id: text("toolId")?, window_kind_id: text("windowKindId")?, input_id_prefix: text("inputIdPrefix")? }),
        _ => None,
    }
}

/// 🤝️ The user's shell overrides, with the shell's find moved aside while the app declares its own; a user override wins.
pub fn shell_overrides_for_app(mut overrides: BTreeMap<String, String>, declares_find: bool) -> BTreeMap<String, String> {
    if declares_find {
        overrides.entry(SHELL_FIND_CONTROL_ID.to_string()).or_insert_with(|| SHELL_FIND_YIELD_KEYS.to_string());
    }
    overrides
}

/// 🗂️ The heading one row is listed under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ShortcutTopic {
    Tools,
    Edit,
    View,
    Application,
}

/// 🏠️ Who declares a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutScope {
    App,
    Shell,
}

/// 📇️ One control and the chords that reach it, comma-separated; `contexts` names the window kinds (`window:`) or modes
/// (`mode:`) a utility or tool key is limited to, empty for every context.
#[derive(Clone, Debug, PartialEq)]
pub struct ShortcutRow {
    pub control_id: String,
    pub label: LocalizedLabel,
    pub keys: String,
    pub topic: ShortcutTopic,
    pub scope: ShortcutScope,
    pub yields: bool,
    pub contexts: BTreeSet<String>,
}

/// 💥️ Two rows one chord would reach.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ShortcutConflict {
    pub chord: String,
    pub first: String,
    pub second: String,
}

/// 🪪️ The id a user override is stored under: the action id, followed by `:name=value` for every text argument, so that
/// bindings sharing one action stay separate controls.
pub fn keybinding_control_id(action: &str, args: Option<&DslValue>) -> String {
    let Some(DslValue::Object(entries)) = args else { return action.to_string() };
    let mut parts: Vec<String> = entries.iter().filter_map(|(name, value)| value.as_str().map(|value| format!(":{name}={value}"))).collect();
    parts.sort();
    format!("{action}{}", parts.concat())
}

/// ✂️ The comma-separated alternatives of one declaration.
pub fn shortcut_chords(keys: &str) -> impl Iterator<Item = &str> {
    keys.split(',').map(str::trim).filter(|chord| !chord.is_empty())
}

/// 🧮️ One spelling per physical chord on a platform: `mod` resolved, modifiers ordered, arrow names unified.
pub fn canonical_shortcut_chord(chord: &str, apple: bool) -> String {
    let lowered = chord.trim().to_ascii_lowercase();
    let mut parts: Vec<&str> = lowered.split('+').map(str::trim).collect();
    let key = match parts.pop().unwrap_or_default() {
        "up" => "arrowup",
        "down" => "arrowdown",
        "left" => "arrowleft",
        "right" => "arrowright",
        "esc" => "escape",
        "return" => "enter",
        other => other,
    };
    let mut modifiers: BTreeSet<&str> = BTreeSet::new();
    for part in parts {
        modifiers.insert(match part {
            "mod" if apple => "meta",
            "mod" | "control" => "ctrl",
            "cmd" | "super" | "win" => "meta",
            "option" => "alt",
            other => other,
        });
    }
    modifiers.into_iter().chain([key]).collect::<Vec<_>>().join("+")
}

fn disjoint_contexts(left: &ShortcutRow, right: &ShortcutRow) -> bool {
    let kinds = |row: &ShortcutRow| row.contexts.iter().filter_map(|context| context.split_once(':').map(|(kind, _)| kind.to_string())).collect::<BTreeSet<_>>();
    !left.contexts.is_empty() && !right.contexts.is_empty() && kinds(left) == kinds(right) && left.contexts.is_disjoint(&right.contexts)
}

/// 💥️ Every chord two controls claim on a platform. A shell chord only competes when it carries Command or Control, and an
/// app may take it over when the shell row yields.
pub fn shortcut_conflicts(rows: &[ShortcutRow], apple: bool) -> Vec<ShortcutConflict> {
    let mut claims: BTreeMap<String, Vec<&ShortcutRow>> = BTreeMap::new();
    for row in rows.iter().filter(|row| !row.control_id.starts_with("gesture:")) {
        for chord in shortcut_chords(&row.keys).map(|chord| canonical_shortcut_chord(chord, apple)).collect::<BTreeSet<_>>() {
            claims.entry(chord).or_default().push(row);
        }
    }
    let mut conflicts = BTreeSet::new();
    for (chord, claimants) in claims {
        let accelerator = chord.split('+').rev().skip(1).any(|part| part == "ctrl" || part == "meta");
        for (index, left) in claimants.iter().enumerate() {
            for right in &claimants[index + 1..] {
                let shells = [left, right].iter().filter(|row| row.scope == ShortcutScope::Shell).count();
                let competes = match shells {
                    0 => !disjoint_contexts(left, right),
                    1 => accelerator && ![left, right].iter().any(|row| row.scope == ShortcutScope::Shell && row.yields),
                    _ => accelerator,
                };
                if competes && left.control_id != right.control_id {
                    let (first, second) = if left.control_id <= right.control_id { (left, right) } else { (right, left) };
                    conflicts.insert(ShortcutConflict { chord: chord.clone(), first: first.control_id.clone(), second: second.control_id.clone() });
                }
            }
        }
    }
    conflicts.into_iter().collect()
}

/// ➕️ Adds one declaration: the same control collects its chords and contexts in one row.
pub fn declare_shortcut(rows: &mut Vec<ShortcutRow>, declared: ShortcutRow) {
    let Some(row) = rows.iter_mut().find(|row| row.control_id == declared.control_id && row.scope == declared.scope) else {
        rows.push(declared);
        return;
    };
    for chord in shortcut_chords(&declared.keys) {
        if !shortcut_chords(&row.keys).any(|known| known.eq_ignore_ascii_case(chord)) {
            row.keys = if row.keys.is_empty() { chord.to_string() } else { format!("{},{chord}", row.keys) };
        }
    }
    row.contexts.extend(declared.contexts);
}

/// 🎚️ Replaces the chords of every control the user remapped; an empty override unbinds it.
pub fn override_shortcuts(rows: &mut [ShortcutRow], overrides: &BTreeMap<String, String>) {
    for row in rows {
        if let Some(keys) = overrides.get(&row.control_id) {
            row.keys = keys.clone();
        }
    }
}

fn humanized(id: &str) -> String {
    let mut text = String::new();
    for (index, character) in id.chars().enumerate() {
        if index == 0 {
            text.extend(character.to_uppercase());
        } else {
            if character.is_uppercase() {
                text.push(' ');
            }
            text.push(character);
        }
    }
    text
}

fn argument_label(label: &LocalizedLabel, declared: &[ActionArgDef], args: Option<&DslValue>) -> LocalizedLabel {
    let Some(DslValue::Object(entries)) = args else { return label.clone() };
    let options: Vec<LocalizedLabel> = entries
        .iter()
        .filter_map(|(name, value)| {
            let value = value.as_str()?;
            let option = declared.iter().find(|arg| &arg.id == name).and_then(|arg| match &arg.schema {
                ArgSchema::String { options, .. } => options.iter().find(|option| option.value == value),
                _ => None,
            });
            Some(option.map_or_else(|| LocalizedLabel::data(humanized(value)), |option| option.label.clone()))
        })
        .collect();
    if options.is_empty() {
        return label.clone();
    }
    let joined = |locale: Locale| format!("{}: {}", label.resolve(Terminology::Native, locale), options.iter().map(|option| option.resolve(Terminology::Native, locale)).collect::<Vec<_>>().join(", "));
    LocalizedLabel::native(&joined(Locale::En), &joined(Locale::De))
}

fn utility_row(app: &AppDefinition, id: &str, keys: &str) -> ShortcutRow {
    let label = app.utilities.iter().find(|utility| utility.id == id).map_or_else(|| LocalizedLabel::data(humanized(id)), |utility| utility.label.clone());
    let contexts = app.window_kinds.iter().filter(|window| window.utilities.iter().any(|utility| utility.as_str() == id)).map(|window| format!("window:{}", window.id)).collect();
    ShortcutRow { control_id: format!("{SET_ACTIVE_UTILITY_ACTION_ID}:utilityId={id}"), label, keys: keys.to_string(), topic: ShortcutTopic::Tools, scope: ShortcutScope::App, yields: false, contexts }
}

fn tool_row(app: &AppDefinition, id: &str, keys: &str) -> ShortcutRow {
    let label = app.tools.iter().find(|tool| tool.id == id).map_or_else(|| LocalizedLabel::data(humanized(id)), |tool| tool.label.clone());
    let contexts = app.modes.iter().filter(|mode| mode.tools.iter().any(|tool| tool.as_str() == id)).map(|mode| format!("mode:{}", mode.id)).collect();
    ShortcutRow { control_id: format!("{SET_ACTIVE_TOOL_ACTION_ID}:toolId={id}"), label, keys: keys.to_string(), topic: ShortcutTopic::Tools, scope: ShortcutScope::App, yields: false, contexts }
}

fn action_row(app: &AppDefinition, id: &str, args: Option<&DslValue>, keys: &str) -> ShortcutRow {
    let text_arg = |name: &str| match args {
        Some(DslValue::Object(entries)) => entries.iter().find(|(key, _)| key == name).and_then(|(_, value)| value.as_str()),
        _ => None,
    };
    if let Some(utility) = (id == SET_ACTIVE_UTILITY_ACTION_ID).then(|| text_arg("utilityId")).flatten() {
        let mut row = utility_row(app, utility, keys);
        row.control_id = keybinding_control_id(id, args);
        return row;
    }
    if let Some(tool) = (id == SET_ACTIVE_TOOL_ACTION_ID).then(|| text_arg("toolId")).flatten() {
        let mut row = tool_row(app, tool, keys);
        row.control_id = keybinding_control_id(id, args);
        return row;
    }
    let mut actions = app.actions.iter().chain(app.window_kinds.iter().flat_map(|window| window.actions.iter()));
    let action: Option<&ActionDefinition> = actions.find(|action| action.id == id);
    let command = app.commands.iter().find(|command| command.id == id);
    let (label, declared, kind) = match (command, action) {
        (Some(command), _) => (command.label.clone(), command.args.as_slice(), Some(command.kind)),
        (None, Some(action)) => (action.label.clone(), action.args.as_slice(), Some(action.kind)),
        (None, None) => (LocalizedLabel::data(humanized(id)), &[][..], None),
    };
    let topic = if kind == Some(ActionKind::View) { ShortcutTopic::View } else { ShortcutTopic::Edit };
    ShortcutRow { control_id: keybinding_control_id(id, args), label: argument_label(&label, declared, args), keys: keys.to_string(), topic, scope: ShortcutScope::App, yields: false, contexts: BTreeSet::new() }
}

fn taken(rows: &[ShortcutRow], control_id: &str, keys: &str) -> bool {
    shortcut_chords(keys).any(|chord| rows.iter().any(|row| row.control_id != control_id && shortcut_chords(&row.keys).any(|known| known.eq_ignore_ascii_case(chord))))
}

/// 📚️ Every shortcut `app` declares, one row per control. Declarations the builder dropped because the chord was already
/// taken are listed too, so [`shortcut_conflicts`] reports them; only the
/// framework's `escape` and `mod+a` selection defaults yield to an app's own binding.
pub fn app_shortcut_rows(app: &AppDefinition) -> Vec<ShortcutRow> {
    let mut rows = Vec::new();
    for binding in &app.keybindings {
        declare_shortcut(&mut rows, action_row(app, &binding.action.action, binding.action.args.as_ref(), &binding.keys));
    }
    for command in &app.commands {
        for binding in command.keybindings.iter().filter(|binding| binding.platform.is_none()) {
            declare_shortcut(&mut rows, action_row(app, &command.id, None, &binding.chord));
        }
    }
    for action in app.actions.iter().chain(app.window_kinds.iter().flat_map(|window| window.actions.iter())) {
        if let Some(keys) = &action.keys {
            if [CLEAR_SELECTION_ACTION_ID, SELECT_ALL_ACTION_ID].contains(&action.id.as_str()) && taken(&rows, &action.id, keys) {
                continue;
            }
            declare_shortcut(&mut rows, action_row(app, &action.id, None, keys));
        }
    }
    for utility in &app.utilities {
        if let Some(keys) = &utility.keys {
            declare_shortcut(&mut rows, utility_row(app, &utility.id, keys));
        }
    }
    for tool in &app.tools {
        if let Some(keys) = &tool.keys {
            declare_shortcut(&mut rows, tool_row(app, &tool.id, keys));
        }
    }
    rows
}

/// 🏷️ The heading of one topic.
pub fn shortcut_topic_label(topic: ShortcutTopic) -> LocalizedLabel {
    match topic {
        ShortcutTopic::Tools => LocalizedLabel::native("Tools", "Werkzeuge"),
        ShortcutTopic::Edit => LocalizedLabel::native("Editing", "Bearbeiten"),
        ShortcutTopic::View => LocalizedLabel::native("View", "Ansicht"),
        ShortcutTopic::Application => LocalizedLabel::native("Application", "Programm"),
    }
}

/// 🔍️ The rows that match `query` in their label or chords, grouped by topic and sorted by label.
pub fn shortcut_overview<'a>(rows: &'a [ShortcutRow], query: &str, terminology: Terminology, locale: Locale) -> Vec<(ShortcutTopic, Vec<&'a ShortcutRow>)> {
    let needle = query.trim().to_lowercase();
    let mut groups: BTreeMap<ShortcutTopic, Vec<&ShortcutRow>> = BTreeMap::new();
    for row in rows {
        if needle.is_empty() || row.label.resolve(terminology, locale).to_lowercase().contains(&needle) || row.keys.to_lowercase().contains(&needle) {
            groups.entry(row.topic).or_default().push(row);
        }
    }
    for group in groups.values_mut() {
        group.sort_by_key(|row| (row.label.resolve(terminology, locale).to_lowercase(), row.control_id.clone()));
    }
    groups.into_iter().collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
