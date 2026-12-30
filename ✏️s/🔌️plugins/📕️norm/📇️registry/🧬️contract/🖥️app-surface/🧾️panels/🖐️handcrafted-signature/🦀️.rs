//! 🖐️ Signature window kit: the pieces a norm composes into the window that draws and edits the domain object of its standard (a section, a wall, a member). Typed field rows, choice rows and item actions commit through the existing event-sourced commands `setField`, `insertItem` and `removeItem`; with no controller the same rows are read-only text, so the viewer shows what the editor edits. See [`super`].

use crate::*;
use semio_framework_value::DslValue;
use semio_s_plugin_norm_structural_scene::Diagram2d;

//#region 🔖️Context
/// 🧭️ What the signature rows of one window read: the document tree, the controller whose commands the rows raise (`None` keeps every row read-only), the field meta of the norm, the locale, the unit system and the tree windows of its body.
#[derive(Clone, Copy)]
pub struct SignatureContext<'a> {
    pub tree: &'a DslValue,
    pub controller: Option<&'static str>,
    pub meta_fn: Option<NormFieldMetaFn>,
    pub locale: Locale,
    pub system: UnitSystem,
    pub windows: &'a TreeWindows<'a>,
}

/// 🧱️ One titled group of a few built rows of a signature window, ordered as the standard orders its clauses; the entries of a document list belong into [`SignatureSection::entries`].
pub struct SignatureGroup {
    pub key: String,
    pub title: String,
    pub rows: Vec<BuiltNode>,
}
//#endregion 🔖️Context

//#region 🔖️Rows
/// 🎛️ One typed, unit-aware row per document path in `paths`, skipping paths the document does not hold; the control of a row raises `setField` for the path.
pub fn signature_field_rows(base: &str, context: &SignatureContext<'_>, paths: &[String]) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut rows = Vec::with_capacity(paths.len());
    for path in paths {
        let Ok(value) = get_value_at_path(context.tree, path) else { continue };
        let mut view = field_view(path, value, context.tree, context.locale, context.meta_fn, context.system);
        view.read_only |= context.controller.is_none();
        let row_id = format!("{base}.field.{path}");
        let controls = field_controls(&view, value, &row_id, context.controller.unwrap_or(""), context.locale, context.windows)?;
        if opens_choice_list(&view, value, &row_id, context.windows) {
            let row = ui::tree_item(norm_ui_label(view.labelled())?).try_id(&row_id).map_err(|_| ui_error("ui.node.id"))?;
            rows.push(row.try_children(controls).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))?);
            continue;
        }
        let column = ui::column().try_children(controls).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))?;
        rows.push(control_row(&row_id, &view.labelled(), column)?);
    }
    Ok(rows)
}

/// 🔘️ How a choice row writes its value.
#[derive(Clone, Debug, PartialEq)]
pub enum ChoiceValue {
    Text(String),
    Number(f64),
}

/// 🔘️ One option of a choice row: the value it writes and its bilingual label.
#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceOption {
    pub value: ChoiceValue,
    pub en: String,
    pub de: String,
    pub detail: Option<String>,
}

/// 🔘️ The options of one field as rows that a click commits with `setField` on `path`; the current option carries a `●` and the words "selected", the others `○`, so the state is never colour alone. Without a controller the rows only describe.
pub fn signature_choice_rows(base: &str, context: &SignatureContext<'_>, path: &str, options: &[ChoiceOption], current: &ChoiceValue) -> UiAssemblyResult<Vec<BuiltNode>> {
    options
        .iter()
        .enumerate()
        .map(|(index, option)| {
            let chosen = &option.value == current;
            let name = chrome(&option.en, &option.de, context.locale);
            let label = format!("{} {name}", if chosen { "●" } else { "○" });
            let state = chrome(if chosen { "selected" } else { "not selected" }, if chosen { "gewählt" } else { "nicht gewählt" }, context.locale);
            let description = Some(option.detail.as_ref().map_or(state.clone(), |detail| format!("{state} · {detail}")));
            let id = format!("{base}.choice.{path}.{index}");
            match context.controller {
                Some(controller) => {
                    let value = match &option.value {
                        ChoiceValue::Text(text) => ui_value_text(text)?,
                        ChoiceValue::Number(number) => UiValue::Number(*number),
                    };
                    tree_item_with_action(id, norm_ui_label(label)?, description, norm_action(controller, "setField", Some(action_args_map(vec![("path", ui_value_text(path)?), ("value", value)])?))?)
                }
                None => tree_item_desc(id, norm_ui_label(label)?, description),
            }
        })
        .collect()
}

/// ➕ A row that inserts `value_json` (a row of the list, as JSON) at `index` of the list at `path` with `insertItem`; `None` without a controller.
pub fn signature_insert_row(base: &str, context: &SignatureContext<'_>, path: &str, index: usize, value_json: &str, en: &str, de: &str) -> UiAssemblyResult<Option<BuiltNode>> {
    let Some(controller) = context.controller else { return Ok(None) };
    let args = action_args_map(vec![("path", ui_value_text(path)?), ("index", UiValue::Number(index as f64)), ("value", ui_value_text(value_json)?)])?;
    tree_item_with_action(format!("{base}.insert.{path}.{index}"), norm_ui_label(format!("＋ {}", chrome(en, de, context.locale)))?, None, norm_action(controller, "insertItem", Some(args))?).map(Some)
}

/// ➖ A row that removes the item at `index` of the list at `path` with `removeItem`; `None` without a controller.
pub fn signature_remove_row(base: &str, context: &SignatureContext<'_>, path: &str, index: usize, en: &str, de: &str) -> UiAssemblyResult<Option<BuiltNode>> {
    let Some(controller) = context.controller else { return Ok(None) };
    let args = action_args_map(vec![("path", ui_value_text(path)?), ("index", UiValue::Number(index as f64))])?;
    tree_item_with_action(format!("{base}.remove.{path}.{index}"), norm_ui_label(format!("✕ {}", chrome(en, de, context.locale)))?, None, norm_action(controller, "removeItem", Some(args))?).map(Some)
}

/// 📋️ A read-only row of a table twin: the label and its cells joined by `·`.
pub fn signature_table_row(id: String, label: &str, cells: &[String]) -> UiAssemblyResult<BuiltNode> {
    tree_item_desc(id, norm_ui_label(label)?, Some(cells.join(" · ")))
}

/// 🚦️ A status row that names its state in words and a glyph, never colour alone.
pub fn signature_status_row(id: String, label: &str, status: CheckStatus, utilisation: Option<f64>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let text = status_glyph_text(status, locale);
    tree_item_desc(id, norm_ui_label(label)?, Some(utilisation.map_or(text.clone(), |ratio| format!("{text} · {}", diagrams2d::format_percent(ratio, locale)))))
}

/// 🚦️ The governing check of the entity `entity_id` whose id starts with `prefix`; `None` when the report holds none.
pub fn signature_worst_check<'a>(report: &'a CheckReport, entity_id: &str, prefix: &str) -> Option<&'a CheckResult> {
    semio_s_plugin_norm_compliance::governing_check(report.checks.iter().filter(|check| check.subject.entity_id == entity_id && check.id.starts_with(prefix)))
}

/// 🆔️ The entity id a selected scene id belongs to: the part before the first `:`, so `beam-B1:notch` selects `beam-B1`.
pub fn signature_entity_of(selected: &str) -> &str {
    selected.split(':').next().unwrap_or(selected)
}
//#endregion 🔖️Rows

//#region 🔖️Window
#[path = "📜️sections/🦀️.rs"]
mod sections;
pub use sections::*;

/// 🔎️ The diagrams of a set whose id starts with one of `prefixes`, in set order; a signature window picks the drawings of its domain object out of the norm's diagram set.
pub fn pick_diagrams(all: &[Diagram2d], prefixes: &[&str]) -> Vec<Diagram2d> {
    all.iter().filter(|diagram| prefixes.iter().any(|prefix| diagram.id.starts_with(prefix))).cloned().collect()
}
//#endregion 🔖️Window
