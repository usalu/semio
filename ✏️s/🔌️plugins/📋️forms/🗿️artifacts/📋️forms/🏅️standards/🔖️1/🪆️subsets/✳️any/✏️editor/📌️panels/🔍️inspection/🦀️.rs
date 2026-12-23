//! 🔍️ Forms metadata, field and step editing driven by framework-owned selection.

use crate::editor::forms::support::ui_label;
pub use semio_s_artifact_forms_forms_tests::editor::forms::panels::inspection::schema;
pub use semio_s_artifact_forms_forms_tests_2::editor::forms::panels::inspection::controls;
#[path = "🫥️visibility/🦀️.rs"]
mod visibility;

/// 🎛️ Editable question fields in their presentation order.
pub fn question_fields(kind: &str) -> Vec<&'static str> {
    let mut fields = vec!["label", "kind", "description", "required"];
    fields.extend_from_slice(match kind {
        "text" | "longText" | "email" | "url" | "phone" => &["placeholder", "default", "rules.minLength", "rules.maxLength", "rules.pattern", "rules.message"],
        "number" | "slider" => &["default", "min", "max", "step", "unit", "rules.message"],
        "boolean" | "color" => &["default"],
        "date" | "time" | "dateTime" => &["default", "rules.earliest", "rules.latest", "rules.message"],
        "single" => &["default", "appearance", "allowOther", "options", "optionLines"],
        "multi" => &["default", "appearance", "allowOther", "rules.minSelected", "rules.maxSelected", "rules.message", "options", "optionLines"],
        "rating" => &["appearance", "max"],
        "scale" => &["min", "max", "options", "optionLines"],
        "ranking" => &["options", "optionLines"],
        "matrix" => &["rowLines", "options", "optionLines"],
        "signature" => &[],
        "vector" => &["schema", "step", "fields"],
        "note" => &["text"],
        "image" => &["src", "alt"],
        "file" => &["accept"],
        _ => &["exampleId", "params"],
    });
    fields.push("condition");
    fields
}

/// 🧭️ Resolves stale and transitive framework selection in document order.
pub fn inspection_model(steps: &[crate::FormStep], selected: &[String]) -> schema::FormsInspection {
    let selected: std::collections::HashSet<&str> = selected.iter().map(String::as_str).collect();
    if let Some(step) = steps.iter().find(|step| selected.contains(crate::schema::forms_play_step_tree_id(&step.id).as_str())) {
        return schema::FormsInspection { scope: "step".into(), ids: vec![step.id.clone()], fields: vec!["title".into(), "description".into()] };
    }
    let questions: Vec<&crate::FormQuestion> = steps.iter().flat_map(|step| &step.blocks).filter(|question| selected.contains(question.id.as_str())).collect();
    let Some(first) = questions.first() else {
        return schema::FormsInspection { scope: "form".into(), ids: Vec::new(), fields: vec!["title".into()] };
    };
    let fields = question_fields(&first.kind).into_iter().filter(|field| questions.iter().all(|question| question_fields(&question.kind).contains(field))).map(str::to_owned).collect();
    schema::FormsInspection { scope: "question".into(), ids: questions.iter().map(|question| question.id.clone()).collect(), fields }
}
use crate::{forms_steps, FormsSnapshot};
use semio_plugin::tree_item_desc;
use semio_plugin::ui_node_list;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

//#region 🔖️Constants
pub const FORMS_PLAY_BODY_INSPECTION: &str = "forms.play.inspection";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(FORMS_PLAY_BODY_INSPECTION.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🛠️ Every editable row emits an existing typed command; selection stays ephemeral and framework-owned.
pub fn render(
    spec: &FormsSnapshot,
    config: &crate::forms_config::FormsConfig,
    selected: &[String],
    view: &semio_plugin::ViewModel,
    windows: &semio_plugin::TreeWindows<'_>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    use controls::*;
    use crate::editor::forms::support::{ui_value_map, ui_value_text};
    let labels = crate::editor::forms::terminology::forms_play_labels(view);
    const ROOT: &str = "forms-play-inspector";
    let steps = forms_steps(spec);
    let model = inspection_model(&steps, selected);
    let summary = ui_node_list([
        text_row(&format!("{ROOT}.title"), labels.title.as_str(), spec.title.as_deref().unwrap_or(""), "updateForm", ui_value_map([])?),
        tree_item_desc(format!("{ROOT}.steps"), labels.steps.as_str(), Some(steps.len().to_string())),
        tree_item_desc(format!("{ROOT}.questions"), labels.questions.as_str(), Some(steps.iter().map(|step| step.blocks.len()).sum::<usize>().to_string())),
    ])?;
    let mut panel = PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.summary"), Some(ui_label(labels.form_fallback_title.as_str())?), true, summary)?;
    if model.scope == "form" {
        let definition = &spec.definition;
        let welcome = definition.welcome.clone().unwrap_or_default();
        let thanks = definition.thanks.clone().unwrap_or_default();
        let settings = definition.settings.clone().unwrap_or_default();
        let form_row = |field: &str, label: &str, kind: semio_ui_contract::InputKind, value: &str| -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
            let id = format!("{ROOT}.form.{field}");
            if !fits(value) { return tree_item_desc(id, label, Some(semio_ui_contract::UI_TEXT_CLIP_MARK.to_string())); }
            input_row(&id, label, kind, value, "patchForm", arguments(vec![("field", ui_value_text(field)?)])?)
        };
        let flag_row = |field: &str, label: &str, on: bool| -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
            row(&format!("{ROOT}.form.{field}"), label, semio_ui_contract::toggle(on).text(ui_label(label)?), "patchForm", arguments(vec![("field", ui_value_text(field)?)])?)
        };
        use semio_ui_contract::InputKind::{LongText, Number, Text};
        let welcome_rows = ui_node_list([
            form_row("description", labels.form_description.as_str(), LongText, definition.description.as_deref().unwrap_or("")),
            form_row("welcome.title", labels.welcome_title.as_str(), Text, welcome.title.as_deref().unwrap_or("")),
            form_row("welcome.text", labels.welcome_text.as_str(), LongText, welcome.text.as_deref().unwrap_or("")),
            form_row("welcome.button", labels.welcome_button.as_str(), Text, welcome.button.as_deref().unwrap_or("")),
        ])?;
        let thanks_rows = ui_node_list([
            form_row("thanks.title", labels.thanks_title.as_str(), Text, thanks.title.as_deref().unwrap_or("")),
            form_row("thanks.text", labels.thanks_text.as_str(), LongText, thanks.text.as_deref().unwrap_or("")),
        ])?;
        let setting_rows = ui_node_list([
            form_row("submitLabel", labels.submit_label.as_str(), Text, settings.submit_label.as_deref().unwrap_or("")),
            flag_row("showProgress", labels.show_progress.as_str(), settings.show_progress != Some(false)),
            flag_row("review", labels.review_step.as_str(), settings.review == Some(true)),
            flag_row("closed", labels.closed_form.as_str(), settings.closed == Some(true)),
            form_row("responseLimit", labels.response_limit.as_str(), Number, &settings.response_limit.map(|limit| limit.to_string()).unwrap_or_default()),
        ])?;
        panel = panel
            .section(format!("{ROOT}.welcome"), Some(ui_label(labels.welcome_screen.as_str())?), true, welcome_rows)?
            .section(format!("{ROOT}.thanks"), Some(ui_label(labels.thanks_screen.as_str())?), false, thanks_rows)?
            .section(format!("{ROOT}.settings"), Some(ui_label(labels.form_settings.as_str())?), false, setting_rows)?;
    } else if model.scope == "step" {
        let step = steps.iter().find(|step| step.id == model.ids[0]).unwrap();
        let args = |field: &str| arguments(vec![("field", ui_value_text(field)?), ("stepId", ui_value_text(&step.id)?)]);
        let rows = ui_node_list([
            text_row(&format!("{ROOT}.step.title"), labels.title.as_str(), &step.title, "patchStep", args("title")?),
            text_row(&format!("{ROOT}.step.description"), labels.description.as_str(), step.description.as_deref().unwrap_or(""), "patchStep", args("description")?),
            button(&format!("{ROOT}.step.remove"), labels.remove.as_str(), "removeStep", arguments(vec![("stepId", ui_value_text(&step.id)?)])?),
        ])?;
        panel = panel.section(format!("{ROOT}.step"), Some(ui_label(&step.title)?), true, rows)?;
        panel = visibility::section(panel, windows, &steps, crate::editor::forms::questions::visibility::ConditionTarget::Step(&step.id), view)?;
    } else if model.scope == "question" {
        let question = steps.iter().flat_map(|step| &step.blocks).find(|question| question.id == model.ids[0]).unwrap();
        let fields: Vec<&str> = model.fields.iter().map(String::as_str).filter(|field| !["options", "fields", "condition", "params"].contains(field)).filter(|field| model.ids.len() == 1 || !["optionLines", "rowLines"].contains(field)).collect();
        panel = panel.window_section(windows, &format!("{ROOT}.question"), Some(ui_label(&question.label)?), true, &fields, |field| scalar_row(question, &model.ids, field, view, config))?;
        if model.ids.len() == 1 {
            panel = visibility::section(panel, windows, &steps, crate::editor::forms::questions::visibility::ConditionTarget::Question(&question.id), view)?;
            if let Some(options) = &question.options {
                if options.is_empty() { panel = panel.section(format!("{ROOT}.options.empty"), None, true, ui_node_list([tree_item_desc(format!("{ROOT}.options.hint"), labels.empty_options.as_str(), None)])?)?; }
                panel = panel.window_section(windows, &format!("{ROOT}.options"), Some(ui_label(labels.options.as_str())?), true, options, |option| option_row(question, option, labels))?;
                panel = panel.section(format!("{ROOT}.options.actions"), None, true, ui_node_list([button(&format!("{ROOT}.options.add"), labels.add_option.as_str(), "addQuestionOption", arguments(vec![("label", ui_value_text(labels.option.as_str())?), ("questionId", ui_value_text(&question.id)?)])?)])?)?;
            }
            if let Some(fields) = &question.fields {
                panel = panel.window_section(windows, &format!("{ROOT}.vector"), Some(ui_label(labels.kind_vector.as_str())?), true, fields, |field| vector_row(question, field, labels))?;
                let key = (1..).map(|index| format!("v{index}")).find(|key| !fields.iter().any(|field| &field.key == key)).unwrap();
                panel = panel.section(format!("{ROOT}.vector.actions"), None, true, ui_node_list([button(&format!("{ROOT}.vector.add"), labels.add_vector_field.as_str(), "addVectorField", arguments(vec![("fieldKey", ui_value_text(key)?), ("questionId", ui_value_text(&question.id)?)])?)])?)?;
            }
            if crate::schema::is_extension_question_kind(&question.kind) {
                let contributions = crate::editor::forms::contributions::parse_contributions(config);
                let extension = crate::editor::forms::contributions::render_extension_question(question, &semio_framework_pack_json::Object::new(), &contributions, crate::question_extensions::ExtensionSurface::Blueprint, true, labels)?;
                panel = panel.section(format!("{ROOT}.extension"), Some(ui_label(labels.parameters.as_str())?), true, ui_node_list([Ok(extension)])?)?;
            }
            panel = panel.section(format!("{ROOT}.question.actions"), None, true, ui_node_list([button(&format!("{ROOT}.question.remove"), labels.remove.as_str(), "removeBlock", arguments(vec![("questionId", ui_value_text(&question.id)?)])?)])?)?;
        }
    }
    panel.build()
}
//#endregion 🔖️Render

//#region 🧪️Tests


//#endregion 🧪️Tests
