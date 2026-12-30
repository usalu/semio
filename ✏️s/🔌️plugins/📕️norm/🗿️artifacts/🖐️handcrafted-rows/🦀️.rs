//! 🧱️ The row helpers every handcrafted Eurocode signature window is built from: the context a window reads (controller and locale), a typed number row that commits `setField`, the insert, remove, choice and step rows of the event-sourced list commands, and the table twin row. Mounted by `#[path]` into the handcrafted module of each norm, so every norm states them once and the app-surface kit stays untouched.

use semio_framework_value::DslValue;
use semio_plugin::{tree_item_desc, BuiltNode, UiAssemblyResult, UiValue};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{action_row, info_row};
use semio_s_plugin_norm_app_surface::{action_args_map, chrome, control_row, field_controls, format_quantity_text, norm_ui_label, ui_error, ui_value_text, FieldControl, FieldView, UnitDisplay};
use semio_ui_locale::Locale;

//#region 🔖️Context
/// 🧭️ What a signature window reads: the controller its controls dispatch to (`None` keeps the window read-only) and the locale.
#[derive(Clone, Copy)]
pub struct Cx {
    pub controller: Option<&'static str>,
    pub locale: Locale,
}

impl Cx {
    pub fn say(&self, en: &str, de: &str) -> String {
        chrome(en, de, self.locale)
    }

    pub fn number(&self, value: f64, precision: u16) -> String {
        semio_s_plugin_norm_app_surface::format_number(value, precision, self.locale)
    }
}

/// 🔢️ One document number: a typed input that commits `setField` on `path` when the window edits, one text row `value unit` when it only reads.
pub fn number_row(cx: &Cx, id: &str, label: &str, path: &str, value: f64, unit: &UnitDisplay, precision: u16, range: Option<(f64, f64)>) -> UiAssemblyResult<BuiltNode> {
    let Some(controller) = cx.controller else { return info_row(id, label, Some(format_quantity_text(value, unit, precision, cx.locale))) };
    let mut view = FieldView::new(path, label, FieldControl::Quantity { unit: unit.clone() });
    view.precision = precision;
    view.range = range;
    let control = field_controls(&view, &DslValue::float(value), id, controller, cx.locale, &semio_plugin::TreeWindows::unhosted())?.into_iter().last().ok_or_else(|| ui_error("ui.node.child"))?;
    control_row(id, &view.labelled(), control)
}

/// ➕ A row that inserts `row` into the list `path` at `index` through `insertItem`; `None` while the window only reads.
pub fn insert_row(cx: &Cx, id: &str, label: &str, path: &str, index: usize, row: Option<UiValue>) -> UiAssemblyResult<Option<BuiltNode>> {
    let Some(controller) = cx.controller else { return Ok(None) };
    let mut args = vec![("path", ui_value_text(path)?), ("index", UiValue::Number(index as f64))];
    if let Some(row) = row {
        args.push(("value", row));
    }
    action_row(controller, id, &format!("＋ {label}"), None, "insertItem", args).map(Some)
}

/// ➖ A row that removes the entry `index` of the list `path` through `removeItem`; `None` while the window only reads.
pub fn remove_row(cx: &Cx, id: &str, label: &str, path: &str, index: usize) -> UiAssemblyResult<Option<BuiltNode>> {
    let Some(controller) = cx.controller else { return Ok(None) };
    action_row(controller, id, &format!("✕ {label}"), None, "removeItem", vec![("path", ui_value_text(path)?), ("index", UiValue::Number(index as f64))]).map(Some)
}

/// 🔘️ One option of a choice written with `setField`: `●` marks the chosen one and the words "selected" / "not selected" repeat it, so the state is never colour alone.
pub fn choice_row(cx: &Cx, id: &str, label: &str, detail: &str, path: &str, value: UiValue, chosen: bool) -> UiAssemblyResult<BuiltNode> {
    let state = cx.say(if chosen { "selected" } else { "not selected" }, if chosen { "gewählt" } else { "nicht gewählt" });
    let text = format!("{} {label}", if chosen { "●" } else { "○" });
    let description = Some(format!("{state} · {detail}"));
    match cx.controller {
        Some(controller) => action_row(controller, id, &text, description, "setField", vec![("path", ui_value_text(path)?), ("value", value)]),
        None => tree_item_desc(id, norm_ui_label(text)?, description),
    }
}

/// 🧱️ A row of the table twin: the label and its cells joined by `·`.
pub fn table_row(id: String, label: &str, cells: &[String]) -> UiAssemblyResult<BuiltNode> {
    tree_item_desc(id, norm_ui_label(label)?, Some(cells.join(" · ")))
}

/// 🔢️ A `UiValue` map of text and number entries, the row an `insertItem` carries.
pub fn row_value(entries: Vec<(&str, UiValue)>) -> UiAssemblyResult<UiValue> {
    action_args_map(entries)
}

/// ↔️ The rows that step a text field to the previous and the next value of its list through `setField`; none while the window only reads.
pub fn action_pair(cx: &Cx, id: &str, path: &str, before: Option<String>, after: Option<String>) -> UiAssemblyResult<Vec<BuiltNode>> {
    let Some(controller) = cx.controller else { return Ok(Vec::new()) };
    let mut rows = Vec::new();
    if let Some(value) = before {
        rows.push(action_row(controller, &format!("{id}.previous"), &format!("◂ {value}"), None, "setField", vec![("path", ui_value_text(path)?), ("value", ui_value_text(&value)?)])?);
    }
    if let Some(value) = after {
        rows.push(action_row(controller, &format!("{id}.next"), &format!("{value} ▸"), None, "setField", vec![("path", ui_value_text(path)?), ("value", ui_value_text(&value)?)])?);
    }
    Ok(rows)
}
//#endregion 🔖️Context
