//! 🛍️ Forms play app panel — the catalogue: the draggable question-kind palette plus quick actions.
//!
//! 🪟️ The question-kind roster grows with every program contribution, so it is a windowed section:
//! it stamps its FULL extent through `TreeWindow { total, offset }` and materialises only the host's
//! slice (`ViewModel::tree_windows`), never a `+N` row. The two-row `actions` section is a pair of
//! hand-written heterogeneous rows with no entry slice behind it, so it stays a plain section.
//!
//! 🕹️ Deliberately UNBOUND to an interaction domain: a catalogue row is not a pick of the `fields`
//! domain, it is its own `addQuestion`/`addStep` command, so the rows keep their action and their
//! drag payload and stamp no `granularity`.

use crate::forms_config::FormsConfig;
use crate::editor::forms::contributions::{catalogue_kinds, grouped_catalogue, parse_contributions, question_kind_problem_lines};
use crate::editor::forms::support::forms_action;
use semio_framework_pack_json::{object, Value};
use semio_plugin::tree_item_with_action;
use semio_plugin::tree_item_with_action_draggable;
use semio_plugin::ui_node_list;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

#[path = "🧩️templates/🦀️.rs"]
mod templates;

//#region 🔖️Constants
pub const FORMS_PLAY_CATALOGUE_TEMPLATES: &str = "forms-play-catalogue.templates";
pub const FORMS_PLAY_BODY_CATALOGUE: &str = "forms.play.catalogue";
pub const FORMS_PLAY_CATALOGUE_ROOT: &str = "forms-play-catalogue";
pub const FORMS_PLAY_CATALOGUE_KINDS: &str = "forms-play-catalogue.kinds";
pub const FORMS_PLAY_CATALOGUE_ACTIONS: &str = "forms-play-catalogue.actions";
pub const FORMS_PLAY_CATALOGUE_PROBLEMS: &str = "forms-play-catalogue.problems";
pub const FORMS_QUESTION_DRAG_MIME: &str = "application/x-semio-forms-question-kind";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_CATALOGUE_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
        group: PanelGroup::Workbench,
        body_key: Some(FORMS_PLAY_BODY_CATALOGUE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🛍️ One draggable question-kind row — its own `addQuestion` command, not a domain pick.
fn kind_row(kind: &str, label: &str, icon: &semio_plugin::IconName) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let args = crate::editor::forms::support::ui_value_map([("kind", crate::editor::forms::support::ui_value_text(kind)?)])?;
    let drag_data = object([(FORMS_QUESTION_DRAG_MIME.to_string(), Value::String(object([("kind".to_string(), Value::String(kind.to_string()))]).to_string()))]);
    let mut item = tree_item_with_action_draggable(format!("{FORMS_PLAY_CATALOGUE_ROOT}.{kind}"), label, Some(kind.to_string()), forms_action("addBlock", Some(args))?, &drag_data)?;
    if let semio_plugin::Component::TreeItem(props) = &mut item.component {
        props.icon = Some(crate::editor::forms::support::ui_text_value(icon.as_str())?);
    }
    Ok(item)
}

/// 🚨️ A refused contribution; it carries no command.
fn problem_row(position: usize, line: &str) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_ui_contract::{Buildable, HasBase};
    let admit = |_| semio_plugin::PluginAssemblyError::new("ui.catalogue.problem", "question extension problem admission failed");
    let item = semio_ui_contract::tree_item(crate::editor::forms::support::ui_label(line)?).try_id(format!("{FORMS_PLAY_CATALOGUE_PROBLEMS}.{position}")).map_err(admit)?;
    item.try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.catalogue.problem", "question extension problem admission failed"))
}

fn action_row(id: &str, label: &str, icon: &str, action: (semio_plugin::ActionId, Option<semio_plugin::UiValue>)) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut item = tree_item_with_action(id, label, None, action)?;
    if let semio_plugin::Component::TreeItem(props) = &mut item.component {
        props.icon = Some(semio_plugin::UiText::try_from_str(icon).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.catalogue.icon", "fixed catalogue icon admission failed"))?);
    }
    Ok(item)
}

pub fn render(spec: &crate::FormsSnapshot, config: &FormsConfig, view: &semio_plugin::ViewModel, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let labels = crate::editor::forms::terminology::forms_play_labels(view);
    let contributions = parse_contributions(config);
    let kinds = catalogue_kinds(&contributions, view);
    let text_args = crate::editor::forms::support::ui_value_map([("kind", crate::editor::forms::support::ui_value_text("text")?)])?;
    let action_items = ui_node_list([
        action_row("forms-play-catalogue.add-step", labels.add_step.as_str(), "plus", forms_action("addStep", None)?),
        action_row("forms-play-catalogue.add-question", labels.add_text_question.as_str(), "type", forms_action("addBlock", Some(text_args))?),
    ])?;
    let problems = question_kind_problem_lines(&contributions, labels, None);
    let problem_items = ui_node_list(problems.iter().enumerate().map(|(position, line)| problem_row(position, line)))?;
    let mut panel = PanelTreeBuilder::new(FORMS_PLAY_CATALOGUE_ROOT)?;
    if !problems.is_empty() {
        panel = panel.section(FORMS_PLAY_CATALOGUE_PROBLEMS, Some(crate::editor::forms::support::ui_label(labels.extension_problems.as_str())?), true, problem_items)?;
    }
    let has_questions = spec.definition.steps.iter().any(|step| !step.blocks.is_empty());
    let template_rows = templates::TemplateRows { view, windows, labels, kinds: &kinds, has_questions };
    for (group, name, members) in grouped_catalogue(&contributions, view) {
        panel = panel.window_section(windows, &format!("{FORMS_PLAY_CATALOGUE_KINDS}.{group}"), Some(crate::editor::forms::support::ui_label(&name)?), true, &members, |(kind, label, icon)| kind_row(kind, label, icon))?;
    }
    panel
        .window_section(windows, FORMS_PLAY_CATALOGUE_TEMPLATES, Some(crate::editor::forms::support::ui_label(labels.templates.as_str())?), true, &crate::templates::TEMPLATE_SOURCES, |(id, _)| template_rows.row(crate::templates::forms_template(id, view.locale).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.catalogue.template", "bundled template is missing"))?))?
        .section(FORMS_PLAY_CATALOGUE_ACTIONS, Some(crate::editor::forms::support::ui_label(labels.actions.as_str())?), true, action_items)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
