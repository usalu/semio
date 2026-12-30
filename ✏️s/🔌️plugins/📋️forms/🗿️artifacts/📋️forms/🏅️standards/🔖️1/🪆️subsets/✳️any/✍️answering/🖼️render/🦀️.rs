//! 🖼️ One question of an answered form as a semantic UI subtree, for the Try window (with action bindings) and the viewer (read-only).

use super::{is_other, option_reference, OTHER};
use crate::question_extensions::{render_extension_question, ExtensionSurface};
use crate::FormQuestion;
use semio_framework_manifest_contribution::ProgramContributionEntry;
use semio_framework_pack_json::Value;
use semio_plugin::{PluginAssemblyError, UiAssemblyResult};
use semio_ui_contract as ui;
use ui::{Buildable, HasBase, HasChildren};

/// 🔢️ Maximum choices one control shows at a time.
pub const SHOWN_CHOICES: usize = 30;
/// 📐️ Matrix columns per page, leaving room for a selected off-page item.
pub const MATRIX_COLUMN_PAGE: usize = SHOWN_CHOICES - 1;
/// 🔢️ Ranking items or matrix rows one window shows; longer lists are stepped through.
pub const SHOWN_ROWS: usize = 16;
/// 📏️ Available question nodes on one Try page.
pub const CHOICE_PAGE_NODES: usize = 82;
/// 📷️ Reserves toolbar and control nodes and room for one off-page selection beside a choice.
const MAX_IMAGE_CARRIER_NODES: usize = (CHOICE_PAGE_NODES - 14 - 2 * 3) / 2;
const TEXT_BYTES: usize = 512;

pub type Bind<'a> = dyn Fn(&str, Vec<(&'static str, ui::UiValue)>) -> UiAssemblyResult<(semio_plugin::ActionId, Option<ui::UiValue>)> + 'a;

/// 📝️ Where the multi-line editor commits its text.
#[derive(Clone, Copy)]
pub struct TextRoute<'a> {
    pub controller_id: &'a str,
    pub window_id: &'a str,
    pub window_kind_id: &'a str,
}

pub struct Form<'a> {
    pub prefix: &'a str,
    pub german: bool,
    pub bind: Option<&'a Bind<'a>>,
    pub text_route: Option<TextRoute<'a>>,
    pub resources: Option<semio_plugin::WindowResourceRequests<'a>>,
    pub contributions: &'a [ProgramContributionEntry],
    pub extension: ExtensionSurface<'a>,
    pub controller_id: &'a str,
}

/// 🧾️ A question's value, error text, choice search, and row and column page offsets.
pub struct Answer<'a> {
    pub value: &'a Value,
    pub error: Option<&'a str>,
    pub filter: &'a str,
    pub offset: usize,
    pub column_offset: usize,
}

//#region 🔖️Texts
/// 💬️ The text for one error code; an authored message replaces every text except `required` and the local size bounds.
pub fn error_text(german: bool, code: &str, kind: &str, bound: Option<&str>, message: Option<&str>) -> String {
    if let Some(message) = message {
        if !matches!(code, "required" | "answerBytes" | "totalBytes") { return message.to_string(); }
    }
    let (plain, bounded): ((&str, &str), Option<(&str, &str)>) = match (code, kind) {
        ("required", _) => (("An answer is required.", "Eine Antwort ist erforderlich."), None),
        ("range", _) => (("Enter a value within the allowed range.", "Geben Sie einen Wert im erlaubten Bereich ein."), Some(("The value is outside the allowed range (limit {bound}).", "Der Wert liegt außerhalb des erlaubten Bereichs (Grenze {bound})."))),
        ("step", _) => (("Use the configured increment.", "Verwenden Sie die festgelegte Schrittweite."), Some(("Use steps of {bound}.", "Verwenden Sie Schritte von {bound}."))),
        ("option", _) => (("Choose from the available options.", "Wählen Sie aus den verfügbaren Optionen."), None),
        ("date", _) => (("Enter a valid date.", "Geben Sie ein gültiges Datum ein."), None),
        ("color", _) => (("Enter a color as #RRGGBB.", "Geben Sie eine Farbe als #RRGGBB ein."), None),
        ("vector", _) => (("Enter a number for every vector component.", "Geben Sie für jede Vektorkomponente eine Zahl ein."), None),
        ("format", "email") => (("Enter a valid email address.", "Geben Sie eine gültige E-Mail-Adresse ein."), None),
        ("format", "url") => (("Enter a valid web address.", "Geben Sie eine gültige Webadresse ein."), None),
        ("format", "phone") => (("Enter a valid phone number.", "Geben Sie eine gültige Telefonnummer ein."), None),
        ("format", "time") => (("Enter a time as HH:MM.", "Geben Sie eine Uhrzeit als HH:MM ein."), None),
        ("format", "dateTime") => (("Enter a date and time.", "Geben Sie Datum und Uhrzeit ein."), None),
        ("format", _) => (("Enter a value in the expected format.", "Geben Sie einen Wert im erwarteten Format ein."), None),
        ("tooShort", _) => (("The text is too short.", "Der Text ist zu kurz."), Some(("Enter at least {bound} characters.", "Geben Sie mindestens {bound} Zeichen ein."))),
        ("tooLong", _) => (("The text is too long.", "Der Text ist zu lang."), Some(("Enter at most {bound} characters.", "Geben Sie höchstens {bound} Zeichen ein."))),
        ("pattern", _) => (("The text does not match the required pattern.", "Der Text entspricht nicht dem verlangten Muster."), None),
        ("tooFew", _) => (("Choose more options.", "Wählen Sie mehr Optionen."), Some(("Choose at least {bound}.", "Wählen Sie mindestens {bound}."))),
        ("tooMany", _) => (("Choose fewer options.", "Wählen Sie weniger Optionen."), Some(("Choose at most {bound}.", "Wählen Sie höchstens {bound}."))),
        ("tooEarly", _) => (("The value is too early.", "Der Wert ist zu früh."), Some(("Choose {bound} or later.", "Wählen Sie {bound} oder später."))),
        ("tooLate", _) => (("The value is too late.", "Der Wert ist zu spät."), Some(("Choose {bound} or earlier.", "Wählen Sie {bound} oder früher."))),
        ("ranking", _) => (("Rank every option.", "Ordnen Sie jede Option ein."), None),
        ("matrix", _) => (("Answer every row.", "Beantworten Sie jede Zeile."), None),
        ("signature", _) => (("Sign in the box.", "Unterschreiben Sie im Feld."), None),
        ("file", _) => (("Choose a valid file.", "Wählen Sie eine gültige Datei."), Some(("Choose a file of at most {bound} bytes.", "Wählen Sie eine Datei von höchstens {bound} Bytes."))),
        ("totalBytes", _) => (("All answers together are too large.", "Alle Antworten zusammen sind zu groß."), Some(("All answers together are too large (limit {bound} bytes). Remove a file or shorten a text.", "Alle Antworten zusammen sind zu groß (Grenze {bound} Bytes). Entfernen Sie eine Datei oder kürzen Sie einen Text."))),
        ("answerBytes", _) => (("This answer is too large.", "Diese Antwort ist zu groß."), Some(("This answer is too large (limit {bound} bytes).", "Diese Antwort ist zu groß (Grenze {bound} Bytes)."))),
        _ => (("Enter a value of the expected type.", "Geben Sie einen Wert des erwarteten Typs ein."), None),
    };
    let pick = |pair: (&str, &str)| if german { pair.1.to_string() } else { pair.0.to_string() };
    match (bound, bounded) {
        (Some(bound), Some(template)) => pick(template).replace("{bound}", bound),
        _ => pick(plain),
    }
}
//#endregion 🔖️Texts

//#region 🔖️Nodes
fn admit<T, E>(value: Result<T, E>) -> UiAssemblyResult<T> {
    value.map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "forms answering admission failed"))
}

/// ✂️ The longest whole-character prefix one UI text carries.
pub fn clipped(value: &str) -> String {
    if value.len() <= TEXT_BYTES { return value.to_string(); }
    let mut end = TEXT_BYTES - '…'.len_utf8();
    while !value.is_char_boundary(end) { end -= 1; }
    format!("{}…", &value[..end])
}

pub fn label(value: &str) -> UiAssemblyResult<ui::Label> {
    admit(ui::Label::try_from(clipped(value).as_str()))
}

pub fn ui_text(value: &str) -> UiAssemblyResult<ui::UiText> {
    ui::UiText::try_from_str(&clipped(value)).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "forms answering text admission failed"))
}

pub fn value_text(value: &str) -> UiAssemblyResult<ui::UiValue> {
    Ok(ui::UiValue::Text(ui_text(value)?))
}

pub fn text_node(key: &str, value: &str, emphasize: bool) -> UiAssemblyResult<ui::BuiltNode> {
    let mut node: ui::BuiltNode = ui::text(label(value)?).emphasize(emphasize).into();
    node.key = ui_text(key)?;
    Ok(node)
}

/// 🎯️ A heading the renderer moves focus to once per `token`: the title of a new page, or the first problem.
pub fn focus_node(key: &str, value: &str, token: &str) -> UiAssemblyResult<ui::BuiltNode> {
    let mut node = text_node(key, value, true)?;
    if let ui::Component::Text(props) = &mut node.component {
        let mut attributes = ui::UiFixedMap::default();
        admit(attributes.try_push(ui_text("focusToken")?, ui_text(token)?))?;
        props.data_attributes = Some(attributes);
    }
    Ok(node)
}

/// 📚️ Long prose as consecutive text nodes, none cut.
pub fn paragraphs(key: &str, value: &str) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let mut nodes = Vec::new();
    let mut rest = value;
    while !rest.is_empty() {
        let mut end = rest.len().min(TEXT_BYTES);
        while !rest.is_char_boundary(end) { end -= 1; }
        nodes.push(text_node(&format!("{key}.{}", nodes.len()), &rest[..end], false)?);
        rest = &rest[end..];
    }
    Ok(nodes)
}

pub fn stack(key: &str, axis: ui::Axis, children: Vec<ui::BuiltNode>) -> UiAssemblyResult<ui::BuiltNode> {
    let mut node = admit(admit(ui::stack(axis).try_children(children))?.try_build())?;
    node.key = ui_text(key)?;
    Ok(node)
}

/// 🎨️ The theme scope of a themed form: the host styles the form it sits in and shows the cover picture and logo.
pub fn theme_scope(key: &str, theme: Option<&crate::schema::definition::FormsTheme>) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let Some(theme) = theme else { return Ok(Vec::new()) };
    let mut entries: Vec<(&str, ui::UiValue)> = Vec::new();
    for (name, value) in [("accent", &theme.accent), ("corners", &theme.corners), ("font", &theme.font), ("scheme", &theme.scheme)] {
        if let Some(value) = value { entries.push((name, value_text(value)?)); }
    }
    for (name, alt, picture) in [("cover", "coverAlt", &theme.cover), ("logo", "logoAlt", &theme.logo)] {
        let Some(picture) = picture else { continue };
        entries.push((name, admit(ui::UiValue::try_text_chunks(&picture.src, crate::schema::definition::FORMS_PICTURE_MAXIMUM_BYTES))?));
        entries.push((alt, value_text(&picture.alt)?));
    }
    entries.sort_by(|left, right| left.0.cmp(right.0));
    let mut map = admit(semio_plugin::UiMapBuilder::try_new().ok_or(()))?;
    for (name, value) in entries { admit(map.push(name.to_string(), value))?; }
    let node = admit(admit(ui::extension(ui_text("ui.theme-scope")?).props(ui::UiValue::Map(map.finish())).try_id(key))?.try_build())?;
    Ok(vec![node])
}

/// 📱️ A stack that says what it is, so a host lays it out for phones: the form as one column, its actions as a bottom row.
fn role_stack(key: &str, axis: ui::Axis, role: ui::ContainerRole, name: &str, children: Vec<ui::BuiltNode>) -> UiAssemblyResult<ui::BuiltNode> {
    let mut node = stack(key, axis, children)?;
    if let ui::Component::Container(props) = &mut node.component {
        props.role = role;
        props.label = Some(label(name)?);
    }
    Ok(node)
}

pub fn form_stack(key: &str, name: &str, children: Vec<ui::BuiltNode>) -> UiAssemblyResult<ui::BuiltNode> {
    role_stack(key, ui::Axis::Vertical, ui::ContainerRole::Form, name, children)
}

/// 🧭️ The navigation row; inside a form stack it stays in view while the page scrolls.
pub fn action_row(key: &str, german: bool, children: Vec<ui::BuiltNode>) -> UiAssemblyResult<ui::BuiltNode> {
    role_stack(key, ui::Axis::Horizontal, ui::ContainerRole::Toolbar, if german { "Navigation im Formular" } else { "Form navigation" }, children)
}

fn bound(form: &Form<'_>, mut node: ui::BuiltNode, key: &str, accessible: &str, trigger: ui::Trigger, command: &str, args: Vec<(&'static str, ui::UiValue)>) -> UiAssemblyResult<ui::BuiltNode> {
    node.key = ui_text(key)?;
    node.accessibility.label = Some(label(accessible)?);
    match form.bind {
        Some(bind) => {
            let (action, args) = bind(command, args)?;
            admit(node.bindings.try_push(ui::ActionBinding { trigger, action, args, capability: None }))?;
        }
        None => node.disabled = true,
    }
    Ok(node)
}

fn change(form: &Form<'_>, builder: impl Into<ui::BuiltNode>, key: &str, accessible: &str, args: Vec<(&'static str, ui::UiValue)>) -> UiAssemblyResult<ui::BuiltNode> {
    bound(form, builder.into(), key, accessible, ui::Trigger::Change, "setTryValue", args)
}

pub fn button(form: &Form<'_>, key: &str, text: &str, icon: &str, command: &str, args: Vec<(&'static str, ui::UiValue)>) -> UiAssemblyResult<ui::BuiltNode> {
    bound(form, ui::button(label(text)?).icon(ui_text(icon)?).into(), key, text, ui::Trigger::Activate, command, args)
}

fn key_args(question: &FormQuestion) -> UiAssemblyResult<(&'static str, ui::UiValue)> {
    Ok(("key", value_text(&question.id)?))
}

/// 🧱️ The control alone, or stacked with what belongs under it.
fn with(key: &str, control: ui::BuiltNode, extras: Vec<ui::BuiltNode>) -> UiAssemblyResult<ui::BuiltNode> {
    if extras.is_empty() { return Ok(control); }
    let mut children = vec![control];
    children.extend(extras);
    stack(key, ui::Axis::Vertical, children)
}

fn say(form: &Form<'_>, english: &'static str, german: &'static str) -> &'static str {
    if form.german { german } else { english }
}

fn shown_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => semio_framework_pack_json::to_string(other),
    }
}
//#endregion 🔖️Nodes

//#region 🔖️Choices
struct Choice<'a> {
    index: usize,
    value: &'a str,
    label: &'a str,
    src: Option<&'a str>,
}

/// 🔎️ Caps the choices shown and retains the selected single choice while searching.
fn choices<'a>(question: &'a FormQuestion, order: Option<u32>, selected: &dyn Fn(&str) -> bool, filter: &str, read_only_offset: Option<usize>, range: std::ops::Range<usize>, size: usize) -> Vec<Choice<'a>> {
    let all = question.options.as_deref().unwrap_or(&[]);
    let choice = |(index, option): (usize, &'a crate::FormQuestionOption)| Choice { index, value: &option.value, label: &option.label, src: option.src.as_deref() };
    let ordered: Vec<(usize, &'a crate::FormQuestionOption)> = match order {
        Some(seed) => super::shuffle::order(seed, &question.id, all.len()).into_iter().map(|index| (index, &all[index])).collect(),
        None => all.iter().enumerate().collect(),
    };
    if all.len() <= size { return ordered.into_iter().map(choice).collect(); }
    if let Some(offset) = read_only_offset { return ordered.into_iter().skip(offset).take(size).map(choice).collect(); }
    let needle = filter.to_lowercase();
    let mut shown: Vec<Choice<'a>> = ordered.into_iter().filter(|(_, option)| needle.is_empty() || option.label.to_lowercase().contains(&needle)).skip(range.start).take(range.len()).map(choice).collect();
    if question.kind == "single" {
        if let Some(option) = all.iter().enumerate().find(|(_, option)| selected(&option.value) && !shown.iter().any(|item| item.value == option.value)) { shown.insert(0, choice(option)); }
    }
    shown
}

fn search(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>, shown: usize, matching: usize, size: usize) -> UiAssemblyResult<Vec<ui::BuiltNode>> {
    let total = question.options.as_ref().map_or(0, Vec::len);
    if total <= size { return Ok(Vec::new()); }
    let id = format!("{}.{}", form.prefix, question.id);
    if form.bind.is_none() {
        return Ok(vec![text_node(&format!("{id}.shown"), &format!("{}–{} / {total}", answer.offset + 1, answer.offset + shown), false)?]);
    }
    let input = ui::input(ui::InputKind::Text).value(ui_text(answer.filter)?).placeholder(label(say(form, "Search choices", "Auswahl durchsuchen"))?);
    let note = if form.german { format!("{matching} von {total} Auswahlmöglichkeiten stimmen überein.") } else { format!("{matching} of {total} choices match.") };
    Ok(vec![
        change(form, input, &format!("{id}.filter"), say(form, "Search choices", "Auswahl durchsuchen"), vec![("key", value_text(&question.id)?), ("facet", value_text("filter")?)])?,
        text_node(&format!("{id}.shown"), &note, false)?,
    ])
}

fn image_source_is_uri(source: &str) -> bool {
    source.starts_with("data:") || source.starts_with("http") || source.starts_with('/') || source.ends_with(".svg")
}

fn image_source(source: &str) -> std::borrow::Cow<'_, str> {
    if image_source_is_uri(source) { source.into() } else { format!("data:image/png;base64,{source}").into() }
}

fn picture(form: &Form<'_>, key: &str, source: &str, alt: &str) -> UiAssemblyResult<ui::BuiltNode> {
    if source.trim().is_empty() { return text_node(key, alt, false); }
    let source = image_source(source);
    let inline_nodes = semio_plugin::WindowResourceRequests::image_page_nodes();
    if image_display_cost(&source, form.resources.is_some()).is_none() {
        let notice = say(form, "Image is too large to display.", "Das Bild ist zu groß für die Anzeige.");
        return text_node(key, &format!("{notice} {alt}"), false);
    }
    match &form.resources {
        Some(resources) => resources.image_up_to(key, &source, label(alt)?, inline_nodes),
        None => semio_plugin::image_with_source(key, &source, label(alt)?),
    }
}

/// 🪪️ A short semantic key or a disjoint bounded reference for a long option.
pub(crate) fn option_key(id: &str, value: &str, reference: &str) -> String {
    if value != OTHER && !value.starts_with("ref-") && id.len().saturating_add(value.len()).saturating_add(32) <= TEXT_BYTES { value.to_string() } else { format!("ref-{reference}") }
}

/// 🔘️ Single and multiple choice in their four appearances.
fn choice_control(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>, order: Option<u32>) -> UiAssemblyResult<ui::BuiltNode> {
    let multi = question.kind == "multi";
    let id = format!("{}.{}", form.prefix, question.id);
    let items = answer.value.as_array().map(Vec::as_slice).unwrap_or(&[]);
    let chosen_other = if multi { items.iter().find(|item| is_other(item)) } else { Some(answer.value).filter(|value| is_other(value)) };
    let selected = |value: &str| if multi { items.iter().any(|item| item.as_str() == Some(value)) } else { answer.value.as_str() == Some(value) };
    let read_only_offset = form.bind.is_none().then_some(answer.offset);
    let total = question.options.as_ref().map_or(0, Vec::len);
    let maximum = choice_page_size_for(question, form.resources.is_some(), form.bind.is_some());
    let matching = if total > maximum && form.bind.is_some() {
        let needle = answer.filter.to_lowercase();
        if needle.is_empty() { total } else { question.options.iter().flatten().filter(|option| option.label.to_lowercase().contains(&needle)).count() }
    } else { total };
    let size = if total > SHOWN_CHOICES { maximum.min(SHOWN_ROWS) } else { maximum };
    let (range, pager) = if total > maximum && form.bind.is_some() { window_sized(form, question, matching, answer.offset, false, size, size)? } else { (0..matching, None) };
    let shown = choices(question, order, &selected, answer.filter, read_only_offset, range, maximum);
    let appearance = question.appearance.as_deref().unwrap_or(if multi { "list" } else { "menu" });
    let other_label = say(form, "Other", "Sonstiges");
    let allow_other = question.allow_other == Some(true) && read_only_offset.is_none_or(|offset| offset + maximum >= question.options.as_ref().map_or(0, Vec::len));
    let mut children = search(form, question, answer, shown.len(), matching, maximum)?;
    children.extend(pager);
    let toggle = |key: &str, reference: &str, text: &str, on: bool| -> UiAssemblyResult<ui::BuiltNode> {
        let mut builder = ui::toggle(on).icon(ui_text(if multi { "check" } else { "circle-dot" })?).text(label(text)?);
        if appearance == "list" { builder = builder.appearance(ui::ToggleAppearance::Checkbox); }
        let args = vec![key_args(question)?, ("optionValue", value_text(reference)?), ("operation", value_text(if multi { "toggleRef" } else { "chooseRef" })?)];
        change(form, builder, &format!("{id}.{key}.toggle"), text, args)
    };
    if !multi && (appearance == "menu" || appearance == "buttons") {
        let current = if chosen_other.is_some() { OTHER.to_string() } else {
            question.options.iter().flatten().enumerate().find(|(_, option)| selected(&option.value)).map(|(index, option)| option_reference(index, &option.value)).unwrap_or_default()
        };
        let mut select = ui::select(ui_text(&current)?);
        if appearance == "buttons" { select = select.appearance(ui::SelectAppearance::Segmented); } else { select = select.placeholder(label(say(form, "Choose…", "Auswählen…"))?); }
        for choice in &shown {
            select = admit(select.try_item(ui_text(&option_reference(choice.index, choice.value))?, label(choice.label)?))?;
        }
        if allow_other { select = admit(select.try_item(ui_text(OTHER)?, label(other_label)?))?; }
        children.push(change(form, select, &format!("{id}.select"), &question.label, vec![key_args(question)?, ("operation", value_text("selectRef")?)])?);
    } else {
        let mut toggles = Vec::new();
        for choice in &shown {
            let reference = option_reference(choice.index, choice.value);
            let key = option_key(&id, choice.value, &reference);
            let control = toggle(&key, &reference, choice.label, selected(choice.value))?;
            if appearance == "images" {
                let mut tile = Vec::new();
                if let Some(source) = choice.src { tile.push(picture(form, &format!("{id}.{key}.image"), source, choice.label)?); }
                tile.push(control);
                toggles.push(stack(&format!("{id}.{key}.tile"), ui::Axis::Vertical, tile)?);
            } else {
                toggles.push(control);
            }
        }
        if allow_other { toggles.push(toggle(OTHER, OTHER, other_label, chosen_other.is_some())?); }
        children.push(stack(&format!("{id}.choices"), if appearance == "list" { ui::Axis::Vertical } else { ui::Axis::Horizontal }, toggles)?);
    }
    if let Some(other) = chosen_other {
        let typed = other.as_object().and_then(|object| object.get("other")).and_then(Value::as_str).unwrap_or("");
        children.push(text_field(form, &format!("{id}.other"), other_label, ui::InputKind::Text, typed, Some(say(form, "Please specify", "Bitte angeben")), crate::schema::validation::FORMS_TEXT_MAX_LENGTH, vec![key_args(question)?, ("operation", value_text("other")?)])?);
    }
    if form.bind.is_some() && !multi && !answer.value.is_null() && question.required != Some(true) { children.push(clear(form, question)?); }
    if children.len() == 1 { return Ok(children.remove(0)); }
    stack(&format!("{id}.control"), ui::Axis::Vertical, children)
}
//#endregion 🔖️Choices

//#region 🔖️Controls
fn clear(form: &Form<'_>, question: &FormQuestion) -> UiAssemblyResult<ui::BuiltNode> {
    button(form, &format!("{}.{}.clear", form.prefix, question.id), say(form, "Clear answer", "Antwort löschen"), "x", "setTryValue", vec![key_args(question)?, ("operation", value_text("clear")?)])
}

fn segmented(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>, items: Vec<(String, String)>) -> UiAssemblyResult<ui::BuiltNode> {
    let id = format!("{}.{}", form.prefix, question.id);
    let mut select = ui::select(ui_text(&shown_text(answer.value))?).appearance(ui::SelectAppearance::Segmented);
    for (value, text) in items {
        select = admit(select.try_item(ui_text(&value)?, label(&text)?))?;
    }
    let control = change(form, select, &format!("{id}.select"), &question.label, vec![key_args(question)?])?;
    let extras = if form.bind.is_some() && !answer.value.is_null() && question.required != Some(true) { vec![clear(form, question)?] } else { Vec::new() };
    with(&format!("{id}.control"), control, extras)
}

fn scale_bounds(question: &FormQuestion) -> (i64, i64) {
    let minimum = question.min.unwrap_or(crate::schema::validation::FORMS_SCALE_DEFAULT_MIN).round() as i64;
    (minimum, (question.max.unwrap_or(crate::schema::validation::FORMS_SCALE_DEFAULT_MAX).round() as i64).max(minimum))
}

fn input_kind(kind: &str) -> ui::InputKind {
    match kind {
        "longText" => ui::InputKind::LongText,
        "number" => ui::InputKind::Number,
        "date" => ui::InputKind::Date,
        "color" => ui::InputKind::Color,
        "file" => ui::InputKind::File,
        "email" => ui::InputKind::Email,
        "url" => ui::InputKind::Url,
        "phone" => ui::InputKind::Tel,
        "time" => ui::InputKind::Time,
        "dateTime" => ui::InputKind::DateTime,
        _ => ui::InputKind::Text,
    }
}

fn typed_input(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>) -> UiAssemblyResult<ui::BuiltNode> {
    let key = format!("{}.{}.input", form.prefix, question.id);
    if matches!(question.kind.as_str(), "text" | "longText" | "email" | "url" | "phone") {
        let limit = crate::schema::validation::FORMS_TEXT_MAX_LENGTH;
        let limit = question.rules.as_ref().and_then(|rules| rules.max_length).map_or(limit, |maximum| maximum.min(limit));
        return text_field(form, &key, &question.label, input_kind(&question.kind), &shown_text(answer.value), question.placeholder.as_deref(), limit, vec![key_args(question)?]);
    }
    let mut input = ui::input(input_kind(&question.kind)).value(ui_text(&shown_text(answer.value))?);
    if question.kind == "number" { input = input.commit(ui_text(ui::UI_NUMBER_TEXT_COMMIT)?); }
    if let Some(placeholder) = &question.placeholder { input = input.placeholder(label(placeholder)?); }
    if let Some(minimum) = question.min { input = input.min(minimum); }
    if let Some(maximum) = question.max { input = input.max(maximum); }
    if let Some(step) = question.step { input = input.step(step); }
    change(form, input, &key, &question.label, vec![key_args(question)?])
}

/// ⌨️ A native text field or text area: it commits when left or confirmed, and carries text longer than one UI value in a paged body.
#[allow(clippy::too_many_arguments)]
fn text_field(form: &Form<'_>, key: &str, accessible: &str, kind: ui::InputKind, value: &str, placeholder: Option<&str>, limit: u32, args: Vec<(&'static str, ui::UiValue)>) -> UiAssemblyResult<ui::BuiltNode> {
    let inline = ui::UiText::try_from_str(value);
    let body = inline.is_none().then(|| semio_plugin::input_value_body_key(value));
    let authored = match &body { Some(body) => ui_text(body)?, None => inline.unwrap_or_default() };
    let mut input = ui::input(kind).value(authored).max_length(limit).commit(ui_text(if body.is_some() { "blurRetainedBody" } else { "blurRetained" })?);
    if let Some(placeholder) = placeholder { input = input.placeholder(label(placeholder)?); }
    let node = bound(form, input.into(), key, accessible, ui::Trigger::Commit, "setTryValue", args)?;
    match body {
        Some(body) => admit(node.try_with_children([semio_plugin::paged_text_carrier(&body, value)?])),
        None => Ok(node),
    }
}

fn file_bytes() -> u32 {
    super::MAX_FILE_BYTES.min(ui::UI_INPUT_FILE_MAX_BYTES)
}

fn file_control(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>) -> UiAssemblyResult<ui::BuiltNode> {
    let id = format!("{}.{}", form.prefix, question.id);
    let name = answer.value.as_object().and_then(|file| file.get("name")).and_then(Value::as_str).unwrap_or("");
    let mut input = ui::input(ui::InputKind::File).value(ui_text(name)?).max_bytes(file_bytes());
    if let Some(accept) = &question.accept { input = input.accept(ui_text(accept)?); }
    change(form, input, &format!("{id}.input"), &question.label, vec![key_args(question)?])
}

/// 🪟️ The visible slice of a long list and the buttons that move it.
fn window(form: &Form<'_>, question: &FormQuestion, total: usize, offset: usize, columns: bool) -> UiAssemblyResult<(std::ops::Range<usize>, Option<ui::BuiltNode>)> {
    let limit = if columns { SHOWN_CHOICES } else { SHOWN_ROWS };
    let size = if columns { MATRIX_COLUMN_PAGE } else { SHOWN_ROWS };
    window_sized(form, question, total, offset, columns, limit, size)
}

fn window_sized(form: &Form<'_>, question: &FormQuestion, total: usize, offset: usize, columns: bool, limit: usize, size: usize) -> UiAssemblyResult<(std::ops::Range<usize>, Option<ui::BuiltNode>)> {
    if total <= limit { return Ok((0..total, None)); }
    let start = (offset.min(total - 1) / size) * size;
    let end = (start + size).min(total);
    let id = format!("{}.{}{}", form.prefix, question.id, if columns { ".columns" } else { "" });
    let facet = if columns { "columnOffset" } else { "offset" };
    let step = |name: &str, text: &str, to: usize| -> UiAssemblyResult<ui::BuiltNode> { button(form, &format!("{id}.{name}"), text, "list", "setTryValue", vec![("key", value_text(&question.id)?), ("facet", value_text(facet)?), ("operation", value_text("offset")?), ("optionValue", value_text(&to.to_string())?)]) };
    let (heading, previous, next) = if columns {
        (say(form, "Columns ", "Spalten "), say(form, "Previous columns", "Vorherige Spalten"), say(form, "Next columns", "Nächste Spalten"))
    } else {
        ("", say(form, "Show earlier", "Vorherige anzeigen"), say(form, "Show more", "Weitere anzeigen"))
    };
    let mut children = vec![text_node(&format!("{id}.range"), &format!("{heading}{}–{} / {total}", start + 1, end), false)?];
    if form.bind.is_some() && start > 0 { children.push(step("earlier", previous, start - size)?); }
    if form.bind.is_some() && end < total { children.push(step("later", next, end)?); }
    let axis = if columns { ui::Axis::Vertical } else { ui::Axis::Horizontal };
    Ok((start..end, Some(stack(&format!("{id}.window"), axis, children)?)))
}

fn ranking_control(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>) -> UiAssemblyResult<ui::BuiltNode> {
    let id = format!("{}.{}", form.prefix, question.id);
    let options = question.options.as_deref().unwrap_or(&[]);
    let ranked = answer.value.as_array().filter(|items| items.len() == options.len());
    let order: Vec<(usize, &crate::FormQuestionOption)> = match ranked {
        Some(items) => items.iter().filter_map(|item| options.iter().enumerate().find(|(_, option)| item.as_str() == Some(option.value.as_str()))).collect(),
        None => options.iter().enumerate().collect(),
    };
    let (range, pager) = window(form, question, order.len(), answer.offset, false)?;
    let mut children = Vec::new();
    if form.bind.is_some() && ranked.is_none() { children.push(text_node(&format!("{id}.unranked"), say(form, "Not ranked yet. Move an item to rank.", "Noch nicht geordnet. Verschieben Sie einen Eintrag."), false)?); }
    for index in range {
        let (original, option) = order[index];
        let reference = option_reference(original, &option.value);
        let key = option_key(&id, &option.value, &reference);
        let row = format!("{id}.{key}");
        let move_button = |name: &str, operation: &str, text: String, icon: &str| -> UiAssemblyResult<ui::BuiltNode> { button(form, &format!("{row}.{name}"), &text, icon, "setTryValue", vec![key_args(question)?, ("operation", value_text(operation)?), ("optionValue", value_text(&reference)?)]) };
        let up = if form.german { format!("{} nach oben", option.label) } else { format!("Move {} up", option.label) };
        let down = if form.german { format!("{} nach unten", option.label) } else { format!("Move {} down", option.label) };
        children.push(stack(&row, ui::Axis::Horizontal, vec![text_node(&format!("{row}.label"), &format!("{}. {}", index + 1, option.label), false)?, move_button("up", "rankUpRef", up, "arrow-up")?, move_button("down", "rankDownRef", down, "arrow-down")?])?);
    }
    children.extend(pager);
    if form.bind.is_some() && ranked.is_none() {
        if let Some((original, first)) = order.first() {
            children.push(button(form, &format!("{id}.keep"), say(form, "Keep this order", "Diese Reihenfolge übernehmen"), "check", "setTryValue", vec![key_args(question)?, ("operation", value_text("rankUpRef")?), ("optionValue", value_text(&option_reference(*original, &first.value))?)])?);
        }
    }
    stack(&format!("{id}.control"), ui::Axis::Vertical, children)
}

fn matrix_control(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>) -> UiAssemblyResult<ui::BuiltNode> {
    let id = format!("{}.{}", form.prefix, question.id);
    let rows = question.rows.as_deref().unwrap_or(&[]);
    let columns = question.options.as_deref().unwrap_or(&[]);
    let (range, pager) = window(form, question, rows.len(), answer.offset, false)?;
    let (column_range, column_pager) = window(form, question, columns.len(), answer.column_offset, true)?;
    let shown = &columns[column_range.clone()];
    let mut children: Vec<_> = column_pager.into_iter().collect();
    for (row_index, row) in rows.iter().enumerate().skip(range.start).take(range.len()) {
        let row_ref = option_reference(row_index, &row.value);
        let row_key = option_key(&id, &row.value, &row_ref);
        let row_id = format!("{id}.{row_key}");
        let chosen = answer.value.as_object().and_then(|cells| cells.get(row.value.as_str())).and_then(Value::as_str);
        let current = chosen.and_then(|value| columns.iter().enumerate().find(|(_, column)| column.value == value)).map(|(index, column)| option_reference(index, &column.value)).unwrap_or_default();
        let mut select = ui::select(ui_text(&current)?);
        if columns.len() <= 7 { select = select.appearance(ui::SelectAppearance::Segmented); }
        let retained = chosen.filter(|value| !shown.iter().any(|column| column.value == *value)).and_then(|value| columns.iter().enumerate().find(|(_, column)| column.value == value));
        for (index, column) in shown.iter().enumerate().map(|(index, column)| (column_range.start + index, column)).chain(retained) {
            select = admit(select.try_item(ui_text(&option_reference(index, &column.value))?, label(&column.label)?))?;
        }
        let control = change(form, select, &format!("{row_id}.select"), &row.label, vec![key_args(question)?, ("paramKey", value_text(&row_ref)?), ("operation", value_text("matrixRef")?)])?;
        let field = admit(ui::field(label(&row.label)?).try_id(row_id.as_str()))?;
        let field = admit(admit(field.try_child(control))?.try_build())?;
        if form.bind.is_some() && chosen.is_some() && question.required != Some(true) {
            let label = if form.german { format!("Antwort für {} löschen", row.label) } else { format!("Clear answer for {}", row.label) };
            let clear = button(form, &format!("{row_id}.clear"), &label, "x", "setTryValue", vec![key_args(question)?, ("paramKey", value_text(&row_ref)?), ("operation", value_text("clearRowRef")?)])?;
            children.push(with(&format!("{row_id}.controls"), field, vec![clear])?);
        } else {
            children.push(field);
        }
    }
    children.extend(pager);
    stack(&format!("{id}.control"), ui::Axis::Vertical, children)
}

fn slider_control(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>, minimum: f64, maximum: f64) -> UiAssemblyResult<ui::BuiltNode> {
    let id = format!("{}.{}", form.prefix, question.id);
    let mut slider = ui::slider(answer.value.as_f64().unwrap_or(minimum)).min(minimum).max(maximum).step(question.step.unwrap_or(1.0));
    if let Some(unit) = &question.unit { slider = slider.unit(ui_text(unit)?); }
    let control = change(form, slider, &format!("{id}.slider"), &question.label, vec![key_args(question)?])?;
    let extras = if form.bind.is_some() && !answer.value.is_null() && question.required != Some(true) { vec![clear(form, question)?] } else { Vec::new() };
    with(&format!("{id}.control"), control, extras)
}

/// ✍️ The ink signature control: editable where answers are bound, else its read-only preview.
fn signature_control(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>) -> UiAssemblyResult<ui::BuiltNode> {
    let number = |value: Option<&Value>| value.and_then(Value::as_f64).map_or(0, |number| number as u32);
    let value = answer.value.as_object().and_then(|signature| {
        let strokes = signature.get("strokes")?.as_array()?.iter().filter_map(Value::as_array).map(|stroke| stroke.iter().map(|point| number(Some(point))).collect()).collect();
        Some(semio_plugin::InkSignatureValue { width: number(signature.get("width")), height: number(signature.get("height")), strokes })
    });
    let commit = form.text_route.filter(|_| form.bind.is_some()).map(|route| semio_plugin::InkSignatureCommit {
        controller_id: route.controller_id.to_string(),
        action: "setTryValue".to_string(),
        argument: "valueJsonChunks".to_string(),
        arguments: vec![("key".to_string(), question.id.clone()), ("windowId".to_string(), route.window_id.to_string()), ("windowKindId".to_string(), route.window_kind_id.to_string())],
    });
    let scene = semio_plugin::InkCanvasScene::signature(&semio_plugin::InkSignature { label: clipped(&question.label), locale: say(form, "en", "de").to_string(), disabled: form.bind.is_none(), value, commit });
    semio_plugin::scene_surface(&format!("{}.{}.control", form.prefix, question.id), ui::SurfaceKind::InkCanvas, &scene, &clipped(&question.label), None)
}

fn vector_control(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>) -> UiAssemblyResult<ui::BuiltNode> {
    let mut children = Vec::new();
    for (index, field) in question.fields.iter().flatten().enumerate() {
        let value = answer.value.as_array().and_then(|array| array.get(index)).and_then(Value::as_f64).unwrap_or(field.value.unwrap_or(0.0));
        let name = field.label.as_deref().unwrap_or(&field.key);
        let id = format!("{}.{}.{}", form.prefix, question.id, field.key);
        let args = || -> UiAssemblyResult<Vec<(&'static str, ui::UiValue)>> { Ok(vec![key_args(question)?, ("vectorIndex", ui::UiValue::Number(index as f64))]) };
        let stepper = admit(ui::BuiltNode::try_new(&format!("{id}.stepper"), ui::Component::NumberStepper(ui::NumberStepperProps { value, step: question.step.unwrap_or(0.1), uniform: true, min: question.min, max: question.max, ..Default::default() })))?;
        let mut node = change(form, stepper, &format!("{id}.stepper"), name, args()?)?;
        if let Some(bind) = form.bind {
            let (action, args) = bind("setTryValue", args()?)?;
            admit(node.bindings.try_push(ui::ActionBinding { trigger: ui::Trigger::Delta, action, args, capability: None }))?;
        }
        let wrapper = admit(ui::field(label(name)?).try_id(id))?;
        children.push(admit(admit(wrapper.try_child(node))?.try_build())?);
    }
    stack(&format!("{}.{}.control", form.prefix, question.id), ui::Axis::Horizontal, children)
}
//#endregion 🔖️Controls

//#region 🔖️Question
fn image_carrier_cost(source: &str) -> usize {
    if source.trim().is_empty() { return 0; }
    if image_source_is_uri(source) {
        return if ui::UiText::try_from_str(source).is_some() { 0 } else { semio_plugin::paged_text_carrier_nodes(source) };
    }
    let source = image_source(source);
    if ui::UiText::try_from_str(&source).is_some() { 0 } else { semio_plugin::paged_text_carrier_nodes(&source) }
}

fn image_display_cost(source: &str, resources: bool) -> Option<usize> {
    if source.trim().is_empty() { return Some(0); }
    let source = image_source(source);
    let cost = if resources {
        semio_plugin::WindowResourceRequests::image_body_nodes_up_to(&source, semio_plugin::WindowResourceRequests::image_page_nodes())
    } else { image_carrier_cost(&source) };
    (cost <= MAX_IMAGE_CARRIER_NODES).then_some(cost)
}

fn image_choice_costs(question: &FormQuestion, resources: bool) -> [usize; SHOWN_CHOICES + 1] {
    let mut largest = [0usize; SHOWN_CHOICES + 1];
    if question.appearance.as_deref() == Some("images") {
        for source in question.options.iter().flatten().filter_map(|option| option.src.as_deref()) {
            let cost = if resources { image_display_cost(source, true).unwrap_or(0) } else { image_carrier_cost(source) };
            if cost > largest[0] { largest[0] = cost; largest.sort_unstable(); }
        }
    }
    largest
}

fn choice_size_with_costs(question: &FormQuestion, largest: &[usize; SHOWN_CHOICES + 1], budget: usize) -> usize {
    let maximum = largest[SHOWN_CHOICES];
    if maximum == 0 && question.appearance.as_deref() != Some("images") { return SHOWN_CHOICES; }
    let total = question.options.as_ref().map_or(0, Vec::len);
    if total <= SHOWN_CHOICES && 7 + (total + 1) * 3 + largest.iter().rev().take(total).sum::<usize>() <= budget { return SHOWN_CHOICES; }
    let single = question.kind == "single";
    let mut used = 14 + if single { 3 + maximum } else { 0 };
    let mut size = 0;
    for cost in largest.iter().rev().skip(usize::from(single)).take(SHOWN_CHOICES) {
        used = used.saturating_add(3 + *cost);
        if used > budget { break; }
        size += 1;
    }
    size.max(1)
}

/// 🖼️ Maximum choice page that fits the Try question budget, including an off-page single selection.
pub fn choice_page_size(question: &FormQuestion) -> usize {
    let largest = image_choice_costs(question, false);
    if largest[SHOWN_CHOICES] == 0 { SHOWN_CHOICES } else { choice_size_with_costs(question, &largest, CHOICE_PAGE_NODES) }
}

/// 🖼️ A choice page sized within the mode-independent question allocation.
pub fn choice_page_size_for(question: &FormQuestion, resources: bool, interactive: bool) -> usize {
    if !resources { return choice_page_size(question); }
    let budget = choice_node_cost(question, interactive).min(CHOICE_PAGE_NODES);
    choice_size_with_costs(question, &image_choice_costs(question, true), budget)
}

fn choice_node_cost(question: &FormQuestion, try_pager: bool) -> usize {
    let options = question.options.as_ref().map_or(0, Vec::len);
    let largest = image_choice_costs(question, false);
    let size = if largest[SHOWN_CHOICES] == 0 { SHOWN_CHOICES } else { choice_size_with_costs(question, &largest, CHOICE_PAGE_NODES) };
    let shown = options.min(size) + 1;
    let per = match question.appearance.as_deref() { Some("images") => 3, None | Some("menu") if question.kind == "single" => 0, Some("buttons") if question.kind == "single" => 0, _ => 1 };
    let image_cost: usize = largest.iter().rev().take(size + usize::from(question.kind == "single")).sum();
    7 + shown * per + image_cost + usize::from(try_pager && options > size) * 4
}

/// 📏️ An upper bound of the UI nodes one question occupies, so that a page never exceeds one document.
pub fn node_cost(question: &FormQuestion) -> usize {
    let options = question.options.as_ref().map_or(0, Vec::len);
    let rows = question.rows.as_ref().map_or(0, Vec::len);
    match question.kind.as_str() {
        "note" => question.text.as_deref().map_or(1, |text| text.len() / TEXT_BYTES + 1),
        "image" => 1 + question.src.as_deref().map_or(0, image_carrier_cost),
        "single" | "multi" => choice_node_cost(question, false),
        "ranking" => 7 + options.min(SHOWN_ROWS) * 4,
        "matrix" => 6 + usize::from(options > SHOWN_CHOICES) * 4 + rows.min(SHOWN_ROWS) * if question.required == Some(true) { 2 } else { 4 },
        "vector" => 2 + question.fields.as_ref().map_or(0, Vec::len) * 2,
        "longText" => 4,
        "calculated" => 2,
        "file" => 6,
        "scale" => 5,
        "slider" | "boolean" | "rating" | "signature" => 5,
        "text" | "number" | "date" | "color" | "email" | "url" | "phone" | "time" | "dateTime" => 2,
        _ => 8,
    }
}

/// 🧮️ The Try control cost includes its choice paging toolbar.
pub fn try_node_cost(question: &FormQuestion) -> usize {
    if matches!(question.kind.as_str(), "single" | "multi") { choice_node_cost(question, true) } else { node_cost(question) }
}

/// 🧮️ A computed value as people read it; a dash while its inputs are missing.
pub fn calculated_text(value: &Value, unit: Option<&str>) -> String {
    let text = match value {
        Value::String(text) => text.clone(),
        other => other.as_f64().map(crate::playbook::playbook_number_text).unwrap_or_default(),
    };
    match unit.filter(|unit| !unit.is_empty()) {
        _ if text.is_empty() => "—".to_string(),
        Some(unit) => format!("{text} {unit}"),
        None => text,
    }
}

/// 🧩️ The extension kinds the contributions of this host offer.
pub fn offered_kinds(contributions: &[ProgramContributionEntry]) -> Vec<String> {
    crate::question_extensions::question_kind_registry(contributions).kinds.into_iter().map(|row| row.contribution.question_kind).collect()
}

/// 🚫️ What a respondent reads in place of a question this host cannot ask.
pub fn skipped_text(german: bool) -> &'static str {
    if german { "Diese Frage kann hier nicht beantwortet werden und wird übersprungen." } else { "This question cannot be answered here and is skipped." }
}

pub fn render_question(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>) -> UiAssemblyResult<ui::BuiltNode> {
    render_question_ordered(form, question, answer, None)
}

/// 🎲️ [`render_question`] with the choices in the order `shuffle` seeds; answers keep naming options by value and authored index.
pub fn render_question_ordered(form: &Form<'_>, question: &FormQuestion, answer: &Answer<'_>, shuffle: Option<u32>) -> UiAssemblyResult<ui::BuiltNode> {
    let id = format!("{}.{}", form.prefix, question.id);
    if form.bind.is_some() && !matches!(question.kind.as_str(), "note" | "image" | "calculated") && (question.id.len() > TEXT_BYTES || ui::UiText::try_from_str(&question.id).is_none()) {
        let tag = question.id.bytes().fold(0xcbf29ce484222325u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3));
        let key = format!("{}.invalid-{tag:x}", form.prefix);
        return stack(&key, ui::Axis::Vertical, vec![text_node(&format!("{key}.label"), &question.label, true)?, text_node(&format!("{key}.message"), say(form, "This question cannot be answered because its identifier is too long.", "Diese Frage kann nicht beantwortet werden, weil ihre Kennung zu lang ist."), false)?]);
    }
    if !crate::schema::validation::is_askable(&question.kind, &offered_kinds(form.contributions)) {
        let skipped = vec![text_node(&format!("{id}.label"), &question.label, true)?, text_node(&format!("{id}.skipped"), skipped_text(form.german), false)?];
        return stack(&id, ui::Axis::Vertical, skipped);
    }
    let control = match question.kind.as_str() {
        "note" => return stack(&format!("{id}.note"), ui::Axis::Vertical, paragraphs(&format!("{id}.note"), question.text.as_deref().unwrap_or(&question.label))?),
        "image" => return match question.src.as_deref().filter(|source| !source.is_empty()) {
            Some(source) => picture(form, &format!("{id}.image"), source, question.alt.as_deref().unwrap_or(&question.label)),
            None => text_node(&format!("{id}.empty"), &format!("{}: {}", question.alt.as_deref().unwrap_or(&question.label), say(form, "No image chosen.", "Kein Bild ausgewählt.")), false),
        },
        "longText" | "text" | "number" | "date" | "color" | "email" | "url" | "phone" | "time" | "dateTime" => typed_input(form, question, answer)?,
        "file" => file_control(form, question, answer)?,
        "calculated" => text_node(&format!("{id}.value"), &calculated_text(answer.value, question.unit.as_deref()), false)?,
        "single" | "multi" => choice_control(form, question, answer, shuffle)?,
        "boolean" => segmented(form, question, answer, vec![("true".into(), say(form, "Yes", "Ja").into()), ("false".into(), say(form, "No", "Nein").into())])?,
        "rating" => {
            let symbol = match question.appearance.as_deref() { Some("number") => "", Some("heart") => " ♥", _ => " ★" };
            segmented(form, question, answer, (1..=crate::schema::validation::rating_maximum(question)).map(|value| (value.to_string(), format!("{value}{symbol}"))).collect())?
        }
        "scale" => {
            let (minimum, maximum) = scale_bounds(question);
            let control = if maximum - minimum < SHOWN_CHOICES as i64 { segmented(form, question, answer, (minimum..=maximum).map(|value| (value.to_string(), value.to_string())).collect())? } else { slider_control(form, question, answer, minimum as f64, maximum as f64)? };
            let options = question.options.as_deref().unwrap_or(&[]);
            match (options.first(), options.last()) {
                (Some(low), Some(high)) => stack(&format!("{id}.scale"), ui::Axis::Vertical, vec![text_node(&format!("{id}.ends"), &format!("{minimum}: {} · {maximum}: {}", low.label, high.label), false)?, control])?,
                _ => control,
            }
        }
        "slider" => slider_control(form, question, answer, question.min.unwrap_or(0.0), question.max.unwrap_or(100.0))?,
        "ranking" => ranking_control(form, question, answer)?,
        "matrix" => matrix_control(form, question, answer)?,
        "signature" => signature_control(form, question, answer)?,
        "vector" => vector_control(form, question, answer)?,
        kind if crate::playbook::is_extension_block_kind(kind) => {
            let mut values = semio_framework_pack_json::Object::new();
            if !answer.value.is_null() { values.insert(question.id.clone(), answer.value.clone()); }
            render_extension_question(question, &values, form.contributions, form.controller_id, form.extension, form.bind.is_some(), say(form, "Extension unavailable", "Erweiterung nicht verfügbar"))?
        }
        kind => return text_node(&format!("{id}.unsupported"), &format!("{}: {kind}", say(form, "Unsupported kind", "Nicht unterstützte Art")), false),
    };
    let mut field = admit(ui::field(label(&question.label)?).try_id(id))?.required(question.required == Some(true));
    let mut description = question.description.clone().unwrap_or_default();
    if question.kind == "file" {
        let kept = say(form, "The file is not kept when the page is reloaded.", "Die Datei bleibt beim Neuladen der Seite nicht erhalten.");
        description = if description.is_empty() { kept.to_string() } else { format!("{description} {kept}") };
    }
    if !description.is_empty() { field = field.description(ui_text(&description)?); }
    if let Some(error) = answer.error { field = field.error(ui_text(error)?); }
    admit(admit(field.try_child(control))?.try_build())
}
//#endregion 🔖️Question
