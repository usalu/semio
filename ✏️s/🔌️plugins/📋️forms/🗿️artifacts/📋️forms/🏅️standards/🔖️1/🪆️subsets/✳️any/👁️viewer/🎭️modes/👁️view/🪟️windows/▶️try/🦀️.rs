//! 👓️ The read-only form: welcome, one page at a time and the thank-you page, every question drawn by the shared answering renderer
//! without action bindings, with conditions in words. Only the shown screen is rendered; the respondent's answers are never touched.

use crate::answering::{initial_answer, pages, render as answering};
use crate::forms_config::FormsConfig;
use crate::question_extensions::ExtensionSurface;
use crate::schema::definition::FormsDefinition;
use crate::schema::response::report::piping::preview;
use crate::viewer::forms::walkthrough::{describe_condition, question_chunks_for, screen_at, screen_count, QuestionChunk, Screen};
use crate::viewer::forms::FORMS_VIEW_APP_ID;
use crate::{FormExpr, FormQuestion, FormStep, FormsSnapshot};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_contract as ui;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "forms-view-try";
pub const BODY_KEY: &str = "forms.view.try";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Preview", "Vorschau"),
        body_key: BODY_KEY.into(),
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
const PREFIX: &str = "forms-view-try";
/// 🔢️ Nodes the questions of one part may use; the rest of the 128-node document holds the form's own texts and navigation.
const PART_NODES: usize = 88;
const PROSE_BYTES: usize = 4_096;
const JUMP_ITEMS: usize = 30;

fn admit<T, E>(value: Result<T, E>) -> UiAssemblyResult<T> {
    value.map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "forms viewer admission failed"))
}

struct Words {
    german: bool,
}

impl Words {
    fn say(&self, english: &'static str, german: &'static str) -> &'static str {
        if self.german { german } else { english }
    }
}

fn line(key: &str, value: &str) -> UiAssemblyResult<ui::BuiltNode> {
    answering::text_node(&format!("{PREFIX}.{key}"), value, false)
}

fn heading(key: &str, value: &str) -> UiAssemblyResult<ui::BuiltNode> {
    answering::text_node(&format!("{PREFIX}.{key}"), value, true)
}

/// 📚️ Authored prose, bounded so that it never crowds the questions out of the document.
fn prose(key: &str, value: &str) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let mut end = value.len().min(PROSE_BYTES);
    while !value.is_char_boundary(end) { end -= 1; }
    let shown = if end < value.len() { format!("{}…", &value[..end]) } else { value.to_string() };
    answering::paragraphs(&format!("{PREFIX}.{key}"), &shown)
}

fn condition_line(words: &Words, definition: &FormsDefinition, key: &str, page: bool, condition: &FormExpr) -> UiAssemblyResult<ui::BuiltNode> {
    let lead = if page { words.say("Page shown only when", "Seite nur sichtbar, wenn") } else { words.say("Shown only when", "Nur sichtbar, wenn") };
    let comma = if words.german { "" } else { ":" };
    line(key, &format!("{lead}{comma} {}.", describe_condition(definition, condition, words.german)))
}

/// 🕳️ Why a question offers nothing to answer with.
fn lacking(words: &Words, question: &FormQuestion) -> Option<&'static str> {
    let no_options = question.options.as_ref().is_none_or(Vec::is_empty);
    match question.kind.as_str() {
        "single" | "multi" if no_options && question.allow_other != Some(true) => Some(words.say("No choices yet.", "Noch keine Auswahlmöglichkeiten.")),
        "ranking" if no_options => Some(words.say("No choices yet.", "Noch keine Auswahlmöglichkeiten.")),
        "matrix" if no_options || question.rows.as_ref().is_none_or(Vec::is_empty) => Some(words.say("This table has no rows or columns yet.", "Diese Tabelle hat noch keine Zeilen oder Spalten.")),
        "vector" if question.fields.as_ref().is_none_or(Vec::is_empty) => Some(words.say("No fields yet.", "Noch keine Felder.")),
        "image" if question.src.as_deref().is_none_or(str::is_empty) => Some(words.say("No image chosen.", "Kein Bild ausgewählt.")),
        "calculated" if question.expression.is_none() => Some(words.say("No formula yet.", "Noch keine Formel.")),
        _ => None,
    }
}

/// 🧱️ One chunk of one question: its condition on the first chunk, then the disabled control.
fn chunk(words: &Words, definition: &FormsDefinition, contributions: &[semio_framework::ProgramContributionEntry], question: &FormQuestion, offset: usize, view: &semio_plugin::ViewModel) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let mut nodes = Vec::new();
    let key = if offset == 0 { question.id.clone() } else { format!("{}.from{offset}", question.id) };
    if offset == 0 {
        if let Some(condition) = &question.condition { nodes.push(condition_line(words, definition, &format!("{key}.condition"), false, condition)?); }
    }
    let missing = lacking(words, question);
    if question.kind == "image" && missing.is_some() {
        nodes.push(line(&format!("{key}.empty"), &format!("{}: {}", question.alt.as_deref().unwrap_or(&question.label), missing.unwrap_or_default()))?);
        return Ok(nodes);
    }
    let prefix = if offset == 0 { PREFIX.to_string() } else { format!("{PREFIX}.from{offset}") };
    let form = answering::Form { prefix: &prefix, german: words.german, bind: None, text_route: None, resources: view.window_id.as_deref().map(|window_id| semio_plugin::WindowResourceRequests { window_id, body_key: BODY_KEY, requests: &view.tree_windows }), contributions, extension: ExtensionSurface::View, controller_id: FORMS_VIEW_APP_ID };
    let value = initial_answer(question);
    let mut shown = question.clone();
    shown.label = preview(definition, &question.label);
    shown.description = question.description.as_deref().map(|text| preview(definition, text));
    shown.text = question.text.as_deref().map(|text| preview(definition, text));
    nodes.push(answering::render_question(&form, &shown, &answering::Answer { value: &value, error: None, filter: "", offset, column_offset: 0 })?);
    if offset == 0 {
        if let Some(formula) = question.expression.as_ref().filter(|_| question.kind == "calculated").and_then(crate::schema::definition::formula::format) {
            nodes.push(line(&format!("{key}.formula"), &format!("{}: {formula}", words.say("Computed from", "Berechnet aus")))?);
        }
    }
    if let Some(missing) = missing { nodes.push(line(&format!("{key}.empty"), missing)?); }
    Ok(nodes)
}

/** 📋️ A bounded list exposes every column of a wide matrix without multiplying row pages. */
fn column_chunk(words: &Words, definition: &FormsDefinition, question: &FormQuestion, offset: usize) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let columns = question.options.as_deref().unwrap_or_default();
    let end = (offset + answering::SHOWN_CHOICES).min(columns.len());
    let key = format!("{}.columns{offset}", question.id);
    let title = preview(definition, &question.label);
    let mut nodes = vec![heading(&key, &format!("{} — {} {}–{} / {}", title, words.say("Columns", "Spalten"), offset + 1, end, columns.len()))?];
    for (index, column) in columns[offset..end].iter().enumerate() {
        nodes.push(line(&format!("{key}.{}", offset + index), &column.label)?);
    }
    Ok(nodes)
}

struct Target {
    screen: usize,
    page: Option<usize>,
}

fn move_args(target: &Target) -> UiAssemblyResult<Vec<(&'static str, ui::UiValue)>> {
    let page = target.page.map_or_else(|| "last".to_string(), |page| page.to_string());
    Ok(vec![("page", answering::value_text(&page)?), ("screen", answering::value_text(&target.screen.to_string())?)])
}

fn bind_move(command: &str, args: Vec<(&'static str, ui::UiValue)>) -> UiAssemblyResult<(semio_plugin::ActionId, Option<ui::UiValue>)> {
    let mut map = ui::UiMapBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "forms viewer argument admission failed"))?;
    for (key, value) in args { admit(map.push(key.to_owned(), value))?; }
    semio_plugin::ActionFactory::new(FORMS_VIEW_APP_ID).action(command, Some(ui::UiValue::Map(map.finish())))
}

/// 🔘️ A navigation button; without a target it is shown disabled.
fn step_button(words: &Words, key: &str, text: &str, icon: &str, target: Option<Target>) -> UiAssemblyResult<ui::BuiltNode> {
    let bind: &answering::Bind<'_> = &bind_move;
    let form = answering::Form { prefix: PREFIX, german: words.german, bind: target.as_ref().map(|_| bind), text_route: None, resources: None, contributions: &[], extension: ExtensionSurface::View, controller_id: FORMS_VIEW_APP_ID };
    let args = match &target { Some(target) => move_args(target)?, None => Vec::new() };
    answering::button(&form, &format!("{PREFIX}.{key}"), text, icon, "goToViewPage", args)
}

fn screen_name(words: &Words, definition: &FormsDefinition, screen: usize) -> String {
    match screen_at(definition, screen) {
        Screen::Welcome => words.say("Welcome", "Begrüßung").to_string(),
        Screen::Thanks => words.say("Thank-you page", "Dankesseite").to_string(),
        Screen::Step(index) => {
            let title = preview(definition, &definition.steps[index].title);
            if title.is_empty() { format!("{} {}", words.say("Page", "Seite"), index + 1) } else { format!("{}. {title}", index + 1) }
        }
    }
}

/// 🗺️ Direct access to any screen near the current one.
fn jump(words: &Words, definition: &FormsDefinition, current: usize) -> UiAssemblyResult<ui::BuiltNode> {
    let count = screen_count(definition);
    let start = current.saturating_sub(JUMP_ITEMS / 2).min(count.saturating_sub(JUMP_ITEMS));
    let mut select = ui::select(answering::ui_text(&current.to_string())?);
    for screen in start..count.min(start + JUMP_ITEMS) {
        select = admit(select.try_item(answering::ui_text(&screen.to_string())?, answering::label(&screen_name(words, definition, screen))?))?;
    }
    let mut node: ui::BuiltNode = select.into();
    node.key = answering::ui_text(&format!("{PREFIX}.jump"))?;
    node.accessibility.label = Some(answering::label(words.say("Go to page", "Zu Seite springen"))?);
    let (action, args) = bind_move("goToViewPage", Vec::new())?;
    admit(node.bindings.try_push(ui::ActionBinding { trigger: ui::Trigger::Change, action, args, capability: None }))?;
    Ok(node)
}

/// 📄️ The questions of the shown part of one page; only this page is measured and only this part is built.
fn step_screen(words: &Words, definition: &FormsDefinition, contributions: &[semio_framework::ProgramContributionEntry], index: usize, page: usize, children: &mut Vec<ui::BuiltNode>, view: &semio_plugin::ViewModel) -> UiAssemblyResult<(usize, usize)> {
    let step: &FormStep = &definition.steps[index];
    if definition.settings.as_ref().and_then(|settings| settings.show_progress) != Some(false) {
        let total = definition.steps.len();
        children.push(line("progress", &if words.german { format!("Seite {} von {total}", index + 1) } else { format!("Page {} of {total}", index + 1) })?);
    }
    if !step.title.is_empty() { children.push(heading("step-title", &preview(definition, &step.title))?); }
    if let Some(description) = &step.description { children.extend(prose("step-description", &preview(definition, description))?); }
    if let Some(condition) = &step.condition { children.push(condition_line(words, definition, "step-condition", true, condition)?); }
    let chunks: Vec<(&FormQuestion, QuestionChunk)> = step.blocks.iter().flat_map(|question| question_chunks_for(question, view.window_id.is_some()).into_iter().map(move |chunk| (question, chunk))).collect();
    let costs: Vec<usize> = chunks.iter().map(|(question, chunk)| match chunk {
        QuestionChunk::Control(offset) => answering::node_cost(question) + usize::from(*offset == 0 && question.expression.is_some()) + usize::from(*offset == 0 && question.condition.is_some()) + usize::from(lacking(words, question).is_some()),
        QuestionChunk::Columns(offset) => 1 + question.options.as_ref().map_or(0, |columns| columns.len().saturating_sub(*offset).min(answering::SHOWN_CHOICES)),
    }).collect();
    let parts = pages(&costs, PART_NODES);
    let page = page.min(parts.len() - 1);
    let (from, to) = parts[page];
    if chunks.is_empty() { children.push(line("no-questions", words.say("This page has no questions yet.", "Diese Seite hat noch keine Fragen."))?); }
    for (question, part) in &chunks[from..to] {
        match part {
            QuestionChunk::Control(offset) => children.extend(chunk(words, definition, contributions, question, *offset, view)?),
            QuestionChunk::Columns(offset) => children.extend(column_chunk(words, definition, question, *offset)?),
        }
    }
    if parts.len() > 1 {
        children.push(line("part", &if words.german { format!("Teil {} von {}", page + 1, parts.len()) } else { format!("Part {} of {}", page + 1, parts.len()) })?);
    }
    Ok((page, parts.len()))
}

pub fn render(document: &FormsSnapshot, config: &FormsConfig, view: &semio_plugin::ViewModel) -> UiAssemblyResult<ui::BuiltNode> {
    let words = Words { german: view.locale == semio_ui_locale::Locale::De };
    let definition = &document.definition;
    let contributions = semio_framework::parse_contributions(&config.contributions_json);
    let count = screen_count(definition);
    let current = (config.viewer_screen as usize).min(count.saturating_sub(1));
    let title = document.title.as_deref().filter(|title| !title.is_empty()).unwrap_or(words.say("Untitled form", "Formular ohne Titel"));
    let mut children = answering::theme_scope(&format!("{PREFIX}.theme"), definition.theme.as_ref())?;
    children.push(heading("title", title)?);
    if current == 0 {
        if let Some(description) = &definition.description { children.extend(prose("description", description)?); }
        if let Some(settings) = &definition.settings {
            if settings.closed == Some(true) { children.push(line("closed", words.say("This form is closed and accepts no answers.", "Dieses Formular ist geschlossen und nimmt keine Antworten an."))?); }
            if let Some(limit) = settings.response_limit {
                children.push(line("limit", &if words.german { format!("Nimmt höchstens {limit} Antworten an.") } else { format!("Accepts at most {limit} responses.") })?);
            }
            if let Some(opens) = &settings.opens_at { children.push(line("opens", &format!("{}: {opens} UTC", words.say("Opens", "Öffnet")))?); }
            if let Some(closes) = &settings.closes_at { children.push(line("closes", &format!("{}: {closes} UTC", words.say("Closes", "Schließt")))?); }
        }
    }
    if count == 0 {
        children.push(line("empty", words.say("This form has no pages yet.", "Dieses Formular hat noch keine Seiten."))?);
        return answering::stack(PREFIX, ui::Axis::Vertical, children);
    }
    let (mut page, mut parts) = (0, 1);
    let mut forward = words.say("Next", "Weiter").to_string();
    match screen_at(definition, current) {
        Screen::Welcome => {
            let welcome = definition.welcome.clone().unwrap_or_default();
            if let Some(welcome_title) = &welcome.title { children.push(heading("welcome-title", welcome_title)?); }
            if let Some(text) = &welcome.text { children.extend(prose("welcome-text", text)?); }
            forward = welcome.button.filter(|button| !button.is_empty()).unwrap_or_else(|| words.say("Start", "Starten").to_string());
        }
        Screen::Step(index) => {
            (page, parts) = step_screen(&words, definition, &contributions, index, config.viewer_page as usize, &mut children, view)?;
            if index + 1 == definition.steps.len() && page + 1 == parts {
                let settings = definition.settings.as_ref();
                if settings.and_then(|settings| settings.review) == Some(true) { children.push(line("review", words.say("Answers are reviewed before they are sent.", "Die Antworten werden vor dem Absenden überprüft."))?); }
                let submit = settings.and_then(|settings| settings.submit_label.as_deref()).filter(|label| !label.is_empty()).unwrap_or(words.say("Submit", "Absenden"));
                children.push(step_button(&words, "submit", submit, "check", None)?);
            }
        }
        Screen::Thanks => {
            let points: u64 = definition.steps.iter().flat_map(|step| &step.blocks).filter_map(|question| question.score.as_ref()).map(|score| u64::from(score.points)).sum();
            if points > 0 {
                children.push(line("score", &if words.german { format!("Zeigt die Punktzahl von höchstens {points} Punkten.") } else { format!("Shows the score out of at most {points} points.") })?);
                if definition.settings.as_ref().and_then(|settings| settings.show_answers) == Some(true) { children.push(line("answers", words.say("Right and wrong answers are shown with the correct ones.", "Richtige und falsche Antworten werden mit den Lösungen gezeigt."))?); }
                if let Some(ranges) = &definition.results { children.extend(prose("results", &crate::schema::definition::result_ranges_text(ranges))?); }
            }
            let thanks = definition.thanks.clone().unwrap_or_default();
            children.push(line("thanks-note", words.say("Shown after submitting:", "Wird nach dem Absenden gezeigt:"))?);
            children.push(heading("thanks-title", &preview(definition, thanks.title.as_deref().filter(|title| !title.is_empty()).unwrap_or(words.say("Thank you", "Vielen Dank"))))?);
            children.extend(prose("thanks-text", &preview(definition, thanks.text.as_deref().unwrap_or(words.say("Your answers were recorded.", "Ihre Antworten wurden gespeichert."))))?);
            if let Some(address) = &thanks.link_url { children.push(line("thanks-link", &format!("{}: {}", thanks.link_label.as_deref().filter(|label| !label.is_empty()).unwrap_or("Link"), address))?); }
        }
    }
    let back = if page > 0 { Some(Target { screen: current, page: Some(page - 1) }) } else { current.checked_sub(1).map(|screen| Target { screen, page: None }) };
    let next = if page + 1 < parts { Some(Target { screen: current, page: Some(page + 1) }) } else { Some(current + 1).filter(|screen| *screen < count).map(|screen| Target { screen, page: Some(0) }) };
    let navigation = vec![step_button(&words, "back", words.say("Back", "Zurück"), "chevron-left", back)?, jump(&words, definition, current)?, step_button(&words, "next", &forward, "chevron-right", next)?];
    children.push(answering::action_row(&format!("{PREFIX}.navigation"), words.german, navigation)?);
    answering::form_stack(PREFIX, title, children)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
