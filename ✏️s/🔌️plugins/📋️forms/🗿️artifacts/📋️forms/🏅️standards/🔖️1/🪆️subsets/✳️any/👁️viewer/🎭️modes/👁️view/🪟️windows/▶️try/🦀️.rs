//! 👓️ The read-only form: welcome, one page at a time and the thank-you page, every question drawn by the shared answering renderer
//! without action bindings, with conditions in words. Only the shown screen is rendered; the respondent's answers are never touched.

use crate::answering::{initial_answer, pages, render as answering};
use crate::forms_config::FormsConfig;
use crate::question_extensions::ExtensionSurface;
use crate::schema::definition::FormsDefinition;
use crate::viewer::forms::walkthrough::{describe_condition, question_offsets, screen_at, screen_count, Screen};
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
        _ => None,
    }
}

/// 🧱️ One chunk of one question: its condition on the first chunk, then the disabled control.
fn chunk(words: &Words, definition: &FormsDefinition, contributions: &[semio_framework::ProgramContributionEntry], question: &FormQuestion, offset: usize) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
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
    let form = answering::Form { prefix: &prefix, german: words.german, bind: None, text_route: None, contributions, extension: ExtensionSurface::View, controller_id: FORMS_VIEW_APP_ID };
    let value = initial_answer(question);
    nodes.push(answering::render_question(&form, question, &answering::Answer { value: &value, error: None, filter: "", offset })?);
    if let Some(missing) = missing { nodes.push(line(&format!("{key}.empty"), missing)?); }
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
    let form = answering::Form { prefix: PREFIX, german: words.german, bind: target.as_ref().map(|_| bind), text_route: None, contributions: &[], extension: ExtensionSurface::View, controller_id: FORMS_VIEW_APP_ID };
    let args = match &target { Some(target) => move_args(target)?, None => Vec::new() };
    answering::button(&form, &format!("{PREFIX}.{key}"), text, icon, "goToViewPage", args)
}

fn screen_name(words: &Words, definition: &FormsDefinition, screen: usize) -> String {
    match screen_at(definition, screen) {
        Screen::Welcome => words.say("Welcome", "Begrüßung").to_string(),
        Screen::Thanks => words.say("Thank-you page", "Dankesseite").to_string(),
        Screen::Step(index) => {
            let title = &definition.steps[index].title;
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
fn step_screen(words: &Words, definition: &FormsDefinition, contributions: &[semio_framework::ProgramContributionEntry], index: usize, page: usize, children: &mut Vec<ui::BuiltNode>) -> UiAssemblyResult<(usize, usize)> {
    let step: &FormStep = &definition.steps[index];
    if definition.settings.as_ref().and_then(|settings| settings.show_progress) != Some(false) {
        let total = definition.steps.len();
        children.push(line("progress", &if words.german { format!("Seite {} von {total}", index + 1) } else { format!("Page {} of {total}", index + 1) })?);
    }
    if !step.title.is_empty() { children.push(heading("step-title", &step.title)?); }
    if let Some(description) = &step.description { children.extend(prose("step-description", description)?); }
    if let Some(condition) = &step.condition { children.push(condition_line(words, definition, "step-condition", true, condition)?); }
    let chunks: Vec<(&FormQuestion, usize)> = step.blocks.iter().flat_map(|question| question_offsets(question).into_iter().map(move |offset| (question, offset))).collect();
    let costs: Vec<usize> = chunks.iter().map(|(question, offset)| answering::node_cost(question) + usize::from(*offset == 0 && question.condition.is_some()) + usize::from(lacking(words, question).is_some())).collect();
    let parts = pages(&costs, PART_NODES);
    let page = page.min(parts.len() - 1);
    let (from, to) = parts[page];
    if chunks.is_empty() { children.push(line("no-questions", words.say("This page has no questions yet.", "Diese Seite hat noch keine Fragen."))?); }
    for (question, offset) in &chunks[from..to] {
        children.extend(chunk(words, definition, contributions, question, *offset)?);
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
    let mut children = vec![heading("title", title)?];
    if current == 0 {
        if let Some(description) = &definition.description { children.extend(prose("description", description)?); }
        if let Some(settings) = &definition.settings {
            if settings.closed == Some(true) { children.push(line("closed", words.say("This form is closed and accepts no answers.", "Dieses Formular ist geschlossen und nimmt keine Antworten an."))?); }
            if let Some(limit) = settings.response_limit {
                children.push(line("limit", &if words.german { format!("Nimmt höchstens {limit} Antworten an.") } else { format!("Accepts at most {limit} responses.") })?);
            }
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
            (page, parts) = step_screen(&words, definition, &contributions, index, config.viewer_page as usize, &mut children)?;
            if index + 1 == definition.steps.len() && page + 1 == parts {
                let settings = definition.settings.as_ref();
                if settings.and_then(|settings| settings.review) == Some(true) { children.push(line("review", words.say("Answers are reviewed before they are sent.", "Die Antworten werden vor dem Absenden überprüft."))?); }
                let submit = settings.and_then(|settings| settings.submit_label.as_deref()).filter(|label| !label.is_empty()).unwrap_or(words.say("Submit", "Absenden"));
                children.push(step_button(&words, "submit", submit, "check", None)?);
            }
        }
        Screen::Thanks => {
            let thanks = definition.thanks.clone().unwrap_or_default();
            children.push(line("thanks-note", words.say("Shown after submitting:", "Wird nach dem Absenden gezeigt:"))?);
            children.push(heading("thanks-title", thanks.title.as_deref().filter(|title| !title.is_empty()).unwrap_or(words.say("Thank you", "Vielen Dank")))?);
            children.extend(prose("thanks-text", thanks.text.as_deref().unwrap_or(words.say("Your answers were recorded.", "Ihre Antworten wurden gespeichert.")))?);
        }
    }
    let back = if page > 0 { Some(Target { screen: current, page: Some(page - 1) }) } else { current.checked_sub(1).map(|screen| Target { screen, page: None }) };
    let next = if page + 1 < parts { Some(Target { screen: current, page: Some(page + 1) }) } else { Some(current + 1).filter(|screen| *screen < count).map(|screen| Target { screen, page: Some(0) }) };
    let navigation = vec![step_button(&words, "back", words.say("Back", "Zurück"), "chevron-left", back)?, jump(&words, definition, current)?, step_button(&words, "next", &forward, "chevron-right", next)?];
    children.push(answering::stack(&format!("{PREFIX}.navigation"), ui::Axis::Horizontal, navigation)?);
    answering::stack(PREFIX, ui::Axis::Vertical, children)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
