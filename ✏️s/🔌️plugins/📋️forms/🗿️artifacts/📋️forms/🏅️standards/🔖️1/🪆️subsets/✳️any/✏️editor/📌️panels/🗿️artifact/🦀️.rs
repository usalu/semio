//! 📄️ Forms play app panel — the document tree: steps and their questions.
//!
//! 🪟️ BOTH levels are virtualised the framework way: the steps section is a windowed container and
//! every step row is a windowed container over its own questions
//! (`semio_plugin::tree_window_item`). Each publishes its FULL extent through
//! `TreeWindow { total, offset }` and materialises only the slice the host asked for
//! (`ViewModel::tree_windows`, read once per render as [`TreeWindows`]), so a real form — many steps
//! × many questions per step — scrolls as one document, with no page cursor and no `+N` row.
//!
//! 🎯️ Rows carry a `granularity` and no binding of their own: the tree root owns the single
//! `interactionSelect` binding [`PanelTreeBuilder::interaction_domain`] stamps.

use crate::editor::forms::terminology::FormsLabels;
use crate::forms_config::{FormsConfig, ImportPreview, ImportProblem};
use crate::editor::forms::support::{forms_action, ui_admit, ui_label, ui_value_bool, ui_value_map, ui_value_text, FORMS_INTERACTION_FIELDS, FORMS_INTERACTION_GRANULARITY_FIELD, FORMS_INTERACTION_GRANULARITY_SECTION, FORMS_PLAY_APP_ID};
use crate::schema::forms_play_step_tree_id;
use crate::{forms_steps, FormQuestion, FormStep, FormsSnapshot};
use semio_plugin::{Buildable, HasBase};
use semio_plugin::tree_window_item;
use semio_plugin::{tree_item_with_action, ui_node_list};
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract as ui;

//#region 🔖️Constants
pub const FORMS_PLAY_BODY_ARTIFACT: &str = "forms.play.artifact";
pub const FORMS_PLAY_DOCUMENT_ROOT: &str = "forms-play-document";
pub const FORMS_PLAY_DOCUMENT_STEPS: &str = "forms-play-document.steps";
pub const FORMS_PLAY_DOCUMENT_TRANSFER: &str = "forms-play-document.transfer";
pub const FORMS_PLAY_DOCUMENT_IMPORT: &str = "forms-play-document.import";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(FORMS_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Rows
fn ui_text(value: &str, code: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", code))
}

/// 🎯️ One question row: a `"field"` pick target keyed by its own raw id, draggable, binding nothing.
fn question_row(question: &FormQuestion) -> UiAssemblyResult<BuiltNode> {
    let builder = ui::tree_item(ui_label(&question.label)?)
        .try_id(&question.id)
        .map_err(|_| PluginAssemblyError::new("ui.document", "forms question id admission failed"))?
        .description(ui_text(&question.kind, "forms question kind admission failed")?)
        .icon(ui_text("help-circle", "forms question icon admission failed")?)
        .draggable(true)
        .granularity(ui_text(FORMS_INTERACTION_GRANULARITY_FIELD, "forms field granularity admission failed")?);
    builder.try_build().map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "forms question row admission failed"))
}

/// 🎯️ One step row: a `"section"` pick target keyed by its canonical tree id, draggable, and itself
/// a windowed container over the questions it owns.
fn step_row(step: &FormStep, query: &str, windows: &TreeWindows<'_>, labels: &FormsLabels) -> UiAssemblyResult<BuiltNode> {
    let id = forms_play_step_tree_id(&step.id);
    let item = ui::tree_item(ui_label(&step.title)?)
        .try_id(&id)
        .map_err(|_| PluginAssemblyError::new("ui.document", "forms step id admission failed"))?
        .description(UiText::clipped(&if step.blocks.is_empty() { labels.empty_page.as_str().to_owned() } else { format!("{} {}", step.blocks.len(), labels.questions.as_str()) }))
        .icon(ui_text("list-tree", "forms step icon admission failed")?)
        .draggable(true)
        .granularity(ui_text(FORMS_INTERACTION_GRANULARITY_SECTION, "forms section granularity admission failed")?);
    if query.is_empty() || step.title.to_lowercase().contains(query) {
        return tree_window_item(windows, item, &id, true, &step.blocks, question_row);
    }
    let found: Vec<FormQuestion> = step.blocks.iter().filter(|question| matches(question, query)).cloned().collect();
    tree_window_item(windows, item, &id, true, &found, question_row)
}

fn matches(question: &FormQuestion, query: &str) -> bool {
    question.label.to_lowercase().contains(query) || question.kind.to_lowercase().contains(query)
}
//#endregion 🔖️Rows

//#region 🔖️Transfer
fn transfer_row(id: &str, label: &str, action: &str, format: Option<(&str, bool)>) -> UiAssemblyResult<BuiltNode> {
    let args = match format {
        Some((format, responses)) => Some(ui_value_map([("format", ui_value_text(format)?), ("responses", ui_value_bool(responses))])?),
        None => None,
    };
    tree_item_with_action(format!("{FORMS_PLAY_DOCUMENT_TRANSFER}.{id}"), ui_label(label)?, None, forms_action(action, args)?)
}

fn info_row(id: String, text: &str) -> UiAssemblyResult<BuiltNode> {
    ui_admit(ui_admit(ui::tree_item(ui_label(UiText::clipped(text).as_str())?).try_id(&id))?.try_build())
}

fn location(problem: &ImportProblem, labels: &FormsLabels) -> Option<String> {
    let mut parts = Vec::new();
    if problem.line > 0 { parts.push(format!("{} {}", labels.import_row.as_str(), problem.line)); }
    if problem.column > 0 { parts.push(format!("{} {}", labels.import_column.as_str(), problem.column)); }
    if !problem.path.is_empty() { parts.push(if problem.column == 0 && problem.line > 0 { format!("{} {}", labels.import_column.as_str(), problem.path) } else { problem.path.clone() }); }
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// 🔍️ The rows of a waiting import: what it changes or where it is wrong, then the decision.
fn preview_lines(preview: &ImportPreview, labels: &FormsLabels) -> Vec<String> {
    let mut lines = vec![preview.name.clone()];
    if let Some(problem) = &preview.problem {
        lines.push(labels.import_error(&problem.code).to_string());
        lines.extend(location(problem, labels));
    }
    if let Some(summary) = &preview.summary {
        if summary.changes_nothing() { lines.push(labels.import_nothing.as_str().to_string()); }
        if summary.title { lines.push(labels.import_title_changes.as_str().to_string()); }
        if summary.settings { lines.push(labels.import_settings_change.as_str().to_string()); }
        for (count, label) in [
            (summary.pages_added, &labels.import_pages_added),
            (summary.pages_removed, &labels.import_pages_removed),
            (summary.questions_added, &labels.import_questions_added),
            (summary.questions_removed, &labels.import_questions_removed),
            (summary.questions_changed, &labels.import_questions_changed),
            (summary.responses_added, &labels.import_responses_added),
            (summary.responses_present, &labels.import_responses_present),
        ] {
            if count > 0 { lines.push(format!("{}: {count}", label.as_str())); }
        }
        lines.extend(summary.added.iter().map(|label| format!("+ {label}")));
        lines.extend(summary.removed.iter().map(|label| format!("− {label}")));
    }
    lines
}
//#endregion 🔖️Transfer

//#region 🔖️Render
/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: item ids are the SAME canonical
/// `fields` domain target ids `FormsPlayApp::interaction_topology` declares — steps at the "section"
/// granularity via `forms_play_step_tree_id`, questions at the "field" granularity via their own raw
/// id — the framework stamps this tree's selection/hover presence from that domain
/// (`.interaction_domain`) and prunes stale ids through that same topology, so no per-item click
/// action is declared here anymore (clicks are translated into `interactionSelect` generically)?.
pub fn render(spec: &FormsSnapshot, config: &FormsConfig, labels: &FormsLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let steps = forms_steps(spec);
    let (drop_action, drop_args) = forms_action("dropQuestionKind", None)?;
    if drop_args.is_some() {
        return Err(PluginAssemblyError::new("ui.action-argument", "forms drop action must not carry arguments"));
    }
    let mut tree = PanelTreeBuilder::new(FORMS_PLAY_DOCUMENT_ROOT)?;
    let preview = semio_framework_pack_json::from_json_str::<ImportPreview>(&config.import_preview, semio_framework_pack_json::JsonMemberPolicy::Reject).ok();
    if let Some(preview) = &preview {
        let mut rows = Vec::new();
        for (index, line) in preview_lines(preview, labels).iter().enumerate() {
            rows.push(info_row(format!("{FORMS_PLAY_DOCUMENT_IMPORT}.{index}"), line)?);
        }
        if preview.summary.is_some() {
            let apply = if config.import_document.is_empty() { &labels.import_apply_again } else { &labels.import_apply };
            rows.push(transfer_row("apply", apply.as_str(), "applyImport", None)?);
        }
        rows.push(transfer_row("cancel", labels.import_cancel.as_str(), "cancelImport", None)?);
        tree = tree.section(FORMS_PLAY_DOCUMENT_IMPORT, Some(ui_label(labels.import_preview.as_str())?), true, ui_node_list(rows.into_iter().map(Ok))?)?;
    }
    let query = config.outline_search.trim().to_lowercase();
    let found: Vec<FormStep> = steps.iter().filter(|step| query.is_empty() || step.title.to_lowercase().contains(&query) || step.blocks.iter().any(|question| matches(question, &query))).cloned().collect();
    let (search, search_args) = forms_action("searchOutline", Some(ui_value_map([])?))?;
    let search_args = search_args.ok_or_else(|| PluginAssemblyError::new("ui.action-argument", "forms search action needs arguments"))?;
    let placeholder = if steps.is_empty() { labels.empty_outline.as_str() } else { labels.search_no_match.as_str() };
    tree.search_field(labels.search_outline.as_str(), &config.outline_search, search, search_args)?
        .window_section_or_placeholder(
            windows,
            FORMS_PLAY_DOCUMENT_STEPS,
            Some(ui_label(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL)?),
            true,
            &found,
            |step| step_row(step, &query, windows, labels),
            placeholder,
        )?
        .section(FORMS_PLAY_DOCUMENT_TRANSFER, Some(ui_label(labels.actions.as_str())?), false, ui_node_list([
            transfer_row("import", labels.import_file.as_str(), "importForm", None),
            transfer_row("export", labels.export_backup.as_str(), "exportSnapshot", Some(("forms", true))),
            transfer_row("export-json", labels.export_backup_json.as_str(), "exportSnapshot", Some(("json", true))),
            transfer_row("export-zip", labels.export_backup_zip.as_str(), "exportSnapshot", Some(("zip", true))),
            transfer_row("export-design", labels.export_design.as_str(), "exportSnapshot", Some(("forms", false))),
            transfer_row("copy-link", labels.copy_link.as_str(), "exportSnapshot", Some(("link", false))),
        ])?)?
        .interaction_domain(FORMS_PLAY_APP_ID, FORMS_INTERACTION_FIELDS)?
        .drop_action(drop_action)
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
