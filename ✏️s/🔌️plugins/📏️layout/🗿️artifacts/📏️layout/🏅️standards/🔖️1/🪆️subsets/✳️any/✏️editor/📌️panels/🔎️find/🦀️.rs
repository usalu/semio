//! 🔎️ Layout panel — Find and Replace: the query and replacement fields, the two options, how many matches there are and
//! the four verbs. It draws the search the app config remembers; every control dispatches one command.

use crate::terminology::LayoutLabels;
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::tree_item_desc;
use semio_plugin::ui_node_list;
use semio_plugin::BuiltNode;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_s_artifact_layout_layout_editor_commands::config::{LayoutConfig, LayoutFindState};
use semio_s_artifact_layout_layout_editor_commands::find_text::position;
use semio_s_artifact_layout_layout_editor_commands::{layout_action, ui_label, ui_value_map, ui_value_text};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_ui_contract as ui;
use semio_ui_locale::LocalizedLabel;

pub const LAYOUT_PLAY_BODY_FIND: &str = "layout.play.find";
pub const LAYOUT_PLAY_FIND_TAB_ID: &str = "layout.panel.find";
/// 🎯️ The node key of the query field, which the shell focuses for `mod+f`.
pub const LAYOUT_PLAY_FIND_QUERY_KEY: &str = "layout-play-find.query.input";

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(LAYOUT_PLAY_FIND_TAB_ID.into()), label: LocalizedLabel::native("Find and Replace", "Suchen und Ersetzen"), group: PanelGroup::Workbench, body_key: Some(LAYOUT_PLAY_BODY_FIND.into()), children: Vec::new() }
}

fn admit() -> PluginAssemblyError {
    PluginAssemblyError::new("layout.find.capacity", "Layout find panel exceeds its UI capacity")
}

fn text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(admit)
}

/// 🔢️ What the panel says about the matches: empty before a search, `3 of 12` on a match, the count between matches.
pub fn status(document: &LayoutSnapshot, state: &LayoutFindState, labels: &LayoutLabels) -> String {
    if state.query.is_empty() {
        return String::new();
    }
    match position(document, state) {
        (_, 0) => labels.find_none.as_str().to_owned(),
        (Some(at), total) => format!("{at} {} {total}", labels.find_of.as_str()),
        (None, total) => format!("{total} {}", labels.find_matches.as_str()),
    }
}

fn item(id: &str, label: &str, control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(ui::Label(text(label)?)).try_id(id).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

/// ⌨️ A text field that writes one search field on Enter and on leaving; the query field also binds Enter on unchanged text to `findNext`, backwards with Shift.
fn field(id: &str, label: &str, value: &str, name: &str) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = layout_action("setFind", Some(ui_value_map([("field", ui_value_text(name)?)])?))?;
    let mut input = ui::input(InputKind::Text).value(text(value)?).try_id(format!("{id}.input")).map_err(|_| admit())?.try_label(label).map_err(|_| admit())?.commit(text("blur")?).try_on_with(Trigger::Commit, action, args.ok_or_else(admit)?).map_err(|_| admit())?;
    if name == "query" {
        let (action, args) = layout_action("findNext", Some(ui_value_map([("reversible", semio_plugin::UiValue::Bool(true))])?))?;
        input = input.try_on_with(Trigger::Submit, action, args.ok_or_else(admit)?).map_err(|_| admit())?;
    }
    item(id, label, input.try_build().map_err(|_| admit())?)
}

fn option(id: &str, label: &str, name: &str, on: bool) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = layout_action("setFind", Some(ui_value_map([("field", ui_value_text(name)?)])?))?;
    let control = ui::toggle(on).try_id(format!("{id}.input")).map_err(|_| admit())?.try_label(label).map_err(|_| admit())?.try_on_with(Trigger::Change, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    item(id, label, control)
}

fn button(id: &str, label: &str, command: &str) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = layout_action(command, Some(ui_value_map([])?))?;
    let control = ui::button(ui::Label(text(label)?)).try_id(format!("{id}.input")).map_err(|_| admit())?.try_on_with(Trigger::Activate, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    item(id, label, control)
}

pub fn render(document: &LayoutSnapshot, app: &LayoutConfig, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    let state = app.find_state().unwrap_or_default();
    let items = ui_node_list([
        field("layout-play-find.query", labels.find_query.as_str(), &state.query, "query"),
        field("layout-play-find.replacement", labels.find_replacement.as_str(), &state.replacement, "replacement"),
        option("layout-play-find.match-case", labels.match_case.as_str(), "matchCase", state.match_case),
        option("layout-play-find.whole-word", labels.whole_word.as_str(), "wholeWord", state.whole_word),
        tree_item_desc("layout-play-find.status", ui_label(labels.find_status.as_str())?, Some(status(document, &state, labels)).filter(|status| !status.is_empty())),
        button("layout-play-find.previous", labels.find_previous.as_str(), "findPrevious"),
        button("layout-play-find.next", labels.find_next.as_str(), "findNext"),
        button("layout-play-find.replace", labels.replace_one.as_str(), "replaceText"),
        button("layout-play-find.replace-all", labels.replace_all.as_str(), "replaceAllText"),
    ])?;
    PanelTreeBuilder::new("layout-play-find")?.section("layout-play-find.search", Some(ui_label(labels.find_panel.as_str())?), true, items)?.build()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
