//! 🔍️ Forms metadata, field and step editing driven by framework-owned selection.

use crate::editor::forms::support::ui_label;
pub use semio_s_artifact_forms_forms_tests::editor::forms::panels::inspection::schema;
pub use semio_s_artifact_forms_forms_tests_2::editor::forms::panels::inspection::controls;
#[path = "🫥️visibility/🦀️.rs"]
mod visibility;
#[path = "../../../🎨️theme/🦀️.rs"]
mod theme;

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
        "calculated" => &["expression", "unit"],
        _ => &["exampleId", "params"],
    });
    if kind == "calculated" { fields.retain(|field| *field != "required"); }
    if crate::schema::definition::is_scorable(kind) { fields.extend(["score.points", "score.correct"]); }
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
/// 🔗️ The names of `target` that will not work, when there are any.
fn reference_section(
    panel: PanelTreeBuilder,
    windows: &semio_plugin::TreeWindows<'_>,
    steps: &[crate::FormStep],
    target: crate::schema::definition::references::ReferenceTarget<'_>,
    labels: &crate::editor::forms::terminology::FormsLabels,
) -> semio_plugin::UiAssemblyResult<PanelTreeBuilder> {
    const ID: &str = "forms-play-inspector.references";
    let issues = crate::schema::definition::references::reference_issues(steps, target);
    if issues.is_empty() { return Ok(panel); }
    let rows: Vec<(usize, &crate::schema::definition::references::ReferenceIssue)> = issues.iter().enumerate().collect();
    panel.window_section(windows, ID, Some(ui_label(labels.reference_issues.as_str())?), true, &rows, |(position, issue)| {
        let source = match issue.source.as_str() { "formula" => labels.reference_formula.as_str(), "text" => labels.reference_text.as_str(), _ => labels.reference_condition.as_str() };
        let message = match issue.code.as_str() { "missing" => labels.reference_missing.as_str(), "later" => labels.reference_later.as_str(), _ => labels.reference_hidden.as_str() };
        tree_item_desc(format!("{ID}.{position}"), format!("{source}: {{{{{}}}}}", issue.name.chars().take(60).collect::<String>()).as_str(), Some(message.to_string()))
    })
}

/// 🪈️ The names that insert an earlier answer into the texts of `target`.
fn piping_section(
    panel: PanelTreeBuilder,
    windows: &semio_plugin::TreeWindows<'_>,
    steps: &[crate::FormStep],
    target: crate::editor::forms::questions::visibility::ConditionTarget<'_>,
    labels: &crate::editor::forms::terminology::FormsLabels,
) -> semio_plugin::UiAssemblyResult<PanelTreeBuilder> {
    const ID: &str = "forms-play-inspector.piping";
    let mut entries: Vec<Option<&crate::FormQuestion>> = crate::editor::forms::questions::visibility::earlier_questions(steps, target).into_iter().map(Some).collect();
    if entries.is_empty() { return Ok(panel); }
    entries.insert(0, None);
    panel.window_section(windows, ID, Some(ui_label(labels.insert_answers.as_str())?), false, &entries, |entry| match entry {
        Some(question) => tree_item_desc(format!("{ID}.{}", question.id), question.label.chars().take(80).collect::<String>().as_str(), Some(format!("{{{{{}}}}}", question.id))),
        None => tree_item_desc(format!("{ID}.hint"), labels.insert_answers_hint.as_str(), None),
    })
}

/// 🛠️ Every editable row emits an existing typed command; selection stays ephemeral and framework-owned.
pub fn render(
    spec: &FormsSnapshot,
    config: &crate::forms_config::FormsConfig,
    selected: &[String],
    view: &semio_plugin::ViewModel,
    windows: &semio_plugin::TreeWindows<'_>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    use controls::*;
    use crate::editor::forms::support::{ui_admit, ui_text_value, ui_value_map, ui_value_text};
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
        use semio_ui_contract::InputKind::{DateTime, LongText, Number, Text, Url};
        let welcome_rows = ui_node_list([
            form_row("description", labels.form_description.as_str(), LongText, definition.description.as_deref().unwrap_or("")),
            form_row("welcome.title", labels.welcome_title.as_str(), Text, welcome.title.as_deref().unwrap_or("")),
            form_row("welcome.text", labels.welcome_text.as_str(), LongText, welcome.text.as_deref().unwrap_or("")),
            form_row("welcome.button", labels.welcome_button.as_str(), Text, welcome.button.as_deref().unwrap_or("")),
        ])?;
        let thanks_rows = ui_node_list([
            form_row("thanks.title", labels.thanks_title.as_str(), Text, thanks.title.as_deref().unwrap_or("")),
            form_row("thanks.text", labels.thanks_text.as_str(), LongText, thanks.text.as_deref().unwrap_or("")),
            form_row("thanks.linkLabel", labels.thanks_link_label.as_str(), Text, thanks.link_label.as_deref().unwrap_or("")),
            form_row("thanks.linkUrl", labels.thanks_link_url.as_str(), Url, thanks.link_url.as_deref().unwrap_or("")),
        ])?;
        let setting_rows = ui_node_list([
            form_row("submitLabel", labels.submit_label.as_str(), Text, settings.submit_label.as_deref().unwrap_or("")),
            flag_row("showProgress", labels.show_progress.as_str(), settings.show_progress != Some(false)),
            flag_row("showAnswers", labels.show_answers.as_str(), settings.show_answers == Some(true)),
            flag_row("review", labels.review_step.as_str(), settings.review == Some(true)),
            flag_row("closed", labels.closed_form.as_str(), settings.closed == Some(true)),
            form_row("responseLimit", labels.response_limit.as_str(), Number, &settings.response_limit.map(|limit| limit.to_string()).unwrap_or_default()),
            form_row("opensAt", labels.opens_at.as_str(), DateTime, settings.opens_at.as_deref().unwrap_or("")),
            form_row("closesAt", labels.closes_at.as_str(), DateTime, settings.closes_at.as_deref().unwrap_or("")),
            flag_row("shuffleQuestions", labels.shuffle_questions.as_str(), settings.shuffle_questions == Some(true)),
            flag_row("shuffleOptions", labels.shuffle_options.as_str(), settings.shuffle_options == Some(true)),
            form_row("results", labels.result_ranges.as_str(), LongText, &definition.results.as_deref().map(crate::schema::definition::result_ranges_text).unwrap_or_default()),
        ])?;
        let look = definition.theme.clone().unwrap_or_default();
        let choose = |field: &str, label: &str, value: &Option<String>, options: &[(&str, &str)]| -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
            let mut select = ui_admit(semio_ui_contract::select(ui_text_value(value.as_deref().unwrap_or(""))?).try_item(ui_text_value("")?, ui_label(labels.theme_default.as_str())?))?;
            for (option, text) in options { select = ui_admit(select.try_item(ui_text_value(option)?, ui_label(text)?))?; }
            row(&format!("{ROOT}.form.{field}"), label, select, "patchForm", arguments(vec![("field", ui_value_text(field)?)])?)
        };
        let picture = |field: &str, label: &str, held: &Option<crate::schema::definition::FormsPicture>| -> semio_plugin::UiAssemblyResult<Vec<semio_plugin::BuiltNode>> {
            let mut input = semio_ui_contract::input(semio_ui_contract::InputKind::File).value(ui_text_value("")?).max_bytes(crate::schema::definition::FORMS_PICTURE_MAXIMUM_BYTES as u32 / 4 * 3 - 64);
            input = input.accept(ui_text_value("image/png,image/jpeg,image/webp,image/gif")?);
            let mut rows = vec![row(&format!("{ROOT}.form.{field}"), label, input, "patchForm", arguments(vec![("field", ui_value_text(field)?)])?)?];
            if let Some(held) = held {
                rows.push(form_row(&format!("{field}.alt"), labels.theme_picture_alt.as_str(), Text, &held.alt)?);
                rows.push(button(&format!("{ROOT}.form.{field}.remove"), labels.remove.as_str(), "patchForm", arguments(vec![("field", ui_value_text(field)?), ("payload", ui_value_text("")?)])?)?);
            }
            Ok(rows)
        };
        let mut theme_rows = vec![
            form_row("theme.accent", labels.theme_accent.as_str(), semio_ui_contract::InputKind::Color, look.accent.as_deref().unwrap_or("")),
        ];
        if let Some(accent) = &look.accent {
            let [light, dark] = theme::BACKGROUNDS;
            let changed = match look.scheme.as_deref() { Some("light") => theme::adjusted(accent, light), Some("dark") => theme::adjusted(accent, dark), _ => theme::adjusted(accent, light) || theme::adjusted(accent, dark) };
            if changed { theme_rows.push(tree_item_desc(format!("{ROOT}.form.theme.contrast"), labels.theme_accent_adjusted.as_str(), None)); }
        }
        theme_rows.push(choose("theme.scheme", labels.theme_scheme.as_str(), &look.scheme, &[("light", labels.theme_scheme_light.as_str()), ("dark", labels.theme_scheme_dark.as_str()), ("auto", labels.theme_scheme_auto.as_str())]));
        theme_rows.push(choose("theme.font", labels.theme_font.as_str(), &look.font, &[("sans", "Anta"), ("serif", "Kelly Slab"), ("mono", "Share Tech Mono")]));
        theme_rows.push(choose("theme.corners", labels.theme_corners.as_str(), &look.corners, &[("square", labels.theme_corners_square.as_str()), ("rounded", labels.theme_corners_rounded.as_str()), ("round", labels.theme_corners_round.as_str())]));
        theme_rows.extend(picture("theme.logo", labels.theme_logo.as_str(), &look.logo)?.into_iter().map(Ok));
        theme_rows.extend(picture("theme.cover", labels.theme_cover.as_str(), &look.cover)?.into_iter().map(Ok));
        theme_rows.push(Ok(tree_item_desc(format!("{ROOT}.form.theme.limit"), labels.theme_picture_limit.as_str(), None)?));
        panel = panel.section(format!("{ROOT}.theme"), Some(ui_label(labels.theme_section.as_str())?), false, ui_node_list(theme_rows)?)?;
        panel = panel
            .section(format!("{ROOT}.welcome"), Some(ui_label(labels.welcome_screen.as_str())?), true, welcome_rows)?
            .section(format!("{ROOT}.thanks"), Some(ui_label(labels.thanks_screen.as_str())?), false, thanks_rows)?
            .section(format!("{ROOT}.settings"), Some(ui_label(labels.form_settings.as_str())?), false, setting_rows)?;
    } else if let Some(step) = steps.iter().find(|step| model.scope == "step" && model.ids.first() == Some(&step.id)) {
        let args = |field: &str| arguments(vec![("field", ui_value_text(field)?), ("stepId", ui_value_text(&step.id)?)]);
        let rows = ui_node_list([
            text_row(&format!("{ROOT}.step.title"), labels.title.as_str(), &step.title, "patchStep", args("title")?),
            text_row(&format!("{ROOT}.step.description"), labels.description.as_str(), step.description.as_deref().unwrap_or(""), "patchStep", args("description")?),
            button(&format!("{ROOT}.step.remove"), labels.remove.as_str(), "removeStep", arguments(vec![("stepId", ui_value_text(&step.id)?)])?),
        ])?;
        panel = panel.section(format!("{ROOT}.step"), Some(ui_label(&step.title)?), true, rows)?;
        panel = visibility::section(panel, windows, &steps, crate::editor::forms::questions::visibility::ConditionTarget::Step(&step.id), view)?;
        panel = reference_section(panel, windows, &steps, crate::schema::definition::references::ReferenceTarget::Step(&step.id), labels)?;
        panel = piping_section(panel, windows, &steps, crate::editor::forms::questions::visibility::ConditionTarget::Step(&step.id), labels)?;
    } else if let Some(question) = steps.iter().flat_map(|step| &step.blocks).find(|question| model.scope == "question" && model.ids.first() == Some(&question.id)) {
        let fields: Vec<&str> = model.fields.iter().map(String::as_str).filter(|field| !["options", "fields", "condition", "params"].contains(field)).filter(|field| model.ids.len() == 1 || !["optionLines", "rowLines"].contains(field)).collect();
        panel = panel.window_section(windows, &format!("{ROOT}.question"), Some(ui_label(&question.label)?), true, &fields, |field| scalar_row(question, &model.ids, field, view, config))?;
        if model.ids.len() == 1 {
            panel = visibility::section(panel, windows, &steps, crate::editor::forms::questions::visibility::ConditionTarget::Question(&question.id), view)?;
            panel = reference_section(panel, windows, &steps, crate::schema::definition::references::ReferenceTarget::Question(&question.id), labels)?;
            panel = piping_section(panel, windows, &steps, crate::editor::forms::questions::visibility::ConditionTarget::Question(&question.id), labels)?;
            if let Some(rows) = question.rows.as_ref().filter(|_| question.kind == "matrix") {
                panel = panel.window_section(windows, &format!("{ROOT}.rows"), Some(ui_label(labels.row_list.as_str())?), true, rows, |row| matrix_row(question, row, labels))?;
            }
            if let Some(options) = &question.options {
                if options.is_empty() { panel = panel.section(format!("{ROOT}.options.empty"), None, true, ui_node_list([tree_item_desc(format!("{ROOT}.options.hint"), labels.empty_options.as_str(), None)])?)?; }
                panel = panel.window_section(windows, &format!("{ROOT}.options"), Some(ui_label(labels.options.as_str())?), true, options, |option| option_row(question, option, labels))?;
                panel = panel.section(format!("{ROOT}.options.actions"), None, true, ui_node_list([button(&format!("{ROOT}.options.add"), labels.add_option.as_str(), "addQuestionOption", arguments(vec![("label", ui_value_text(labels.option.as_str())?), ("questionId", ui_value_text(&question.id)?)])?)])?)?;
            }
            if let Some(fields) = &question.fields {
                panel = panel.window_section(windows, &format!("{ROOT}.vector"), Some(ui_label(labels.kind_vector.as_str())?), true, fields, |field| vector_row(question, field, labels))?;
                let key = format!("v{}", (1..=fields.len()).find(|index| !fields.iter().any(|field| field.key == format!("v{index}"))).unwrap_or(fields.len() + 1));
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
