//! ▶️ Forms play app — the Try window: a wizard preview of the form as an end user would fill it out.

#[path = "🎚️config/🦀️.rs"]
pub mod config;
#[path = "🫧️transient/🦀️.rs"]
pub mod transient;

use crate::forms_config::FormsConfig;
use crate::editor::forms::terminology::FormsLabels;
use crate::editor::forms::contributions::{parse_contributions, render_extension_question};
use crate::editor::forms::support::{forms_action, FORMS_PLAY_WINDOW_TRY, ui_admit, ui_label, ui_text_value, ui_value_map, ui_value_number, ui_value_text};
use semio_framework::ProgramContributionEntry;
use crate::standards::v1::subsets::any::io::text::snapshot::{json_f64_value,json_string_value};
use crate::schema::{can_advance,default_value_for_question,is_extension_question_kind,step_errors,visible_questions};
use crate::FormQuestion;
use semio_framework_pack_json::{Object, Value};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_contract as ui;
use std::collections::HashMap;
use std::collections::HashSet;
use ui::{Buildable, HasBase, HasChildren};

//#region 🔖️Constants
pub const FORMS_PLAY_BODY_TRY: &str = "forms.play.try";
const AVATAR_PLACEHOLDER_PNG_BASE64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
//#endregion 🔖️Constants

//#region 🔖️Values
/// 🔠️ Materializes the independently stored answer leaves for rendering and validation.
pub fn try_values_map(transient: &transient::FormsTryWindowTransient) -> Object {
    transient
        .try_values
        .iter_chunks()
        .into_iter()
        .map(|(key, chunks)| {
            let raw = chunks.iter().fold(String::new(), |mut raw, chunk| {
                raw.push_str(chunk);
                raw
            });
            (key, semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or(Value::Null))
        })
        .collect()
}

pub fn effective_try_values(spec: &crate::FormsSnapshot, transient: &transient::FormsTryWindowTransient) -> Object {
    crate::standards::v1::subsets::any::io::text::snapshot::initial_try_values(spec, &try_values_map(transient))
}
//#endregion 🔖️Values

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: FORMS_PLAY_WINDOW_TRY.into(),
        label: LocalizedLabel::native("Fill Form", "Formular ausfüllen"),
        body_key: FORMS_PLAY_BODY_TRY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "play".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn window_owner(view: &semio_plugin::ViewModel) -> UiAssemblyResult<(&str, &str)> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::PluginAssemblyError::new("forms.try-window.required", "Forms Try controls require a concrete window"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::PluginAssemblyError::new("forms.try-window.stale", "Forms Try controls require a live window"))?;
    if kind != FORMS_PLAY_WINDOW_TRY { return Err(semio_plugin::PluginAssemblyError::new("forms.try-window.kind", "Forms Try controls require the Try window kind")); }
    Ok((id, kind))
}

fn answer_args(key: &str, view: &semio_plugin::ViewModel) -> UiAssemblyResult<ui::UiValue> {
    let (window_id, window_kind_id) = window_owner(view)?;
    ui_value_map([("key", ui_value_text(key)?), ("windowId", ui_value_text(window_id)?), ("windowKindId", ui_value_text(window_kind_id)?)])
}

/// 🔑️ Every text row carries its own explicit key: `Buildable::try_build` stamps an unkeyed node
/// `"#0"` and `HasChildren::try_child` only re-keys EMPTY keys, so already-built siblings pushed
/// through [`stack`] would collide (`DuplicateSiblingKey parent=#0 key=#0`, the fault that kept the
/// Try window from ever rendering in the react shell — ticket 26/09/16/FORMS-PLUGIN-END-TO-END).
fn display(key: &str, value: &str, emphasize: bool) -> UiAssemblyResult<ui::BuiltNode> {
    let mut node: ui::BuiltNode = ui::text(ui_label(value)?).emphasize(emphasize).into();
    node.key = ui_text_value(key)?;
    Ok(node)
}

fn stack(axis: ui::Axis, children: Vec<ui::BuiltNode>) -> UiAssemblyResult<ui::BuiltNode> {
    ui_admit(ui_admit(ui::stack(axis).try_children(children))?.try_build())
}

pub fn control(builder: impl Into<ui::BuiltNode>, id: &str, label: &str, args: ui::UiValue) -> UiAssemblyResult<ui::BuiltNode> {
    let mut node = builder.into();
    node.key = ui_text_value(id)?;
    node.accessibility.label = Some(ui_label(label)?);
    let (action, args) = forms_action("setTryValue", Some(args))?;
    ui_admit(node.bindings.try_push(ui::ActionBinding { trigger: ui::Trigger::Change, action, args, capability: None }))?;
    Ok(node)
}

fn image_question_src(question: &FormQuestion) -> String {
    let src = question.src.as_deref().unwrap_or("");
    if src.is_empty() {
        return format!("data:image/png;base64,{AVATAR_PLACEHOLDER_PNG_BASE64}");
    }
    if src.starts_with("data:") || src.starts_with("http") || src.starts_with('/') || src.ends_with(".svg") {
        return src.into();
    }
    format!("data:image/png;base64,{src}")
}

fn try_field(question: &FormQuestion, error: Option<&str>, child: ui::BuiltNode) -> UiAssemblyResult<ui::BuiltNode> {
    let mut field = ui_admit(ui::field(ui_label(&question.label)?).try_id(format!("forms-try.{}", question.id)))?.required(question.required.unwrap_or(false));
    if let Some(description) = &question.description {
        field = field.description(ui_text_value(description)?);
    }
    if let Some(error) = error {
        field = field.error(ui_text_value(error)?);
    }
    ui_admit(ui_admit(field.try_child(child))?.try_build())
}

pub fn render_try_question(question: &FormQuestion, values: &Object, contributions: &[ProgramContributionEntry], error: Option<&str>, labels: &FormsLabels, view: &semio_plugin::ViewModel) -> UiAssemblyResult<ui::BuiltNode> {
    let value = values.get(&question.id).cloned().unwrap_or_else(|| json_value_from_dsl(question));
    let key = question.id.as_str();
    let label = question.label.as_str();
    let child = match question.kind.as_str() {
        "longText" | "text" => {
            let (window_id, window_kind_id) = window_owner(view)?;
            let mut scene = semio_plugin::TextEditorScene::base(json_string_value(&value), None, None);
            scene.settings_json = Some(semio_framework_pack_json::to_json_string(&semio_framework_pack_json::json!({
                "readOnly": false,
                "commit": "change",
                "editControllerId": crate::editor::forms::support::FORMS_PLAY_APP_ID,
                "editAction": "setTryValue",
                "editArgument": "valueJsonChunks",
                "editEncoding": "json-chunks",
                "editArguments": { "key": key, "windowId": window_id, "windowKindId": window_kind_id },
                "label": label
            })));
            semio_plugin::scene_surface(&format!("forms-try.{key}.input"), ui::SurfaceKind::TextEditor, &scene, label, None)?
        }
        "number" | "date" | "color" | "file" => {
            let kind = match question.kind.as_str() {
                "number" => ui::InputKind::Number,
                "date" => ui::InputKind::Date,
                "color" => ui::InputKind::Color,
                "file" => ui::InputKind::File,
                _ => ui::InputKind::Text,
            };
            let mut input = ui::input(kind).value(ui_text_value(json_string_value(&value))?);
            if let Some(placeholder) = &question.placeholder {
                input = input.placeholder(ui_label(placeholder)?);
            }
            if let Some(min) = question.min {
                input = input.min(min);
            }
            if let Some(max) = question.max {
                input = input.max(max);
            }
            if let Some(step) = question.step {
                input = input.step(step);
            }
            if let Some(accept) = &question.accept {
                input = input.accept(ui_text_value(accept)?);
            }
            control(input, &format!("forms-try.{key}.input"), label, answer_args(key, view)?)?
        }
        "slider" => {
            let mut slider = ui::slider(json_f64_value(&value)).min(question.min.unwrap_or(0.0)).max(question.max.unwrap_or(100.0)).step(question.step.unwrap_or(1.0));
            if let Some(unit) = &question.unit {
                slider = slider.unit(ui_text_value(unit)?);
            }
            control(slider, &format!("forms-try.{key}.slider"), label, answer_args(key, view)?)?
        }
        "boolean" => {
            let on = value.as_bool().unwrap_or(false);
            control(ui::toggle(on).icon(ui_text_value("check")?).text(ui_label(if on { labels.yes.as_str() } else { labels.no.as_str() })?), &format!("forms-try.{key}.toggle"), label, answer_args(key, view)?)?
        }
        "single" => {
            let mut select = ui::select(ui_text_value(json_string_value(&value))?);
            for option in question.options.iter().flatten() {
                select = ui_admit(select.try_item(ui_text_value(&option.value)?, ui_label(&option.label)?))?;
            }
            control(select, &format!("forms-try.{key}.select"), label, answer_args(key, view)?)?
        }
        "multi" => {
            let selected: HashSet<&str> = value.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            let mut children = Vec::new();
            for option in question.options.iter().flatten() {
                let (window_id, window_kind_id) = window_owner(view)?;
                let args = ui_value_map([("key", ui_value_text(key)?), ("optionValue", ui_value_text(&option.value)?), ("windowId", ui_value_text(window_id)?), ("windowKindId", ui_value_text(window_kind_id)?)])?;
                children.push(control(ui::toggle(selected.contains(option.value.as_str())).icon(ui_text_value("hash")?).text(ui_label(&option.label)?), &format!("forms-try.{key}.{}.toggle", option.value), &option.label, args)?);
            }
            stack(ui::Axis::Horizontal, children)?
        }
        "vector" => {
            let mut children = Vec::new();
            for (index, field) in question.fields.iter().flatten().enumerate() {
                let value = value.as_array().and_then(|array| array.get(index)).and_then(Value::as_f64).unwrap_or(field.value.unwrap_or(0.0));
                let args = || {
                    let (window_id, window_kind_id) = window_owner(view)?;
                    ui_value_map([("key", ui_value_text(key)?), ("vectorIndex", ui_value_number(index as f64)), ("windowId", ui_value_text(window_id)?), ("windowKindId", ui_value_text(window_kind_id)?)])
                };
                let id = format!("forms-try.{key}.{}.stepper", field.key);
                let mut node =
                    control(ui_admit(ui::BuiltNode::try_new(&id, ui::Component::NumberStepper(ui::NumberStepperProps { value, step: question.step.unwrap_or(0.1), uniform: true, min: question.min, max: question.max, ..Default::default() })))?, &id, field.label.as_deref().unwrap_or(&field.key), args()?)?;
                let (action, args) = forms_action("setTryValue", Some(args()?))?;
                ui_admit(node.bindings.try_push(ui::ActionBinding { trigger: ui::Trigger::Delta, action, args, capability: None }))?;
                let field = ui_admit(ui::field(ui_label(field.label.as_deref().unwrap_or(&field.key))?).try_id(format!("forms-try.{key}.{}", field.key)))?;
                children.push(ui_admit(ui_admit(field.try_child(node))?.try_build())?);
            }
            stack(ui::Axis::Horizontal, children)?
        }
        "image" => ui_admit(ui_admit(ui::image(ui_text_value(image_question_src(question))?).alt(ui_label(label)?).try_id(format!("forms-try.{key}.image")))?.try_build())?,
        "note" => return display(&format!("forms-try.{key}.note"), question.text.as_deref().unwrap_or(label), false),
        kind if is_extension_question_kind(kind) => {
            let (window_id, _) = window_owner(view)?;
            render_extension_question(question, values, contributions, crate::question_extensions::ExtensionSurface::Try { window_id, window_kind_id: "forms-try" }, true, labels)?
        }
        _ => return display(&format!("forms-try.{key}.unsupported"), &format!("{}: {}", labels.unsupported_kind.as_str(), question.kind), false),
    };
    try_field(question, error, child)
}

fn json_value_from_dsl(question: &FormQuestion) -> Value {
    crate::standards::v1::subsets::any::io::text::snapshot::dsl_to_value(&default_value_for_question(question))
}

fn navigation(id: &str, label: &str, icon: &str, command: &str, disabled: bool, view: &semio_plugin::ViewModel) -> UiAssemblyResult<ui::BuiltNode> {
    let (window_id, window_kind_id) = window_owner(view)?;
    let args = ui_value_map([("windowId", ui_value_text(window_id)?), ("windowKindId", ui_value_text(window_kind_id)?)])?;
    let (action, args) = forms_action(command, Some(args))?;
    let mut node: ui::BuiltNode = ui::button(ui_label(label)?).icon(ui_text_value(icon)?).disabled(disabled).into();
    node.key = ui_text_value(id)?;
    ui_admit(node.bindings.try_push(ui::ActionBinding { trigger: ui::Trigger::Activate, action, args, capability: None }))?;
    Ok(node)
}

pub fn render(
    spec: &crate::FormsSnapshot,
    app_config: &FormsConfig,
    window_config: &config::FormsTryWindowConfig,
    transient: &transient::FormsTryWindowTransient,
    labels: &FormsLabels,
    view: &semio_plugin::ViewModel,
) -> UiAssemblyResult<ui::BuiltNode> {
    if window_config.submitted_response_id.as_ref().is_some_and(|id| spec.responses.iter().any(|response| &response.id == id)) {
        return stack(ui::Axis::Vertical, vec![
            display("forms-try.submitted", labels.submitted.as_str(), true)?,
            navigation("forms-try.respond-again", labels.respond_again.as_str(), "rotate-ccw", "resetTry", false, view)?,
        ]);
    }
    let steps = crate::forms_steps(spec);
    if steps.is_empty() {
        return display("forms-try.empty", labels.no_steps_in_form.as_str(), false);
    }
    let contributions = parse_contributions(app_config);
    let step_index = (window_config.current_step_index as usize).min(steps.len().saturating_sub(1));
    let step = &steps[step_index];
    let values = effective_try_values(spec, transient);
    let validation_values = values.iter().map(|(key, value)| (key.to_owned(), crate::standards::v1::subsets::any::io::text::snapshot::value_to_dsl(value))).collect();
    let visible = visible_questions(step, &validation_values);
    let errors = step_errors(step, &validation_values);
    let advance = can_advance(step, &validation_values);
    validation_values.retire_cold();
    let errors_by_question: HashMap<&str, &str> = errors.iter().map(|error| (error.question_id.as_str(), labels.answer_error(&error.code))).collect();
    let mut children = vec![
        display("forms-try.title", spec.title.as_deref().unwrap_or(labels.form_fallback_title.as_str()), true)?,
        display("forms-try.progress", &format!("{} {} / {}", labels.step_progress.as_str(), step_index + 1, steps.len()), false)?,
        display("forms-try.step-title", &step.title, true)?,
    ];
    if let Some(description) = &step.description {
        children.push(display("forms-try.step-description", description, false)?);
    }
    for question in visible {
        children.push(render_try_question(question, &values, &contributions, errors_by_question.get(question.id.as_str()).copied(), labels, view)?);
    }
    let next = if step_index + 1 < steps.len() { navigation("forms-try.next", labels.next.as_str(), "chevron-right", "nextStep", !advance, view)? } else { navigation("forms-try.submit", labels.submit.as_str(), "check", "submit", !advance, view)? };
    children.push(stack(ui::Axis::Horizontal, vec![navigation("forms-try.back", labels.back.as_str(), "chevron-left", "previousStep", step_index == 0, view)?, next])?);
    stack(ui::Axis::Vertical, children)
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests


