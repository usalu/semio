//! 🖐️ Handcrafted panels: the rows and the panel tree a signature window of a norm workspace is drawn with, and the window kind it is declared with. Building blocks only: which rows, groups and labels a window shows is the norm's own.
//!
//! 🔗️ Layout and modes: [`crate::Workspace`]; selection mirror: `PanelTreeBuilder::interaction_domain`; edits go through the `setField` and `insertItem` actions of the editor.

use crate::*;
use semio_plugin::InteractionRef;

//#region 🔖️Panel
/// 🌳️ One window body: a panel tree whose entity rows select in the interaction domain of the artifact, built section by section against the shared tree window ledger.
pub struct Panel<'a, 'w> {
    tree: PanelTreeBuilder,
    windows: &'a TreeWindows<'w>,
}

impl<'a, 'w> Panel<'a, 'w> {
    /// 🌳️ An empty panel `namespace` whose rows select in `domain` through `controller`.
    pub fn new(namespace: &str, windows: &'a TreeWindows<'w>, controller: &'static str, domain: &str) -> UiAssemblyResult<Self> {
        Ok(Self { tree: PanelTreeBuilder::new(namespace)?.interaction_domain(controller, domain.to_owned())?, windows })
    }

    /// 📋️ A section of a few fixed rows, outside the window ledger.
    pub fn fixed(self, id: &str, label: &str, open: bool, rows: Vec<BuiltNode>) -> UiAssemblyResult<Self> {
        Ok(Self { tree: self.tree.section(id, Some(norm_ui_label(label)?), open, ui_node_list(rows.into_iter().map(Ok))?)?, windows: self.windows })
    }

    /// 🪟️ A windowed section of one row per entry, `empty` standing in for an empty list.
    pub fn windowed<T>(self, id: &str, label: &str, open: bool, entries: &[T], empty: &str, row: impl FnMut(&T) -> UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<Self> {
        Ok(Self { tree: self.tree.window_section_or_placeholder(self.windows, id, Some(norm_ui_label(label)?), open, entries, row, norm_ui_label(empty)?)?, windows: self.windows })
    }

    /// 🌳️ The finished tree.
    pub fn build(self) -> UiAssemblyResult<BuiltNode> {
        self.tree.build()
    }
}

/// 🧱️ Window bodies stacked in one column, the drawing above the rows that edit it.
pub fn stack(children: Vec<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    ui::column().try_children(children).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))
}
//#endregion 🔖️Panel

//#region 🔖️Rows
/// 📄️ A read-only row, the description line carrying the second column of a table twin.
pub fn info_row(id: &str, label: &str, description: Option<String>) -> UiAssemblyResult<BuiltNode> {
    tree_item_desc(id, norm_ui_label(label)?, description)
}

/// 🎯️ A row that selects the entity `id` of `collection` in the interaction domain: the same address the outliner and the viewport use.
pub fn pick_row(collection: &str, id: &str, label: &str, description: Option<String>, selected: bool) -> UiAssemblyResult<BuiltNode> {
    let address = crate::protocol::wire::encode_scoped_identity(&[collection, id]).map_err(|_| ui_error("ui.node.id"))?;
    let mut item = ui::tree_item(norm_ui_label(label)?).try_id(address).map_err(|_| ui_error("ui.node.id"))?.granularity(ui_text("entity")?).selected(selected);
    if let Some(description) = description {
        item = item.description(ui_text(description)?);
    }
    item.try_build().map_err(|_| ui_error("ui.node.build"))
}

/// 🎹️ A row that raises the editor action `action` with `args` when activated; keyboard and touch operate it like any row.
pub fn action_row(controller: &'static str, id: &str, label: &str, description: Option<String>, action: &str, args: Vec<(&str, UiValue)>) -> UiAssemblyResult<BuiltNode> {
    tree_item_with_action(id, norm_ui_label(label)?, description, norm_action(controller, action, Some(action_args_map(args)?))?)
}

/// ✏️ A row with a text input that writes `path` through `setField` when confirmed.
pub fn text_input_row(controller: &'static str, id: &str, label: &str, value: &str, path: &str) -> UiAssemblyResult<BuiltNode> {
    let input = ui::input(InputKind::Text).value(ui_text(value)?).commit(ui_text("blur")?).try_id(format!("{id}.input")).map_err(|_| ui_error("ui.node.id"))?;
    let bound = bind_on(input, Trigger::Commit, controller, "setField", action_args_map(vec![("path", ui_value_text(path)?)])?)?.try_label(label).map_err(|_| ui_error("ui.node.label"))?;
    control_row(id, label, bound.into())
}

/// 🔢️ A row with a number input that writes `path` through `setField` when confirmed.
pub fn number_input_row(controller: &'static str, id: &str, label: &str, value: f64, path: &str) -> UiAssemblyResult<BuiltNode> {
    let input = ui::input(InputKind::Number).try_id(format!("{id}.input")).map_err(|_| ui_error("ui.node.id"))?.number(value).commit(ui_text("blur")?).draft_target(ui_text(path)?);
    let bound = bind_on(input, Trigger::Commit, controller, "setField", action_args_map(vec![("path", ui_value_text(path)?)])?)?.try_label(label).map_err(|_| ui_error("ui.node.label"))?;
    control_row(id, label, bound.into())
}
//#endregion 🔖️Rows

//#region 🔖️Text
/// 🆔️ The entity ids a selection stands for: the second segment of every `collection/id` address, any other id as it is.
pub fn picked_ids(picked: &[String]) -> Vec<String> {
    picked
        .iter()
        .map(|address| {
            let base = address.split('#').next().unwrap_or(address);
            match crate::protocol::wire::decode_scoped_identity(base) {
                Ok(segments) => segments.last().map_or_else(|| base.to_owned(), |id| (*id).to_owned()),
                Err(_) => base.to_owned(),
            }
        })
        .collect()
}

/// 🚦️ A check status as glyph and word, so no status rests on colour alone.
pub fn status_word(status: CheckStatus, locale: Locale) -> String {
    let (glyph, en, de) = match status {
        CheckStatus::Pass => ("✔", "Pass", "Erfüllt"),
        CheckStatus::Warning => ("▲", "Warning", "Warnung"),
        CheckStatus::Fail => ("✖", "Fail", "Nicht erfüllt"),
        CheckStatus::NotApplicable => ("–", "Not applicable", "Nicht anwendbar"),
        CheckStatus::UnverifiedBasis => ("?", "Unverified basis", "Unbelegte Grundlage"),
        CheckStatus::Info => ("ℹ", "Info", "Hinweis"),
    };
    format!("{glyph} {}", chrome(en, de, locale))
}

/// 🔢️ A number in the decimal notation of `locale`, trailing zeros dropped.
pub fn number_text(value: f64, locale: Locale) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    let text = if text.is_empty() || text == "-0" { "0" } else { text };
    if locale == Locale::De { text.replace('.', ",") } else { text.to_owned() }
}
//#endregion 🔖️Text

//#region 🔖️Window
/// 🪟️ The window kind of a signature window: a `Canvas2d` surface bound to the interaction domain of the artifact so its rows select and highlight with the model.
pub fn work_window_definition(variant: &str, role: &str, label: LocalizedLabel, body_key: &str, icon_id: &str) -> WindowKindDefinition {
    WindowKindDefinition { interactions: vec![InteractionRef::new(format!("norm.{variant}"))], ..window_definition(&visual_window_id(variant, role), label, body_key, icon_id) }
}
//#endregion 🔖️Window

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
