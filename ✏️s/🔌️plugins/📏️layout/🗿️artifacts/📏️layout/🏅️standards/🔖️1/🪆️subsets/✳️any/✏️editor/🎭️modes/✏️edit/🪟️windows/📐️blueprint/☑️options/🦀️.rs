//! ☑️ Blueprint window options: the live toggles (guides, margins, inherited-frame strokes, rulers, snapping) of one Blueprint window, supplied per frame from that window's own config.

use crate::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use crate::set_window_option::{SHOW_GUIDES, SHOW_INHERITED_FRAMES, SHOW_MARGINS, SHOW_RULERS, SNAPPING};
use crate::LAYOUT_PLAY_APP_ID;
use semio_framework_value::DslValue;
use semio_plugin::{ActionDescriptor, Locale, WindowMeasure};

fn toggle(id: &str, icon: &str, label: &str, option: &str, pressed: bool) -> WindowMeasure {
    WindowMeasure::Toggle {
        id: format!("layout-window-option-{id}"),
        icon_id: icon.into(),
        label: Some(label.into()),
        pressed,
        text: None,
        on_change: ActionDescriptor {
            controller_id: LAYOUT_PLAY_APP_ID.into(),
            action: "setWindowOption".into(),
            args: Some(DslValue::object([("option".to_string(), DslValue::String(option.into())), ("enabled".to_string(), DslValue::Bool(!pressed))])),
        },
    }
}

/// ☑️ The chrome toggle group of `config`, labelled in `locale`.
pub fn measures(config: &LayoutWindowConfig, locale: Locale) -> Vec<WindowMeasure> {
    let text = |english: &'static str, german: &'static str| semio_plugin::surface_name(locale, english, german);
    vec![WindowMeasure::Group {
        id: "layout-window-options".into(),
        label: text("Display", "Anzeige").into(),
        default_open: Some(true),
        active_utility_id: None,
        value: None,
        min: None,
        max: None,
        step: None,
        ready: None,
        loading: None,
        waiting: None,
        on_change: None,
        children: vec![
            toggle("guides", "ruler", text("Guides", "Hilfslinien"), SHOW_GUIDES, config.show_guides),
            toggle("margins", "square-dashed", text("Margins", "Ränder"), SHOW_MARGINS, config.show_margins),
            toggle("inherited-frames", "link", text("Inherited frames", "Geerbte Rahmen"), SHOW_INHERITED_FRAMES, config.show_inherited_frames),
            toggle("rulers", "ruler", text("Rulers", "Lineale"), SHOW_RULERS, config.show_rulers),
            toggle("snapping", "magnet", text("Snapping", "Einrasten"), SNAPPING, config.snapping),
        ],
    }]
}
