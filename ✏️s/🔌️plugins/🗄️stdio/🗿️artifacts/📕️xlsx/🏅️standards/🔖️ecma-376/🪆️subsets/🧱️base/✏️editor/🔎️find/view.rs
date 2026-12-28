//! 🔎 Localized worksheet Find engagement.

use semio_plugin::manifest::{shortcuts::APP_FIND_ACTION_ID, Keybinding};
use semio_plugin::{ActionDescriptor, AppDefinition, DslValue, WindowEngagement, WindowEngagementInput};
use semio_ui_locale::Locale;

pub const TOOL_ID: &str = "findCells";
const INPUT_ID_PREFIX: &str = "xlsx-find/";
pub const ACTION: &str = "find-cells";
pub const GOTO_TOOL_ID: &str = "goToCell";
pub const GOTO_ACTION: &str = "go-to-cell";

/// 🔍️ Declares the app shortcut for the worksheet's scoped Find tool.
pub fn install_shortcut(definition: &mut AppDefinition, window_kind_id: &str) {
    definition.keybindings.push(Keybinding {
        keys: "mod+f".into(),
        action: ActionDescriptor {
            controller_id: definition.controller_id.clone(),
            action: APP_FIND_ACTION_ID.into(),
            args: Some(DslValue::object(vec![
                ("toolId".into(), DslValue::String(TOOL_ID.into())),
                ("windowKindId".into(), DslValue::String(window_kind_id.into())),
                ("inputIdPrefix".into(), DslValue::String(INPUT_ID_PREFIX.into())),
            ])),
        },
    });
}

/// ⌨️ Provides a search input for the worksheet currently shown in this window.
pub fn engagement(active_tool: Option<&str>, window: &str, sheet_id: &str, sheet_name: &str, locale: Locale, controller: &str) -> Option<WindowEngagement> {
    let (command, key, placeholder) = match (active_tool?, locale) {
        (TOOL_ID, Locale::En) => (ACTION, INPUT_ID_PREFIX, format!("Find in {sheet_name}")),
        (TOOL_ID, Locale::De) => (ACTION, INPUT_ID_PREFIX, format!("In {sheet_name} suchen")),
        (GOTO_TOOL_ID, Locale::En) => (GOTO_ACTION, "xlsx-go-to/", "Go to cell, e.g. A1".into()),
        (GOTO_TOOL_ID, Locale::De) => (GOTO_ACTION, "xlsx-go-to/", "Gehe zu Zelle, z. B. A1".into()),
        _ => return None,
    };
    let mut args = vec![
        ("sheetId".into(), DslValue::String(sheet_id.into())),
        ("sheetName".into(), DslValue::String(sheet_name.into())),
    ];
    if command == GOTO_ACTION { args.push(("locale".into(), DslValue::String(locale.as_str().into()))); }
    let action = ActionDescriptor { controller_id: controller.into(), action: command.into(), args: Some(DslValue::object(args)) };
    Some(WindowEngagement {
        session_active: Some(false), options: None,
        input: Some(WindowEngagementInput { id: Some(format!("{key}{window}/{sheet_id}")), value: None, placeholder: Some(placeholder), disabled: None, on_change: None, on_submit: Some(action), on_repeat_last: None, on_abort: None }),
        control: None, controls: None, status: None, possible_engagements: None, requested_utility: None,
    })
}
