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
use crate::schema::response::report::piping::{piped, PipeAnchor};
use crate::schema::response::report::scoring::{question_results, score};
use crate::schema::response::report::{answer_text, question_column};
use crate::schema::definition::{is_thanks_link, schedule, FormsDefinition, FormsSchedule};
use crate::schema::response::{answer_drift, FormsAnswerDrift};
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
pub const PAGE_NODE_BUDGET: usize = render::CHOICE_PAGE_NODES;
/// 🔢️ Missing answers listed by name before the remainder is counted.
const LISTED_PROBLEMS: usize = 6;
/// 🔢️ Answers one review page lists.
const REVIEW_PAGE_ROWS: usize = 30;
/// 🔢️ Right-or-wrong lines the thank-you page lists.
const CHECKED_ROWS: usize = 64;
//#endregion 🔖️Constants

//#region 🔖️Values
pub fn answer_state(window: &config::FormsTryWindowConfig) -> AnswerState {
    AnswerState { current_step_index: window.current_step_index, current_page: window.current_page, started: window.started, reviewing: window.reviewing, attempted: window.attempted, pending: false }
}

fn with_state(window: &config::FormsTryWindowConfig, state: AnswerState) -> config::FormsTryWindowConfig {
    config::FormsTryWindowConfig { current_step_index: state.current_step_index, current_page: state.current_page, started: state.started, reviewing: state.reviewing, attempted: state.attempted, ..window.clone() }
}

/// 🎲️ The seed of this window's session: the kept one, else one drawn once per running app.
pub fn session_seed(window: &config::FormsTryWindowConfig) -> u32 {
    static DRAWN: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    if window.shuffle_seed != 0 { return window.shuffle_seed; }
    *DRAWN.get_or_init(|| answering::shuffle::hash(crate::schema::create_form_id("session").as_bytes(), 0).max(1))
}

/// 🔁️ The seed after a reset: another order than the kept one; a session that kept none draws its own.
pub fn reseeded(seed: u32) -> u32 {
    if seed == 0 { 0 } else { answering::shuffle::hash(&seed.to_le_bytes(), 1).max(1) }
}

/// 🔀️ The seed questions are ordered by, when the form shuffles them.
pub fn question_seed(definition: &FormsDefinition, window: &config::FormsTryWindowConfig) -> Option<u32> {
    (definition.settings.as_ref().and_then(|settings| settings.shuffle_questions) == Some(true)).then(|| session_seed(window))
}

/// 🃏️ The seed choices are ordered by, when the form shuffles them.
fn option_seed(definition: &FormsDefinition, window: &config::FormsTryWindowConfig) -> Option<u32> {
    (definition.settings.as_ref().and_then(|settings| settings.shuffle_options) == Some(true)).then(|| session_seed(window))
}

/// 📌️ The window keeping its seed once the form shuffles anything, so a reload shows the same order.
fn seeded(definition: &FormsDefinition, window: config::FormsTryWindowConfig) -> config::FormsTryWindowConfig {
    match question_seed(definition, &window).or_else(|| option_seed(definition, &window)) {
        Some(shuffle_seed) => config::FormsTryWindowConfig { shuffle_seed, ..window },
        None => window,
    }
}

/// 👀️ The visible questions of one page in the order this session sees them.
fn ordered<'a>(seed: Option<u32>, step: &'a crate::FormStep, values: &PlaybookValues) -> Vec<&'a FormQuestion> {
    let visible = answering::visible_questions(step, values);
    match seed { Some(seed) => answering::shuffle::questions(seed, &step.id, &step.blocks, visible), None => visible }
}

/// 💾️ After a reload the working copy is empty and the persisted answers stand in until the first edit restores them.
pub fn stored<'a>(definition: &FormsDefinition, window: &config::FormsTryWindowConfig, transient: &'a transient::FormsTryWindowTransient) -> impl Fn(&str) -> Option<Value> + 'a {
    let restored = if transient.try_values.is_empty() { persisted_answers(definition, &window.answers_json) } else { Object::new() };
    move |key| transient.try_values.value(key).or_else(|| restored.get(key).cloned())
}

/// 📂️ The persisted answers that can be restored: a file whose content was left out has to be chosen again.
pub fn persisted_answers(definition: &FormsDefinition, answers_json: &str) -> Object {
    let Ok(Value::Object(answers)) = semio_framework_pack_json::parse(answers_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return Object::new() };
    let files: std::collections::HashSet<&str> = definition.steps.iter().flat_map(|step| &step.blocks).filter(|question| question.kind == "file").map(|question| question.id.as_str()).collect();
    answers.into_entries().into_iter().filter(|(id, value)| !files.contains(id.as_str()) || !is_unkept_file(value)).collect()
}

fn is_unkept_file(value: &Value) -> bool {
    value.as_object().is_some_and(|file| file.get("mediaType").is_some() && file.get("content").is_none())
}

/// 🗜️ Bytes the seen questions may take next to the answers in one window publication.
const SEEN_BYTES: usize = 65_536;

/// 🗒️ The questions as the respondent saw them, or with `partial` only the answered ones because the form is too large.
fn seen(seen_json: &str) -> Option<(bool, FormsDefinition)> {
    let Ok(Value::Object(members)) = semio_framework_pack_json::parse(seen_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return None };
    let steps = semio_framework_pack_json::to_string(members.get("steps")?);
    let steps = semio_framework_pack_json::from_json_str(&steps, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    Some((members.get("partial").and_then(Value::as_bool) == Some(true), FormsDefinition { steps, ..Default::default() }))
}

/// ✂️ What `answer_drift` compares, and the conditions that decide what was shown.
fn asked(question: &FormQuestion) -> FormQuestion {
    let mut asked = question.clone();
    asked.description = None;
    asked.placeholder = None;
    asked.default = None;
    asked.text = None;
    asked.src = None;
    asked.params = None;
    asked.alt = None;
    asked
}

fn seen_steps(definition: &FormsDefinition, keep: &dyn Fn(&FormQuestion) -> bool) -> String {
    let steps: Vec<crate::FormStep> = definition.steps.iter().map(|step| {
        let mut seen = step.clone();
        seen.title = String::new();
        seen.description = None;
        seen.blocks = step.blocks.iter().filter(|question| keep(question)).map(asked).collect();
        seen
    }).collect();
    semio_framework_pack_json::to_json_string(&steps)
}

fn seen_text(definition: &FormsDefinition, answered: &std::collections::HashSet<String>, before: Option<(bool, FormsDefinition)>) -> String {
    if let Some((false, _)) = before {
        return String::new();
    }
    if before.is_none() {
        let steps = seen_steps(definition, &|_| true);
        if steps.len() <= SEEN_BYTES { return format!(r#"{{"partial":false,"steps":{steps}}}"#); }
    }
    let mut kept = before.map_or_else(FormsDefinition::default, |(_, seen)| seen);
    let known: std::collections::HashSet<String> = kept.steps.iter().flat_map(|step| &step.blocks).map(|question| question.id.clone()).collect();
    for step in &definition.steps {
        for question in step.blocks.iter().filter(|question| answered.contains(&question.id) && !known.contains(&question.id)) {
            let position = kept.steps.iter().position(|seen| seen.id == step.id).unwrap_or_else(|| {
                let mut seen = step.clone();
                seen.blocks = Vec::new();
                kept.steps.push(seen);
                kept.steps.len() - 1
            });
            if let Some(seen) = kept.steps.get_mut(position) { seen.blocks.push(asked(question)); }
        }
    }
    format!(r#"{{"partial":true,"steps":{}}}"#, seen_steps(&kept, &|_| true))
}

/// 💾️ The window configuration that keeps the working answers across a reload. Stored answer text is copied as is; only file
/// answers are parsed, to leave their content out.
pub fn persisted(definition: &crate::schema::definition::FormsDefinition, window: &config::FormsTryWindowConfig, transient: &transient::FormsTryWindowTransient) -> config::FormsTryWindowConfig {
    if window.delivered { return settled(window); }
    let mut members = Vec::new();
    let mut answered = std::collections::HashSet::new();
    for (key, chunks) in transient.try_values.iter_chunks() {
        let mut raw = chunks.iter().fold(String::new(), |mut raw, chunk| {
            raw.push_str(chunk);
            raw
        });
        if answering::question(definition, &key).is_some_and(|question| question.kind == "file") {
            if let Ok(Value::Object(file)) = semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject) {
                raw = semio_framework_pack_json::to_string(&Value::Object(file.into_entries().into_iter().filter(|(name, _)| name != "content").collect()));
            }
        }
        members.push(format!("{}:{raw}", semio_framework_pack_json::to_string(&Value::from(key.clone()))));
        answered.insert(key.to_string());
    }
    let seen_json = if members.is_empty() {
        String::new()
    } else {
        let next = seen_text(definition, &answered, seen(&window.seen_json));
        if next.is_empty() { window.seen_json.clone() } else { next }
    };
    seeded(definition, config::FormsTryWindowConfig { seen_json, answers_json: if members.is_empty() { String::new() } else { format!("{{{}}}", members.join(",")) }, ..window.clone() })
}

/// 📬️ The window once its response is in the form: the answers live there, so no local copy is kept.
pub fn settled(window: &config::FormsTryWindowConfig) -> config::FormsTryWindowConfig {
    config::FormsTryWindowConfig { delivered: true, seen_json: String::new(), answers_json: String::new(), ..window.clone() }
}

/// 📬️ Where the submission of this window stands.
pub fn delivery(spec: &crate::FormsSnapshot, window: &config::FormsTryWindowConfig) -> answering::Delivery {
    let id = window.submitted_response_id.as_ref();
    answering::delivery(id.is_some(), window.delivered, id.is_some_and(|id| spec.responses.iter().any(|response| &response.id == id)))
}

fn answered_values(answers_json: &str) -> PlaybookValues {
    let mut values = PlaybookValues::new();
    if let Ok(semio_framework_value::DslValue::Object(members)) = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(answers_json, semio_framework_pack_json::JsonMemberPolicy::Reject) {
        for (key, value) in members { values.insert(key, value); }
    }
    values
}

/// 🔔️ How the form differs from the one the respondent answered: removed, changed and added questions.
pub fn changes(definition: &crate::schema::definition::FormsDefinition, window: &config::FormsTryWindowConfig) -> Vec<FormsAnswerDrift> {
    let Some((partial, seen)) = seen(&window.seen_json) else { return Vec::new() };
    let values = answered_values(&window.answers_json);
    let mut drifts = answer_drift(&seen, definition, &values);
    values.retire_cold();
    if partial { drifts.retain(|drift| drift.change != "added"); }
    drifts
}

/// 👌️ Takes the current form as seen.
pub fn acknowledged(definition: &crate::schema::definition::FormsDefinition, window: &config::FormsTryWindowConfig) -> config::FormsTryWindowConfig {
    let values = answered_values(&window.answers_json);
    let answered: std::collections::HashSet<String> = definition.steps.iter().flat_map(|step| &step.blocks).filter(|question| values.get(&question.id).is_some()).map(|question| question.id.clone()).collect();
    values.retire_cold();
    let seen_json = if window.answers_json.is_empty() { String::new() } else { seen_text(definition, &answered, None) };
    config::FormsTryWindowConfig { seen_json, ..window.clone() }
}

/// 🚨️ Per page of one step, whether it holds an invalid answer.
pub fn failing_pages(definition: &crate::schema::definition::FormsDefinition, index: usize, stored: &dyn Fn(&str) -> Option<Value>, offered: &[String], seed: Option<u32>) -> Vec<bool> {
    let step = &definition.steps[index];
    let values = answering::step_values(definition, &[step], stored);
    let visible = ordered(seed, step, &values);
    let failures = answering::failures(step, &values, offered);
    let costs: Vec<usize> = visible.iter().map(|question| render::try_node_cost(question)).collect();
    answering::pages(&costs, PAGE_NODE_BUDGET).into_iter().map(|(start, end)| visible[start..end].iter().any(|question| failures.iter().any(|failure| failure.question_id == question.id))).collect()
}

/// 🧭️ One navigation command of this window; `None` asks the caller to commit the response.
pub fn navigate(command: Command, target: Option<&str>, spec: &crate::FormsSnapshot, window: &config::FormsTryWindowConfig, transient: &transient::FormsTryWindowTransient, offered: &[String]) -> Option<config::FormsTryWindowConfig> {
    let definition = &spec.definition;
    let stored = stored(definition, window, transient);
    let values = answering::step_values(definition, &[], &stored);
    let navigation = answering::navigate(definition, &answer_state(window), &values, command, target, spec.responses.len(), &mut |index| failing_pages(definition, index, &stored, offered, question_seed(definition, window)));
    match navigation {
        Navigation::Move(state) => {
            let mut next = seeded(definition, with_state(window, state));
            if next.attempted && matches!(command, Command::Next | Command::Submit) { next.refusals = window.refusals.wrapping_add(1); }
            Some(next)
        }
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
        resources: window.map(|(window_id, _)| semio_plugin::WindowResourceRequests { window_id, body_key: FORMS_PLAY_BODY_TRY, requests: &view.tree_windows }),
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
    render::render_question(&form(&bind, contributions, view), question, &render::Answer { value: &value, error, filter: "", offset: 0, column_offset: 0 })
}

/// 🧮️ The computed answer of a calculated question; `Null` while its inputs are missing.
fn computed(values: &PlaybookValues, id: &str) -> Value {
    values.get(id).map_or(Value::Null, semio_framework_pack_json::from_dsl_value)
}

fn page_text(key: &str, value: Option<&str>) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    value.map_or_else(|| Ok(Vec::new()), |value| render::paragraphs(key, value))
}

fn navigation_row(form: &render::Form<'_>, buttons: Vec<(&str, &str, &str, &str, Vec<(&'static str, ui::UiValue)>)>) -> UiAssemblyResult<ui::BuiltNode> {
    let buttons = buttons.into_iter().map(|(key, text, icon, command, args)| render::button(form, key, text, icon, command, args)).collect::<UiAssemblyResult<Vec<_>>>()?;
    render::action_row("forms-try.navigation", form.german, buttons)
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
    let visible = ordered(question_seed(definition, window), step, &values);
    let failures = answering::failures(step, &values, &render::offered_kinds(form.contributions));
    let costs: Vec<usize> = visible.iter().map(|question| render::try_node_cost(question)).collect();
    let pages = answering::pages(&costs, PAGE_NODE_BUDGET);
    let page = (window.current_page as usize).min(pages.len() - 1);
    let (start, end) = pages[page];
    let mut children = Vec::new();
    if definition.settings.as_ref().and_then(|settings| settings.show_progress) != Some(false) {
        let text = format!("{} {position} / {total}", labels.step_progress.as_str());
        children.push(ui_admit(ui_admit(ui::progress(position as f64, render::label(&text)?).total(total as f64).try_id("forms-try.progress"))?.try_build())?);
    }
    let moved = window.started || window.current_step_index != 0 || window.current_page != 0;
    let words = answering::words(form.german);
    let insert = |text: &str| piped(definition, PipeAnchor::Step(&step.id), text, &values, &words);
    let step_title = insert(&step.title);
    children.push(if moved && !window.attempted { render::focus_node("forms-try.step-title", &step_title, &format!("page:{}:{page}", step.id))? } else { render::text_node("forms-try.step-title", &step_title, true)? });
    children.extend(page_text("forms-try.step-description", step.description.as_deref().map(insert).as_deref())?);
    if pages.len() > 1 {
        let text = if form.german { format!("Teil {} von {}", page + 1, pages.len()) } else { format!("Part {} of {}", page + 1, pages.len()) };
        children.push(render::text_node("forms-try.part", &text, false)?);
    }
    let answers: Vec<_> = visible[start..end]
        .iter()
        .map(|question| {
            let value = stored(&question.id);
            let limit = transient.notice.as_ref().filter(|notice| notice.question_id == question.id);
            let touched = value.is_some() || window.attempted;
            let error = limit
                .map(|notice| render::error_text(form.german, &notice.code, &question.kind, Some(&notice.limit), None))
                .or_else(|| failures.iter().find(|failure| touched && failure.question_id == question.id).map(|failure| render::error_text(form.german, &failure.code, &question.kind, failure.bound.as_deref(), question.rules.as_ref().and_then(|rules| rules.message.as_deref()))));
            let shown = if question.kind == "calculated" { computed(&values, &question.id) } else { value.unwrap_or_else(|| answering::initial_answer(question)) };
            (answering::piped_question(definition, question, &values, form.german), shown, error)
        })
        .collect();
    let problems: Vec<_> = answers.iter().filter_map(|(question, _, error)| error.as_ref().filter(|_| window.attempted).map(|error| format!("{}: {error}", question.label))).collect();
    if !problems.is_empty() {
        let heading = match (form.german, problems.len()) {
            (false, 1) => "Please check 1 answer:".to_string(),
            (false, count) => format!("Please check {count} answers:"),
            (true, 1) => "Bitte prüfen Sie 1 Antwort:".to_string(),
            (true, count) => format!("Bitte prüfen Sie {count} Antworten:"),
        };
        let mut summary = vec![render::focus_node("forms-try.problems.heading", &format!("{heading} {}", problems[0]), &format!("problems:{}:{page}:{}:{}", step.id, problems.len(), window.refusals))?];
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
        let filter = transient.view_value(&question.id, "filter").and_then(|value| value.as_str().map(str::to_string)).unwrap_or_default();
        let offset = transient.view_value(&question.id, "offset").and_then(|value| value.as_f64()).unwrap_or(0.0) as usize;
        let column_offset = if question.kind == "matrix" {
            transient.view_value(&question.id, "columnOffset").and_then(|value| value.as_f64()).unwrap_or(0.0) as usize
        } else { 0 };
        children.push(render::render_question_ordered(form, question, &render::Answer { value, error: error.as_deref(), filter: &filter, offset, column_offset }, option_seed(definition, window))?);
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
        Value::Object(object) if crate::playbook::is_extension_block_kind(&question.kind) => object.iter().filter(|(name, _)| !name.starts_with("__")).map(|(name, member)| format!("{name}: {}", item(member))).collect::<Vec<_>>().join(", "),
        other => item(other),
    }
}

fn review_page(spec: &crate::FormsSnapshot, values: &PlaybookValues, window: &config::FormsTryWindowConfig, stored: &dyn Fn(&str) -> Option<Value>, form: &render::Form<'_>, labels: &FormsLabels) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let definition = &spec.definition;
    let steps = answering::visible_steps(definition, values);
    let all: Vec<&crate::FormStep> = steps.iter().map(|index| &definition.steps[*index]).collect();
    let answers = answering::step_values(definition, &all, stored);
    let rows: Vec<(&crate::FormStep, &FormQuestion)> = all.iter().flat_map(|step| ordered(question_seed(definition, window), step, &answers).into_iter().filter(|question| !matches!(question.kind.as_str(), "note" | "image")).map(move |question| (*step, question))).collect();
    let pages = rows.len().div_ceil(REVIEW_PAGE_ROWS).max(1);
    let page = (window.current_page as usize).min(pages - 1);
    let mut children = vec![render::focus_node("forms-try.review", if form.german { "Antworten prüfen" } else { "Review your answers" }, &format!("review:{page}"))?];
    let mut previous = "";
    for (step, question) in rows.iter().skip(page * REVIEW_PAGE_ROWS).take(REVIEW_PAGE_ROWS) {
        if previous != step.id {
            previous = &step.id;
            let title = piped(definition, PipeAnchor::Step(&step.id), &step.title, &answers, &answering::words(form.german));
            let edit = if form.german { format!("{title} bearbeiten") } else { format!("Edit {title}") };
            children.push(render::button(form, &format!("forms-try.review.{}.edit", step.id), &edit, "pencil", "previousStep", vec![("stepId", ui_value_text(&step.id)?)])?);
        }
        let summary = if !crate::schema::validation::is_askable(&question.kind, &render::offered_kinds(form.contributions)) {
            render::skipped_text(form.german).to_string()
        } else if question.kind == "calculated" {
            render::calculated_text(&computed(&answers, &question.id), question.unit.as_deref())
        } else {
            answer_summary(question, &stored(&question.id).unwrap_or_else(|| answering::initial_answer(question)), form.german)
        };
        children.push(render::text_node(&format!("forms-try.review.{}", question.id), &format!("{}: {summary}", answering::piped_question(definition, question, &answers, form.german).label), false)?);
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

/// 📮️ Where the answers are and how they reach the author: nothing is sent by submitting on a page without a server.
fn answer_file(response_id: &str, view: &semio_plugin::ViewModel) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let plain = |command: &str, args: Vec<(&'static str, ui::UiValue)>| forms_action(command, Some(ui_value_map(args)?));
    let mut host = form(&plain, &[], view);
    host.text_route = None;
    let note = if host.german { "Ohne Server bleiben Ihre Antworten in diesem Browser, bis Sie die Antwortdatei herunterladen und an die Person senden, die das Formular erstellt hat." } else { "Without a server, your answers stay in this browser until you download the answer file and send it to the person who made the form." };
    let download = if host.german { "Antwortdatei herunterladen" } else { "Download answer file" };
    Ok(vec![
        render::text_node("forms-try.answers.note", note, false)?,
        render::action_row("forms-try.answers.actions", host.german, vec![render::button(&host, "forms-try.answers.download", download, "download", "exportSnapshot", vec![("format", ui_value_text("answers")?), ("response", ui_value_text(response_id)?)])?])?,
    ])
}

/// 🔗️ The thank-you page's link; the host opens its address when the respondent asks.
fn thanks_link(thanks: &crate::schema::definition::FormsThanks, view: &semio_plugin::ViewModel) -> UiAssemblyResult<Option<ui::BuiltNode>> {
    let Some(address) = thanks.link_url.as_deref().filter(|address| is_thanks_link(address)) else { return Ok(None) };
    let plain = |command: &str, args: Vec<(&'static str, ui::UiValue)>| forms_action(command, Some(ui_value_map(args)?));
    let mut host = form(&plain, &[], view);
    host.text_route = None;
    let text = thanks.link_label.as_deref().filter(|label| !label.is_empty()).unwrap_or(address);
    render::button(&host, "forms-try.thanks.link", text, "external-link", "openThanksLink", Vec::new()).map(Some)
}

/// 🔔️ What changed under the respondent's answers, to be acknowledged before submitting.
fn change_notice(spec: &crate::FormsSnapshot, window: &config::FormsTryWindowConfig, form: &render::Form<'_>) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let changes = changes(&spec.definition, window);
    if changes.is_empty() { return Ok(Vec::new()); }
    let heading = if form.german { "Das Formular wurde geändert. Bitte prüfen Sie vor dem Absenden:" } else { "The form changed. Please check before submitting:" };
    let mut notice = vec![render::text_node("forms-try.changes.heading", heading, true)?];
    for (index, change) in changes.iter().take(LISTED_PROBLEMS).enumerate() {
        let text = match (change.change.as_str(), form.german) {
            ("removed", false) => format!("“{}” was removed; your answer to it will not be submitted.", change.label),
            ("removed", true) => format!("„{}“ wurde entfernt; Ihre Antwort darauf wird nicht gesendet.", change.label),
            ("added", false) => format!("“{}” is a new question.", change.label),
            ("added", true) => format!("„{}“ ist eine neue Frage.", change.label),
            (_, false) => format!("“{}” was reworded or changed.", change.label),
            (_, true) => format!("„{}“ wurde umformuliert oder geändert.", change.label),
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
    let delivery = delivery(spec, window_config);
    let submitted = matches!(delivery, answering::Delivery::Arrived | answering::Delivery::Delivered);
    let pending = delivery == answering::Delivery::InFlight;
    let stored = stored(&spec.definition, window_config, transient);
    let values = answering::step_values(definition, &[], &stored);
    let now = dsl::os_identity::unix_millis();
    let phase = answering::scheduled(definition, answering::phase(definition, &AnswerState { pending, ..answer_state(window_config) }, &values, spec.responses.len(), submitted), now);
    let title = spec.title.as_deref().unwrap_or(labels.form_fallback_title.as_str());
    let mut children = vec![render::text_node("forms-try.title", title, true)?];
    children.splice(0..0, render::theme_scope("forms-try.theme", definition.theme.as_ref())?);
    match phase {
        Phase::Submitted => {
            if let Some(heading) = children.last_mut() { *heading = render::focus_node("forms-try.title", title, "submitted")?; }
            let thanks = definition.thanks.as_ref();
            let response = spec.responses.iter().find(|response| Some(&response.id) == window_config.submitted_response_id.as_ref());
            let score = response.and_then(|response| score(definition, &response.answers));
            let mut sent = PlaybookValues::new();
            for answer in response.iter().flat_map(|response| &response.answers) { sent.insert(answer.question_id.clone(), answer.value.clone()); }
            let insert = |text: &str| piped(definition, PipeAnchor::End, text, &sent, &answering::words(form.german));
            let heading = thanks.and_then(|thanks| thanks.title.as_deref()).map(insert);
            let text = thanks.and_then(|thanks| thanks.text.as_deref()).map(insert);
            let shows = definition.settings.as_ref().and_then(|settings| settings.show_answers) == Some(true);
            let checked: Vec<String> = response.filter(|_| shows).map_or_else(Vec::new, |response| {
                let questions: Vec<&FormQuestion> = definition.steps.iter().flat_map(|step| &step.blocks).collect();
                question_results(definition, &response.answers)
                    .iter()
                    .filter_map(|result| {
                        let question = questions.iter().find(|question| question.id == result.question_id)?;
                        let label = piped(definition, PipeAnchor::Question(&question.id), &question.label, &sent, &answering::words(form.german));
                        Some(if result.correct {
                            format!("✓ {label}: {}", if form.german { "richtig" } else { "right" })
                        } else {
                            let expected = question.score.as_ref().map_or_else(String::new, |rule| answer_text(&question_column(question), &rule.correct, &answering::words(form.german)));
                            if form.german { format!("✗ {label}: falsch. Richtige Antwort: {expected}") } else { format!("✗ {label}: wrong. Correct answer: {expected}") }
                        })
                    })
                    .collect()
            });
            sent.retire_cold();
            if let Some(heading) = &heading { children.push(render::text_node("forms-try.thanks.title", heading, true)?); }
            children.extend(render::paragraphs("forms-try.submitted", text.as_deref().unwrap_or(labels.submitted.as_str()))?);
            if let Some(thanks) = thanks { children.extend(thanks_link(thanks, view)?); }
            if let Some(score) = score {
                let total = if form.german { format!("Ihre Punktzahl: {} von {}", score.points, score.maximum) } else { format!("Your score: {} of {}", score.points, score.maximum) };
                children.push(render::text_node("forms-try.score", &total, true)?);
                if let Some(result) = &score.result { children.extend(render::paragraphs("forms-try.score.result", result)?); }
            }
            for (index, line) in checked.iter().take(CHECKED_ROWS).enumerate() {
                children.extend(render::paragraphs(&format!("forms-try.checked.{index}"), line)?);
            }
            if checked.len() > CHECKED_ROWS {
                let more = if form.german { format!("und {} weitere", checked.len() - CHECKED_ROWS) } else { format!("and {} more", checked.len() - CHECKED_ROWS) };
                children.push(render::text_node("forms-try.checked.more", &more, false)?);
            }
            if let Some(response) = response { children.extend(answer_file(&response.id, view)?); }
            let settings = definition.settings.as_ref();
            let open = schedule(settings, now) == FormsSchedule::Open && settings.and_then(|settings| settings.closed) != Some(true) && settings.and_then(|settings| settings.response_limit).is_none_or(|limit| spec.responses.len() < limit as usize);
            if open { children.push(render::button(&form, "forms-try.respond-again", labels.respond_again.as_str(), "rotate-ccw", "resetTry", Vec::new())?); }
        }
        Phase::Sending => {
            children.push(render::text_node("forms-try.sending", if form.german { "Ihre Antwort wird gesendet …" } else { "Sending your response…" }, false)?);
            children.push(render::button(&form, "forms-try.retry", if form.german { "Erneut senden" } else { "Send again" }, "rotate-ccw", "submit", vec![("retry", ui::UiValue::Bool(true))])?);
        }
        Phase::Closed => children.push(render::text_node("forms-try.closed", if form.german { "Dieses Formular nimmt keine Antworten mehr an." } else { "This form no longer accepts responses." }, false)?),
        Phase::Upcoming | Phase::Ended => {
            let upcoming = phase == Phase::Upcoming;
            let time = definition.settings.as_ref().and_then(|settings| if upcoming { settings.opens_at.as_deref() } else { settings.closes_at.as_deref() }).unwrap_or_default();
            children.push(render::text_node("forms-try.schedule", &answering::schedule_notice(upcoming, time, form.german), false)?);
        }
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
    render::form_stack("forms-try", title, children)
}
//#endregion 🔖️Render
