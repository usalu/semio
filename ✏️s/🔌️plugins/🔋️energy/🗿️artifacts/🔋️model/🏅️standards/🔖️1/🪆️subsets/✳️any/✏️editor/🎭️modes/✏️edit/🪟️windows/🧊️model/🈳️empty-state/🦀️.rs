//! 🈳️ What the 3D model window says on a model without zones, and the starts it offers: the framework's surface empty state,
//! carried as `emptyState` in the scene's selection JSON and drawn by the host over the viewport with one button per start.
//! A model file and a weather file enter through Open File; the weather start names the command that binds the picked file.

use super::gestures::session::{Tool, DRAW_ZONE_UTILITY};
use crate::editor_commands::{CAPTURE_PORTABLE_WEATHER_ACTION_ID, SELECT_WEATHER_FILE_ACTION_ID, SET_ACTIVE_EXAMPLE_ACTION_ID};
use semio_framework::{OPEN_ARTIFACT_FILE_ACTION_ID, SET_ACTIVE_UTILITY_ACTION_ID};
use semio_plugin::DslValue;
use semio_ui_locale::Locale;

/// 📚️ The bundled example the "Load example" start loads.
pub const EXAMPLE_ID: &str = "demo";

fn text(value: &str) -> DslValue {
    DslValue::String(value.to_string())
}

fn object(entries: &[(&str, &str)]) -> DslValue {
    DslValue::object(entries.iter().map(|(key, value)| (key.to_string(), text(value))))
}

fn start(action: &str, label: &str, args: &[(&str, &str)]) -> DslValue {
    let args = (!args.is_empty()).then(|| ("args".to_string(), object(args)));
    DslValue::object([("action".to_string(), text(action)), ("label".to_string(), text(label))].into_iter().chain(args))
}

/// 🫙️ The empty state of a model with `zones` zones under the armed `tool`; `None` once a zone exists or while a drawing tool needs the viewport.
pub fn empty_state(zones: usize, tool: Tool, locale: Locale) -> Option<DslValue> {
    if zones > 0 || tool != Tool::Select {
        return None;
    }
    let say = |en: &'static str, de: &'static str| match locale {
        Locale::En => en,
        Locale::De => de,
    };
    let message = say("No zones yet. Draw one, load an example, import a model or choose the weather.", "Noch keine Zonen. Zone zeichnen, Beispiel laden, Modell importieren oder Wetter wählen.");
    let starts = vec![
        start(SET_ACTIVE_UTILITY_ACTION_ID, say("Draw zone", "Zone zeichnen"), &[("utilityId", DRAW_ZONE_UTILITY)]),
        start(SET_ACTIVE_EXAMPLE_ACTION_ID, say("Load example", "Beispiel laden"), &[("exampleId", EXAMPLE_ID)]),
        start(OPEN_ARTIFACT_FILE_ACTION_ID, say("Import model", "Modell importieren"), &[]),
        start(OPEN_ARTIFACT_FILE_ACTION_ID, say("Choose weather", "Wetter wählen"), &[("bindAction", SELECT_WEATHER_FILE_ACTION_ID), ("captureAction", CAPTURE_PORTABLE_WEATHER_ACTION_ID), ("extensions", ".epw")]),
    ];
    Some(DslValue::object([("message".to_string(), text(message)), ("actions".to_string(), DslValue::Array(starts))]))
}

/// 📎️ Adds the empty state, when there is one, to the selection JSON object of a World3d scene.
pub fn attach(selection_json: &mut String, zones: usize, tool: Tool, locale: Locale) {
    let Some(state) = empty_state(zones, tool, locale) else { return };
    if let Some(open) = selection_json.strip_suffix('}') {
        let separator = if open.ends_with('{') { "" } else { "," };
        *selection_json = format!("{open}{separator}\"emptyState\":{}}}", semio_framework_pack_json::to_json_string(&state));
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
