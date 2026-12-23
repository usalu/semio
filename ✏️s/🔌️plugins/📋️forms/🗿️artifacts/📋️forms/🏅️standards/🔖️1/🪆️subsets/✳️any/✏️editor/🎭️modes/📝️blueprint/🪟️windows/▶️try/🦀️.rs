//! ▶️ Forms play app — the Try window: the form as a respondent meets it, from the welcome page to the thank-you page.

#[path = "🎚️config/🦀️.rs"]
pub mod config;
#[path = "🫧️transient/🦀️.rs"]
pub mod transient;

use crate::answering::{self, render, AnswerState, Command, Navigation, Phase};
use crate::forms_config::FormsConfig;
use crate::editor::forms::terminology::FormsLabels;
use crate::editor::forms::contributions::parse_contributions;
use crate::editor::forms::support::{forms_action, FORMS_PLAY_APP_ID, FORMS_PLAY_WINDOW_TRY, ui_admit, ui_value_map, ui_value_text};
use crate::playbook::PlaybookValues;
use crate::question_extensions::ExtensionSurface;
use crate::FormQuestion;
use semio_framework::ProgramContributionEntry;
use semio_framework_pack_json::{Object, Value};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_contract as ui;
use ui::{Buildable, HasBase};

//#region 🔖️Constants
pub const FORMS_PLAY_BODY_TRY: &str = "forms.play.try";
/// 🔢️ Question nodes of one page: a UI document holds 128 nodes and the page chrome takes the rest.
pub const PAGE_NODE_BUDGET: usize = 82;
/// 🔢️ Missing answers listed by name before the remainder is counted.
const LISTED_PROBLEMS: usize = 6;
/// 🔢️ Answers one review page lists.
const REVIEW_PAGE_ROWS: usize = 30;
//#endregion 🔖️Constants

//#region 🔖️Values
pub fn answer_state(window: &config::FormsTryWindowConfig) -> AnswerState {
    AnswerState { current_step_index: window.current_step_index, current_page: window.current_page, started: window.started, reviewing: window.reviewing, attempted: window.attempted, pending: false }
}

fn with_state(window: &config::FormsTryWindowConfig, state: AnswerState) -> config::FormsTryWindowConfig {
    config::FormsTryWindowConfig { current_step_index: state.current_step_index, current_page: state.current_page, started: state.started, reviewing: state.reviewing, attempted: state.attempted, ..window.clone() }
}

/// 💾️ After a reload the working copy is empty and the persisted answers stand in until the first edit restores them.
pub fn stored<'a>(window: &config::FormsTryWindowConfig, transient: &'a transient::FormsTryWindowTransient) -> impl Fn(&str) -> Option<Value> + 'a {
    let restored = if transient.try_values.is_empty() { persisted_answers(&window.answers_json) } else { Object::new() };
    move |key| transient.try_values.value(key).or_else(|| restored.get(key).cloned())
}

/// 📂️ The persisted answers that can be restored: a file whose content was left out has to be chosen again.
pub fn persisted_answers(answers_json: &str) -> Object {
    let Ok(Value::Object(answers)) = semio_framework_pack_json::parse(answers_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return Object::new() };
    answers.into_iter().filter(|(_, value)| !is_unkept_file(value)).collect()
}

fn is_unkept_file(value: &Value) -> bool {
    value.as_object().is_some_and(|file| file.get("mediaType").is_some() && file.get("content").is_none())
}

fn seen(seen_json: &str) -> Vec<answering::Draft> {
    let Ok(Value::Array(entries)) = semio_framework_pack_json::parse(seen_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return Vec::new() };
    let text = |entry: &Value, key: &str| entry.as_object().and_then(|entry| entry.get(key)).and_then(Value::as_str).unwrap_or_default().to_string();
    entries.iter().map(|entry| answering::Draft { question_id: text(entry, "questionId"), label: text(entry, "label"), kind: text(entry, "kind"), value: Value::Null }).collect()
}

fn seen_text(drafts: &[answering::Draft]) -> String {
    if drafts.is_empty() { return String::new(); }
    let entries = drafts
        .iter()
        .map(|draft| {
            let mut entry = Object::new();
            entry.insert("questionId".to_string(), Value::from(draft.question_id.clone()));
            entry.insert("label".to_string(), Value::from(draft.label.clone()));
            entry.insert("kind".to_string(), Value::from(draft.kind.clone()));
            Value::Object(entry)
        })
        .collect();
    semio_framework_pack_json::to_string(&Value::Array(entries))
}

/// 💾️ The window configuration that keeps the working answers across a reload. Stored answer text is copied as is; only file
/// answers are parsed, to leave their content out.
pub fn persisted(definition: &crate::schema::definition::FormsDefinition, window: &config::FormsTryWindowConfig, transient: &transient::FormsTryWindowTransient) -> config::FormsTryWindowConfig {
    let mut members = Vec::new();
    let mut keys = Vec::new();
    for (key, chunks) in transient.try_values.iter_chunks() {
        if key.contains('#') { continue; }
        let mut raw = chunks.iter().fold(String::new(), |mut raw, chunk| {
            raw.push_str(chunk);
            raw
        });
        if answering::question(definition, &key).is_some_and(|question| question.kind == "file") {
            if let Ok(Value::Object(file)) = semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject) {
                raw = semio_framework_pack_json::to_string(&Value::Object(file.into_iter().filter(|(name, _)| name != "content").collect()));
            }
        }
        members.push(format!("{}:{raw}", semio_framework_pack_json::to_string(&Value::from(key.clone()))));
        keys.push((key, Value::Null));
    }
    let drafts = answering::drafts_from(definition, seen(&window.seen_json), &keys);
    config::FormsTryWindowConfig { seen_json: seen_text(&drafts), answers_json: if members.is_empty() { String::new() } else { format!("{{{}}}", members.join(",")) }, ..window.clone() }
}

/// 🔔️ The answered questions that changed since the respondent saw them.
pub fn changes(definition: &crate::schema::definition::FormsDefinition, window: &config::FormsTryWindowConfig) -> Vec<answering::DraftChange> {
    answering::draft_changes(definition, &seen(&window.seen_json))
}

/// 👌️ Takes the current wording as seen.
pub fn acknowledged(definition: &crate::schema::definition::FormsDefinition, window: &config::FormsTryWindowConfig) -> config::FormsTryWindowConfig {
    config::FormsTryWindowConfig { seen_json: seen_text(&answering::acknowledged(definition, seen(&window.seen_json))), ..window.clone() }
}

/// 🚨️ Per page of one step, whether it holds an invalid answer.
pub fn failing_pages(definition: &crate::schema::definition::FormsDefinition, index: usize, stored: &dyn Fn(&str) -> Option<Value>) -> Vec<bool> {
    let step = &definition.steps[index];
    let values = answering::step_values(definition, &[step], stored);
    let visible = answering::visible_questions(step, &values);
    let failures = answering::failures(step, &values);
    let costs: Vec<usize> = visible.iter().map(|question| render::node_cost(question)).collect();
    answering::pages(&costs, PAGE_NODE_BUDGET).into_iter().map(|(start, end)| visible[start..end].iter().any(|question| failures.iter().any(|failure| failure.question_id == question.id))).collect()
}

/// 🧭️ One navigation command of this window; `None` asks the caller to commit the response.
pub fn navigate(command: Command, target: Option<&str>, spec: &crate::FormsSnapshot, window: &config::FormsTryWindowConfig, transient: &transient::FormsTryWindowTransient) -> Option<config::FormsTryWindowConfig> {
    let definition = &spec.definition;
    let stored = stored(window, transient);
    let values = answering::step_values(definition, &[], &stored);
    let navigation = answering::navigate(definition, &answer_state(window), &values, command, target, spec.responses.len(), &mut |index| failing_pages(definition, index, &stored));
    match navigation {
        Navigation::Move(state) => Some(with_state(window, state)),
        Navigation::Commit => None,
    }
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

/// 🔗️ Addresses one command to this exact window.
fn binder<'a>(view: &'a semio_plugin::ViewModel) -> impl Fn(&str, Vec<(&'static str, ui::UiValue)>) -> UiAssemblyResult<(semio_plugin::ActionId, Option<ui::UiValue>)> + 'a {
    move |command, mut args| {
        let (window_id, window_kind_id) = window_owner(view)?;
        args.push(("windowId", ui_value_text(window_id)?));
        args.push(("windowKindId", ui_value_text(window_kind_id)?));
        args.sort_unstable_by(|left, right| left.0.cmp(right.0));
        forms_action(command, Some(ui_value_map(args)?))
    }
}

fn form<'a>(bind: &'a render::Bind<'a>, contributions: &'a [ProgramContributionEntry], view: &'a semio_plugin::ViewModel) -> render::Form<'a> {
    let window = window_owner(view).ok();
    render::Form {
        prefix: "forms-try",
        german: view.locale == semio_ui_locale::Locale::De,
        bind: Some(bind),
        text_route: window.map(|(window_id, window_kind_id)| render::TextRoute { controller_id: FORMS_PLAY_APP_ID, window_id, window_kind_id }),
        contributions,
        extension: ExtensionSurface::Try { window_id: window.map_or("", |window| window.0), window_kind_id: FORMS_PLAY_WINDOW_TRY },
        controller_id: FORMS_PLAY_APP_ID,
    }
}

/// 🧩️ One editable question on its own, holding `values`.
pub fn render_try_question(question: &FormQuestion, values: &Object, contributions: &[ProgramContributionEntry], error: Option<&str>, _labels: &FormsLabels, view: &semio_plugin::ViewModel) -> UiAssemblyResult<ui::BuiltNode> {
    if crate::playbook::is_extension_block_kind(&question.kind) && !contributions.is_empty() { window_owner(view)?; }
    let bind = binder(view);
    let value = values.get(&question.id).cloned().unwrap_or_else(|| answering::initial_answer(question));
    render::render_question(&form(&bind, contributions, view), question, &render::Answer { value: &value, error, filter: "", offset: 0 })
}

fn page_text(key: &str, value: Option<&str>) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    value.map_or_else(|| Ok(Vec::new()), |value| render::paragraphs(key, value))
}

fn navigation_row(form: &render::Form<'_>, buttons: Vec<(&str, &str, &str, &str, Vec<(&'static str, ui::UiValue)>)>) -> UiAssemblyResult<ui::BuiltNode> {
    let buttons = buttons.into_iter().map(|(key, text, icon, command, args)| render::button(form, key, text, icon, command, args)).collect::<UiAssemblyResult<Vec<_>>>()?;
    render::stack("forms-try.navigation", ui::Axis::Horizontal, buttons)
}

fn submit_label<'a>(spec: &'a crate::FormsSnapshot, labels: &'a FormsLabels) -> &'a str {
    spec.definition.settings.as_ref().and_then(|settings| settings.submit_label.as_deref()).unwrap_or(labels.submit.as_str())
}

fn question_page(
    spec: &crate::FormsSnapshot,
    step: &crate::FormStep,
    window: &config::FormsTryWindowConfig,
    transient: &transient::FormsTryWindowTransient,
    form: &render::Form<'_>,
    labels: &FormsLabels,
    stored: &dyn Fn(&str) -> Option<Value>,
    (position, total, first): (usize, usize, bool),
) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let definition = &spec.definition;
    let values: crate::playbook::PlaybookEffectiveValues = answering::step_values(definition, &[step], stored);
    let visible = answering::visible_questions(step, &values);
    let failures = answering::failures(step, &values);
    let costs: Vec<usize> = visible.iter().map(|question| render::node_cost(question)).collect();
    let pages = answering::pages(&costs, PAGE_NODE_BUDGET);
    let page = (window.current_page as usize).min(pages.len() - 1);
    let (start, end) = pages[page];
    let mut children = Vec::new();
    if definition.settings.as_ref().and_then(|settings| settings.show_progress) != Some(false) {
        let text = format!("{} {position} / {total}", labels.step_progress.as_str());
        children.push(ui_admit(ui_admit(ui::progress(position as f64, render::label(&text)?).total(total as f64).try_id("forms-try.progress"))?.try_build())?);
    }
    let moved = window.started || window.current_step_index != 0 || window.current_page != 0;
    children.push(if moved && !window.attempted { render::focus_node("forms-try.step-title", &step.title, &format!("page:{}:{page}", step.id))? } else { render::text_node("forms-try.step-title", &step.title, true)? });
    children.extend(page_text("forms-try.step-description", step.description.as_deref())?);
    if pages.len() > 1 {
        let text = if form.german { format!("Teil {} von {}", page + 1, pages.len()) } else { format!("Part {} of {}", page + 1, pages.len()) };
        children.push(render::text_node("forms-try.part", &text, false)?);
    }
    let answers: Vec<_> = visible[start..end]
        .iter()
        .map(|question| {
            let value = stored(&question.id);
            let limit = transient.try_values.value(&format!("{}#bound", question.id));
            let touched = value.is_some() || window.attempted;
            let error = limit
                .as_ref()
                .and_then(|limit| limit.as_object())
                .and_then(|limit| Some(render::error_text(form.german, limit.get("code")?.as_str()?, &question.kind, limit.get("limit")?.as_str(), None)))
                .or_else(|| failures.iter().find(|failure| touched && failure.question_id == question.id).map(|failure| render::error_text(form.german, &failure.code, &question.kind, failure.bound.as_deref(), question.rules.as_ref().and_then(|rules| rules.message.as_deref()))));
            (*question, value.unwrap_or_else(|| answering::initial_answer(question)), error)
        })
        .collect();
    let problems: Vec<_> = answers.iter().filter_map(|(question, _, error)| error.as_ref().filter(|_| window.attempted).map(|error| format!("{}: {error}", question.label))).collect();
    if !problems.is_empty() {
        let heading = if form.german { format!("Bitte prüfen Sie {} Antwort(en):", problems.len()) } else { format!("Please check {} answer(s):", problems.len()) };
        let mut summary = vec![render::focus_node("forms-try.problems.heading", &format!("{heading} {}", problems[0]), &format!("problems:{}:{page}:{}", step.id, problems.len()))?];
        for (index, problem) in problems.iter().take(LISTED_PROBLEMS).enumerate().skip(1) {
            summary.push(render::text_node(&format!("forms-try.problems.{index}"), problem, false)?);
        }
        if problems.len() > LISTED_PROBLEMS {
            let more = if form.german { format!("und {} weitere", problems.len() - LISTED_PROBLEMS) } else { format!("and {} more", problems.len() - LISTED_PROBLEMS) };
            summary.push(render::text_node("forms-try.problems.more", &more, false)?);
        }
        children.push(render::stack("forms-try.problems", ui::Axis::Vertical, summary)?);
    }
    for (question, value, error) in &answers {
        let filter = transient.try_values.value(&format!("{}#filter", question.id)).and_then(|value| value.as_str().map(str::to_string)).unwrap_or_default();
        let offset = transient.try_values.value(&format!("{}#offset", question.id)).and_then(|value| value.as_f64()).unwrap_or(0.0) as usize;
        children.push(render::render_question(form, question, &render::Answer { value, error: error.as_deref(), filter: &filter, offset })?);
    }
    if visible.is_empty() { children.push(render::text_node("forms-try.step-empty", if form.german { "Auf dieser Seite gibt es keine Fragen." } else { "There are no questions on this page." }, false)?); }
    let mut buttons = Vec::new();
    if !(first && page == 0 && definition.welcome.is_none()) { buttons.push(("forms-try.back", labels.back.as_str(), "chevron-left", "previousStep", Vec::new())); }
    let reviews = definition.settings.as_ref().and_then(|settings| settings.review) == Some(true);
    if page + 1 < pages.len() || position < total || reviews {
        buttons.push(("forms-try.next", labels.next.as_str(), "chevron-right", "nextStep", Vec::new()));
    } else {
        buttons.push(("forms-try.submit", submit_label(spec, labels), "check", "submit", Vec::new()));
    }
    children.push(navigation_row(form, buttons)?);
    Ok(children)
}

/// 🔠️ One answer as the review page reads it: option labels, never raw values.
pub fn answer_summary(question: &FormQuestion, value: &Value, german: bool) -> String {
    let label = |value: &str| question.options.iter().flatten().find(|option| option.value == value).map_or_else(|| value.to_string(), |option| option.label.clone());
    let item = |item: &Value| match item {
        Value::String(text) => label(text),
        Value::Object(object) => object.get("other").and_then(Value::as_str).map_or_else(|| semio_framework_pack_json::to_string(item), str::to_string),
        other => semio_framework_pack_json::to_string(other),
    };
    let unanswered = if german { "Nicht beantwortet" } else { "Not answered" };
    match value {
        Value::Null => unanswered.to_string(),
        Value::Bool(flag) => match (flag, german) { (true, false) => "Yes", (false, false) => "No", (true, true) => "Ja", (false, true) => "Nein" }.to_string(),
        Value::String(text) if text.is_empty() => unanswered.to_string(),
        Value::Array(items) if items.is_empty() => unanswered.to_string(),
        Value::Array(items) => items.iter().map(item).collect::<Vec<_>>().join(", "),
        Value::Object(object) if question.kind == "matrix" => question.rows.iter().flatten().filter_map(|row| object.get(row.value.as_str()).map(|choice| format!("{}: {}", row.label, item(choice)))).collect::<Vec<_>>().join(", "),
        Value::Object(_) if question.kind == "signature" => if german { "Unterschrieben" } else { "Signed" }.to_string(),
        Value::Object(object) if question.kind == "file" => object.get("name").and_then(Value::as_str).unwrap_or(unanswered).to_string(),
        other => item(other),
    }
}

fn review_page(spec: &crate::FormsSnapshot, values: &PlaybookValues, window: &config::FormsTryWindowConfig, stored: &dyn Fn(&str) -> Option<Value>, form: &render::Form<'_>, labels: &FormsLabels) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let definition = &spec.definition;
    let steps = answering::visible_steps(definition, values);
    let all: Vec<&crate::FormStep> = steps.iter().map(|index| &definition.steps[*index]).collect();
    let answers = answering::step_values(definition, &all, stored);
    let rows: Vec<(&crate::FormStep, &FormQuestion)> = all.iter().flat_map(|step| answering::visible_questions(step, &answers).into_iter().filter(|question| !matches!(question.kind.as_str(), "note" | "image")).map(move |question| (*step, question))).collect();
    let pages = rows.len().div_ceil(REVIEW_PAGE_ROWS).max(1);
    let page = (window.current_page as usize).min(pages - 1);
    let mut children = vec![render::focus_node("forms-try.review", if form.german { "Antworten prüfen" } else { "Review your answers" }, &format!("review:{page}"))?];
    let mut previous = "";
    for (step, question) in rows.iter().skip(page * REVIEW_PAGE_ROWS).take(REVIEW_PAGE_ROWS) {
        if previous != step.id {
            previous = &step.id;
            let edit = if form.german { format!("{} bearbeiten", step.title) } else { format!("Edit {}", step.title) };
            children.push(render::button(form, &format!("forms-try.review.{}.edit", step.id), &edit, "pencil", "previousStep", vec![("stepId", ui_value_text(&step.id)?)])?);
        }
        let value = stored(&question.id).unwrap_or_else(|| answering::initial_answer(question));
        children.push(render::text_node(&format!("forms-try.review.{}", question.id), &format!("{}: {}", question.label, answer_summary(question, &value, form.german)), false)?);
    }
    if pages > 1 {
        let text = if form.german { format!("Seite {} von {pages}", page + 1) } else { format!("Page {} of {pages}", page + 1) };
        children.push(render::text_node("forms-try.review.page", &text, false)?);
    }
    let mut buttons = vec![("forms-try.back", labels.back.as_str(), "chevron-left", "previousStep", Vec::new())];
    if page + 1 < pages { buttons.push(("forms-try.next", labels.next.as_str(), "chevron-right", "nextStep", Vec::new())); }
    buttons.push(("forms-try.submit", submit_label(spec, labels), "check", "submit", Vec::new()));
    children.push(navigation_row(form, buttons)?);
    Ok(children)
}

/// 🔔️ What changed under the respondent's answers, to be acknowledged before submitting.
fn change_notice(spec: &crate::FormsSnapshot, window: &config::FormsTryWindowConfig, form: &render::Form<'_>) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let changes = changes(&spec.definition, window);
    if changes.is_empty() { return Ok(Vec::new()); }
    let heading = if form.german { "Das Formular wurde geändert. Bitte prüfen Sie vor dem Absenden:" } else { "The form changed. Please check before submitting:" };
    let mut notice = vec![render::text_node("forms-try.changes.heading", heading, true)?];
    for (index, change) in changes.iter().take(LISTED_PROBLEMS).enumerate() {
        let text = match (change.reason, form.german) {
            (answering::DraftReason::Removed, false) => format!("“{}” was removed; your answer to it will not be submitted.", change.label),
            (answering::DraftReason::Removed, true) => format!("„{}“ wurde entfernt; Ihre Antwort darauf wird nicht gesendet.", change.label),
            (answering::DraftReason::Changed, false) => format!("“{}” was reworded or changed.", change.label),
            (answering::DraftReason::Changed, true) => format!("„{}“ wurde umformuliert oder geändert.", change.label),
        };
        notice.push(render::text_node(&format!("forms-try.changes.{index}"), &text, false)?);
    }
    if changes.len() > LISTED_PROBLEMS {
        let more = if form.german { format!("und {} weitere", changes.len() - LISTED_PROBLEMS) } else { format!("and {} more", changes.len() - LISTED_PROBLEMS) };
        notice.push(render::text_node("forms-try.changes.more", &more, false)?);
    }
    notice.push(render::button(form, "forms-try.changes.acknowledge", if form.german { "Verstanden" } else { "Understood" }, "check", "nextStep", vec![("acknowledge", ui::UiValue::Bool(true))])?);
    Ok(vec![render::stack("forms-try.changes", ui::Axis::Vertical, notice)?])
}

pub fn render(
    spec: &crate::FormsSnapshot,
    app_config: &FormsConfig,
    window_config: &config::FormsTryWindowConfig,
    transient: &transient::FormsTryWindowTransient,
    labels: &FormsLabels,
    view: &semio_plugin::ViewModel,
) -> UiAssemblyResult<ui::BuiltNode> {
    let definition = &spec.definition;
    let contributions = parse_contributions(app_config);
    let bind = binder(view);
    let form = form(&bind, &contributions, view);
    let submitted = window_config.submitted_response_id.as_ref().is_some_and(|id| spec.responses.iter().any(|response| &response.id == id));
    let pending = window_config.submitted_response_id.is_some() && !submitted;
    let stored = stored(window_config, transient);
    let values = answering::step_values(definition, &[], &stored);
    let phase = answering::phase(definition, &AnswerState { pending, ..answer_state(window_config) }, &values, spec.responses.len(), submitted);
    let title = spec.title.as_deref().unwrap_or(labels.form_fallback_title.as_str());
    let mut children = vec![render::text_node("forms-try.title", title, true)?];
    match phase {
        Phase::Submitted => {
            children[0] = render::focus_node("forms-try.title", title, "submitted")?;
            let thanks = definition.thanks.as_ref();
            if let Some(heading) = thanks.and_then(|thanks| thanks.title.as_deref()) { children.push(render::text_node("forms-try.thanks.title", heading, true)?); }
            children.extend(render::paragraphs("forms-try.submitted", thanks.and_then(|thanks| thanks.text.as_deref()).unwrap_or(labels.submitted.as_str()))?);
            let settings = definition.settings.as_ref();
            let open = settings.and_then(|settings| settings.closed) != Some(true) && settings.and_then(|settings| settings.response_limit).is_none_or(|limit| spec.responses.len() < limit as usize);
            if open { children.push(render::button(&form, "forms-try.respond-again", labels.respond_again.as_str(), "rotate-ccw", "resetTry", Vec::new())?); }
        }
        Phase::Sending => {
            children.push(render::text_node("forms-try.sending", if form.german { "Ihre Antwort wird gesendet …" } else { "Sending your response…" }, false)?);
            children.push(render::button(&form, "forms-try.retry", if form.german { "Erneut senden" } else { "Send again" }, "rotate-ccw", "submit", vec![("retry", ui::UiValue::Bool(true))])?);
        }
        Phase::Closed => children.push(render::text_node("forms-try.closed", if form.german { "Dieses Formular nimmt keine Antworten mehr an." } else { "This form no longer accepts responses." }, false)?),
        Phase::Limit => children.push(render::text_node("forms-try.limit", if form.german { "Die Höchstzahl an Antworten ist erreicht." } else { "The response limit has been reached." }, false)?),
        Phase::Empty => children.push(render::text_node("forms-try.empty", labels.no_steps_in_form.as_str(), false)?),
        Phase::Welcome => {
            let welcome = definition.welcome.as_ref();
            if let Some(heading) = welcome.and_then(|welcome| welcome.title.as_deref()) { children.push(render::text_node("forms-try.welcome.title", heading, true)?); }
            children.extend(page_text("forms-try.description", definition.description.as_deref())?);
            children.extend(page_text("forms-try.welcome.text", welcome.and_then(|welcome| welcome.text.as_deref()))?);
            let start = welcome.and_then(|welcome| welcome.button.as_deref()).unwrap_or(if form.german { "Beginnen" } else { "Start" });
            children.push(render::button(&form, "forms-try.start", start, "play", "nextStep", Vec::new())?);
        }
        Phase::Review => {
            children.extend(change_notice(spec, window_config, &form)?);
            children.extend(review_page(spec, &values, window_config, &stored, &form, labels)?);
        }
        Phase::Step { index, position, total } => {
            if definition.welcome.is_none() && position == 1 && window_config.current_page == 0 { children.extend(page_text("forms-try.description", definition.description.as_deref())?); }
            children.extend(change_notice(spec, window_config, &form)?);
            children.extend(question_page(spec, &definition.steps[index], window_config, transient, &form, labels, &stored, (position, total, position == 1))?);
        }
    }
    render::stack("forms-try", ui::Axis::Vertical, children)
}
//#endregion 🔖️Render
