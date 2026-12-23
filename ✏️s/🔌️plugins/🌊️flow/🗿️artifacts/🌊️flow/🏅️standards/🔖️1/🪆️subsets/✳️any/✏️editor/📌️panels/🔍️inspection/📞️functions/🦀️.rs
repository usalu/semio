//! 📞️ The inspector rows of a selected `call` node: which function it calls, and the way to its definition.

use super::*;
use crate::editor::flow::calls::function_path;
use semio_framework_artifact_flow_flow::document_functions;

fn rows(widgets: &[Widget], widget: &Widget) -> Vec<controls::Row> {
    let Widget::Neuron { id, neuron_kind, params, .. } = widget else { return Vec::new() };
    if neuron_kind != neural::CALL_KIND {
        return Vec::new();
    }
    let current = params.get("function").and_then(neural::Value::as_atom).and_then(neural::Atom::as_str).unwrap_or_default();
    let text = |value: &str| DslValue::String(value.to_string());
    let mut rows: Vec<controls::Row> = document_functions(widgets)
        .into_iter()
        .map(|(function, name, _)| controls::Row {
            key: format!("{id}.function.{function}"),
            label: ports::Label { en: format!("Function: {name}"), de: format!("Funktion: {name}") },
            action: "patchFlowWidgets".to_string(),
            args: fields([("widgetIds", DslValue::Array(vec![text(id)])), ("field", text("function")), ("value", text(function))]),
            active: function == current,
            input: None,
        })
        .collect();
    if let Some(path) = function_path(widgets, current) {
        let view = fields([("path", DslValue::Array(path.iter().map(|step| text(step)).collect())), ("open", DslValue::Bool(true))]);
        rows.push(controls::Row { key: format!("{id}.definition"), label: ports::Label { en: "Go to definition".to_string(), de: "Zur Definition".to_string() }, action: "setClusterView".to_string(), args: fields([("view", view)]), active: false, input: None });
    }
    rows
}

/// 🧩️ Appends the section when a selected node calls a function.
pub(super) fn append_call_section(builder: PanelTreeBuilder, widgets: &[Widget], selected: &[&Widget], locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<PanelTreeBuilder> {
    let rows: Vec<controls::Row> = selected.iter().flat_map(|widget| rows(widgets, widget)).collect();
    if rows.is_empty() {
        return Ok(builder);
    }
    let title = semio_plugin::surface_name(locale, "Function", "Funktion");
    builder.window_section(windows, "flow-play-inspector.function", Some(ui_label(title)?), true, &rows, |row| control_item(row, locale))
}
