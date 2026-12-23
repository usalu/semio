//! 📞️ The palette section of the document's functions: one row per function that adds a node calling it.

use super::{flow_widget_drag_json, ui_label};
use crate::editor::flow::editor_vocabulary::{flow_action, ui_value_map, ui_value_text};
use semio_framework_artifact_flow_flow::{document_functions, Widget};
use semio_plugin::{tree_item_with_action_draggable, Locale, PanelTreeBuilder, TreeWindows};

/// 🧩️ Appends the section when the document has a function.
pub(super) fn append_function_section(builder: PanelTreeBuilder, widgets: &[Widget], locale: Locale, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<PanelTreeBuilder> {
    let functions = document_functions(widgets);
    if functions.is_empty() {
        return Ok(builder);
    }
    let title = semio_plugin::surface_name(locale, "Functions", "Funktionen");
    builder.window_section(windows, "flow-play-catalogue.functions", Some(ui_label(title)?), true, &functions, |(function, name, _)| {
        let label = if name.is_empty() { function } else { name };
        let summary = match locale {
            Locale::En => format!("Calls the function {label}"),
            Locale::De => format!("Ruft die Funktion {label} auf"),
        };
        let descriptor = semio_framework_pack_json::object([("kind".to_string(), semio_framework_pack_json::Value::String("call".into())), ("neuronKind".to_string(), semio_framework_pack_json::Value::String((*function).to_string()))]);
        let args = ui_value_map(vec![("kind", ui_value_text("call")?), ("neuronKind", ui_value_text(function)?)])?;
        tree_item_with_action_draggable(format!("flow-play-catalogue.functions.{function}"), *label, Some(summary), flow_action("addWidget", Some(args))?, &flow_widget_drag_json(&descriptor))
    })
}
