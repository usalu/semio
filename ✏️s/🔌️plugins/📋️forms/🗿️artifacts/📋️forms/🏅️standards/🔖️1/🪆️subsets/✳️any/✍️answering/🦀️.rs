//! ✍️ Answering a form: page flow, node paging, answer edits and visible-step validation, shared by the editor's Try window and the
//! viewer. The TypeScript twin `🟦️.ts` runs the same fixtures.

#[path = "🖼️render/🦀️.rs"]
pub mod render;

use crate::playbook::{effective_values, eval_playbook_expr, PlaybookEffectiveValues, PlaybookExpr, PlaybookValues};
use crate::schema::definition::FormsDefinition;
use crate::standards::v1::subsets::any::io::text::snapshot::value_to_dsl;
use crate::{FormQuestion, FormStep};
use semio_framework_pack_json::{Object, Value};

pub const OTHER: &str = "__other__";
pub const MAX_ANSWER_BYTES: usize = 900_000;
/// 📦️ All unfinished answers travel in one state publication, which the framework caps at one mebibyte.
pub const MAX_ANSWERS_BYTES: usize = 960_000;
/// 📎️ The largest file whose base64 text still fits that publication.
pub const MAX_FILE_BYTES: u32 = 524_288;
/// 📨️ One answer command: the largest answer plus its addressing arguments.
pub const ANSWER_WIRE_BYTES: usize = 1_048_576 + 65_536;

//#region 🔖️Flow
/// 🧷️ Where one respondent stands; the persisted window configuration carries these fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnswerState {
    pub current_step_index: u32,
    pub current_page: u32,
    pub started: bool,
    pub reviewing: bool,
    pub attempted: bool,
    pub pending: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Submitted,
    Sending,
    Closed,
    Limit,
    Empty,
    Welcome,
    Review,
    Step { index: usize, position: usize, total: usize },
}

pub fn shown(condition: Option<&PlaybookExpr>, values: &PlaybookValues) -> bool {
    condition.is_none_or(|expr| eval_playbook_expr(expr, values).as_bool().unwrap_or(false))
}

pub use crate::playbook::visible_blocks as visible_questions;

pub fn visible_steps(definition: &FormsDefinition, values: &PlaybookValues) -> Vec<usize> {
    definition.steps.iter().enumerate().filter(|(_, step)| shown(step.condition.as_ref(), values)).map(|(index, _)| index).collect()
}

pub fn phase(definition: &FormsDefinition, state: &AnswerState, values: &PlaybookValues, responses: usize, submitted: bool) -> Phase {
    if submitted { return Phase::Submitted; }
    let settings = definition.settings.as_ref();
    if settings.and_then(|settings| settings.closed) == Some(true) { return Phase::Closed; }
    if settings.and_then(|settings| settings.response_limit).is_some_and(|limit| responses >= limit as usize) { return Phase::Limit; }
    if state.pending { return Phase::Sending; }
    let steps = visible_steps(definition, values);
    let Some(last) = steps.last().copied() else { return Phase::Empty };
    if definition.welcome.is_some() && !state.started { return Phase::Welcome; }
    if state.reviewing && settings.and_then(|settings| settings.review) == Some(true) { return Phase::Review; }
    let current = state.current_step_index as usize;
    let index = steps.iter().copied().find(|index| *index >= current).unwrap_or(last);
    Phase::Step { index, position: steps.iter().position(|step| *step == index).map_or(1, |position| position + 1), total: steps.len() }
}

/// 📄️ Splits question node costs into pages of at most `budget` nodes; an oversized question gets its own page.
pub fn pages(costs: &[usize], budget: usize) -> Vec<(usize, usize)> {
    let (mut result, mut start, mut used) = (Vec::new(), 0, 0);
    for (index, cost) in costs.iter().enumerate() {
        if index > start && used + cost > budget {
            result.push((start, index));
            start = index;
            used = 0;
        }
        used += cost;
    }
    result.push((start, costs.len()));
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Next,
    Previous,
    Submit,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Navigation {
    Move(AnswerState),
    Commit,
}

/// 🧭️ Applies one navigation command. `failing(step)` returns, per page of that step, whether the page holds an invalid answer; it is
/// asked only for the steps the command has to check.
pub fn navigate(definition: &FormsDefinition, state: &AnswerState, values: &PlaybookValues, command: Command, target: Option<&str>, responses: usize, failing: &mut dyn FnMut(usize) -> Vec<bool>) -> Navigation {
    use Navigation::{Commit, Move};
    let here = phase(definition, state, values, responses, false);
    let steps = visible_steps(definition, values);
    let at = |index: usize, page: u32| AnswerState { current_step_index: index as u32, current_page: page, started: true, reviewing: false, attempted: false, pending: state.pending };
    let unchanged = || Move(state.clone());
    if command == Command::Submit {
        if !matches!(here, Phase::Step { .. } | Phase::Review) { return unchanged(); }
        for index in steps {
            if let Some(page) = failing(index).iter().position(|failed| *failed) {
                return Move(AnswerState { attempted: true, ..at(index, page as u32) });
            }
        }
        return Commit;
    }
    if let Some(id) = target {
        return match definition.steps.iter().position(|step| step.id == id) {
            Some(index) => Move(at(index, 0)),
            None => unchanged(),
        };
    }
    match (command, here) {
        (Command::Next, Phase::Welcome) => Move(AnswerState { started: true, ..state.clone() }),
        (Command::Next, Phase::Step { index, position, .. }) => {
            let failed = failing(index);
            let page = (state.current_page as usize).min(failed.len().saturating_sub(1));
            let keep = AnswerState { current_step_index: index as u32, current_page: page as u32, ..state.clone() };
            if failed.get(page).copied().unwrap_or(false) { return Move(AnswerState { attempted: true, ..keep }); }
            if page + 1 < failed.len() { return Move(AnswerState { current_page: page as u32 + 1, attempted: false, ..keep }); }
            if let Some(missed) = failed.iter().position(|failed| *failed) { return Move(AnswerState { current_page: missed as u32, attempted: true, ..keep }); }
            if let Some(following) = steps.get(position) { return Move(AnswerState { current_step_index: *following as u32, current_page: 0, attempted: false, ..keep }); }
            if definition.settings.as_ref().and_then(|settings| settings.review) == Some(true) { Move(AnswerState { current_page: 0, reviewing: true, attempted: false, ..keep }) } else { unchanged() }
        }
        (Command::Next, Phase::Review) => Move(AnswerState { current_page: state.current_page + 1, ..state.clone() }),
        (Command::Previous, Phase::Review) if state.current_page > 0 => Move(AnswerState { current_page: state.current_page - 1, ..state.clone() }),
        (Command::Previous, Phase::Review) => match steps.last() {
            Some(last) => Move(AnswerState { reviewing: false, current_step_index: *last as u32, current_page: failing(*last).len().saturating_sub(1) as u32, ..state.clone() }),
            None => unchanged(),
        },
        (Command::Previous, Phase::Step { index, position, .. }) => {
            let page = (state.current_page as usize).min(failing(index).len().saturating_sub(1));
            if page > 0 { return Move(AnswerState { current_step_index: index as u32, current_page: page as u32 - 1, attempted: false, ..state.clone() }); }
            if let Some(preceding) = position.checked_sub(2).and_then(|position| steps.get(position)) {
                return Move(AnswerState { current_step_index: *preceding as u32, current_page: failing(*preceding).len().saturating_sub(1) as u32, attempted: false, ..state.clone() });
            }
            if definition.welcome.is_some() { Move(AnswerState { started: false, attempted: false, ..state.clone() }) } else { unchanged() }
        }
        _ => unchanged(),
    }
}
//#endregion 🔖️Flow

//#region 🔖️Values
/// 🌱️ A question without an authored default starts unanswered.
pub fn initial_answer(question: &FormQuestion) -> Value {
    semio_framework_pack_json::from_dsl_value(&crate::schema::validation::initial_answer(question))
}

fn references<'a>(expr: &'a PlaybookExpr, names: &mut Vec<&'a str>) {
    let mut pending = vec![expr];
    while let Some(expr) = pending.pop() {
        match expr {
            PlaybookExpr::Const { .. } => {}
            PlaybookExpr::Var { name } => names.push(name.as_str()),
            PlaybookExpr::Eq { left, right } | PlaybookExpr::Greater { left, right } | PlaybookExpr::Less { left, right } | PlaybookExpr::Contains { left, right } => {
                pending.push(left);
                pending.push(right);
            }
            PlaybookExpr::And { items } | PlaybookExpr::Or { items } => pending.extend(items.iter()),
            PlaybookExpr::Truthy { expr } | PlaybookExpr::Not { expr } => pending.push(expr),
        }
    }
}

fn located<'a>(definition: &'a FormsDefinition, id: &str) -> Option<(&'a FormStep, &'a FormQuestion)> {
    definition.steps.iter().find_map(|step| step.blocks.iter().find(|question| question.id == id).map(|question| (step, question)))
}

pub fn question<'a>(definition: &'a FormsDefinition, id: &str) -> Option<&'a FormQuestion> {
    located(definition, id).map(|(_, question)| question)
}

/// 📎️ A file answer travels as base64 text and is validated and submitted as bytes.
fn typed_answer(question: Option<&FormQuestion>, value: &Value) -> semio_framework_value::DslValue {
    let mut typed = value_to_dsl(value);
    if question.is_some_and(|question| question.kind == "file") {
        if let semio_framework_value::DslValue::Object(members) = &mut typed {
            for (name, content) in members.iter_mut() {
                if name != "content" { continue; }
                if let semio_framework_value::DslValue::String(encoded) = content {
                    if let Ok(bytes) = semio_framework_value::bytes::decode_base64(encoded) { *content = semio_framework_value::DslValue::Bytes(bytes); }
                }
            }
        }
    }
    typed
}

/// 🔎️ The effective answers the named steps need: their own questions, plus whatever their conditions and every page condition read,
/// transitively. No other answer is parsed. `stored(key)` returns the respondent's value, `None` while the question is untouched.
pub fn step_values(definition: &FormsDefinition, steps: &[&FormStep], stored: &dyn Fn(&str) -> Option<Value>) -> PlaybookEffectiveValues {
    let mut pending: Vec<&str> = Vec::new();
    for condition in definition.steps.iter().filter_map(|step| step.condition.as_ref()) { references(condition, &mut pending); }
    for block in steps.iter().flat_map(|step| step.blocks.iter()) {
        pending.push(block.id.as_str());
        if let Some(condition) = &block.condition { references(condition, &mut pending); }
    }
    let own: std::collections::HashMap<&str, &FormQuestion> = steps.iter().flat_map(|step| step.blocks.iter()).map(|question| (question.id.as_str(), question)).collect();
    let mut seen = std::collections::HashSet::new();
    let mut values = PlaybookValues::new();
    while let Some(name) = pending.pop() {
        if !seen.insert(name) { continue; }
        let found = own.get(name).copied().or_else(|| question(definition, name));
        if let Some(condition) = found.and_then(|question| question.condition.as_ref()) { references(condition, &mut pending); }
        let value = stored(name).or_else(|| found.map(initial_answer));
        if let Some(value) = value {
            let value = typed_answer(found, &value);
            if let Some(displaced) = values.insert(name.into(), value) { <semio_framework_value::DslValue as semio_framework_value::FromValue>::retire_decoded(displaced); }
        }
    }
    let effective = effective_values(&definition.steps, &values);
    values.retire_cold();
    effective
}

/// 📥️ Adds one answer, typed for validation and submission.
pub fn insert_answer(values: &mut PlaybookValues, question: &FormQuestion, value: &Value) {
    if let Some(displaced) = values.insert(question.id.clone(), typed_answer(Some(question), value)) { <semio_framework_value::DslValue as semio_framework_value::FromValue>::retire_decoded(displaced); }
}

/// 🫥️ Drops the answers a hidden step or question holds, before later conditions read them. Applying it step by step in document order
/// gives the effective answers of the whole form.
pub fn drop_hidden(step: &FormStep, values: &mut PlaybookValues) {
    let shown_step = shown(step.condition.as_ref(), values);
    for block in &step.blocks {
        if (!shown_step || !shown(block.condition.as_ref(), values)) && values.contains_key(&block.id) {
            if let Some(value) = values.remove(&block.id).and_then(semio_framework_value_ordered::ordered::Removal::into_owned) { <semio_framework_value::DslValue as semio_framework_value::FromValue>::retire_decoded(value); }
        }
    }
}

/// 🚨️ One failing visible question, with the bound its message names.
#[derive(Clone, Debug, PartialEq)]
pub struct Failure {
    pub question_id: String,
    pub code: String,
    pub bound: Option<String>,
}

pub fn failures(step: &FormStep, values: &PlaybookValues) -> Vec<Failure> {
    if !shown(step.condition.as_ref(), values) { return Vec::new(); }
    crate::schema::validation::step_errors(step, values)
        .into_iter()
        .map(|error| {
            let bound = error.bound.as_ref().and_then(|bound| match bound {
                semio_framework_value::DslValue::String(text) => Some(text.clone()),
                other => other.as_f64().map(|number| if number.fract() == 0.0 && number.abs() < 9.0e15 { format!("{}", number as i64) } else { number.to_string() }),
            });
            if let Some(value) = error.bound { <semio_framework_value::DslValue as semio_framework_value::FromValue>::retire_decoded(value); }
            Failure { question_id: error.question_id, code: error.code, bound }
        })
        .collect()
}
//#endregion 🔖️Values

//#region 🔖️Edits
#[derive(Clone, Debug, Default)]
pub struct Change {
    pub value: Option<Value>,
    pub option: Option<String>,
    pub param_key: Option<String>,
    pub operation: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Value(Value),
    Bound { code: &'static str, limit: usize },
}

pub fn is_other(value: &Value) -> bool {
    matches!(value, Value::Object(object) if object.get("other").and_then(Value::as_str).is_some())
}

fn other(text: &str) -> Value {
    let mut object = Object::new();
    object.insert("other".to_string(), Value::from(text.to_string()));
    Value::Object(object)
}

fn integer(value: i64) -> Value {
    semio_framework_pack_json::from_dsl_value(&semio_framework_value::DslValue::Number(semio_framework_value::Number::Int(value)))
}

fn parsed_number(text: &str) -> Option<Value> {
    let number: f64 = text.trim().parse().ok().filter(|number: &f64| number.is_finite())?;
    Some(if number.fract() == 0.0 && number.abs() < 9.0e15 { integer(number as i64) } else { Value::from(number) })
}

fn edited(question: &FormQuestion, current: Value, change: Change) -> Edit {
    let kind = question.kind.as_str();
    match change.operation.as_deref() {
        Some("clear") => return Edit::Value(Value::Null),
        Some("choose") => {
            let chosen = change.option.as_deref().unwrap_or("");
            return Edit::Value(if chosen != OTHER { Value::from(chosen.to_string()) } else if is_other(&current) { current } else { other("") });
        }
        Some(direction @ ("rankUp" | "rankDown")) => {
            let all: Vec<Value> = question.options.iter().flatten().map(|option| Value::from(option.value.clone())).collect();
            let mut ranked = current.as_array().filter(|items| items.len() == all.len()).map(|items| items.to_vec()).unwrap_or(all);
            if let Some(at) = ranked.iter().position(|item| item.as_str() == change.option.as_deref()) {
                let to = if direction == "rankUp" { at.checked_sub(1) } else { Some(at + 1).filter(|to| *to < ranked.len()) };
                if let Some(to) = to { ranked.swap(at, to); }
            }
            return Edit::Value(Value::Array(ranked));
        }
        Some("other") => {
            let chosen = other(change.value.as_ref().and_then(Value::as_str).unwrap_or(""));
            if kind != "multi" { return Edit::Value(chosen); }
            let mut items: Vec<Value> = current.as_array().map(|items| items.iter().filter(|item| !is_other(item)).cloned().collect()).unwrap_or_default();
            items.push(chosen);
            return Edit::Value(Value::Array(items));
        }
        _ => {}
    }
    if let Some(option) = &change.option {
        let mut items = current.as_array().map(|items| items.to_vec()).unwrap_or_default();
        let matches = |item: &Value| if option == OTHER { is_other(item) } else { item.as_str() == Some(option) };
        if items.iter().any(matches) { items.retain(|item| !matches(item)); } else { items.push(if option == OTHER { other("") } else { Value::from(option.clone()) }); }
        return Edit::Value(Value::Array(items));
    }
    let value = change.value.unwrap_or(Value::Null);
    if let Some(key) = change.param_key {
        let mut object = match current { Value::Object(object) => object, _ => Object::new() };
        object.insert(key, value);
        return Edit::Value(Value::Object(object));
    }
    let numeric = matches!(kind, "number" | "slider" | "rating" | "scale");
    if kind == "single" && question.allow_other == Some(true) && value.as_str() == Some(OTHER) { return Edit::Value(if is_other(&current) { current } else { other("") }); }
    if value.as_str() == Some("") && (numeric || matches!(kind, "boolean" | "single")) { return Edit::Value(Value::Null); }
    if numeric {
        if let Some(number) = value.as_str().and_then(parsed_number) { return Edit::Value(number); }
    }
    if kind == "boolean" {
        if let Some(flag @ ("true" | "false")) = value.as_str() { return Edit::Value(Value::Bool(flag == "true")); }
    }
    Edit::Value(value)
}

pub fn apply_answer(question: &FormQuestion, current: Value, change: Change) -> Edit {
    match edited(question, current, change) {
        Edit::Value(value) if semio_framework_pack_json::to_string(&value).len() > MAX_ANSWER_BYTES => Edit::Bound { code: "answerBytes", limit: MAX_ANSWER_BYTES },
        edit => edit,
    }
}
//#endregion 🔖️Edits

/// ⌨️ The text a committed native input carries when it is too large for a JSON value argument: a long string, or the paged rows
/// the renderer sends beyond one UI value.
pub fn committed_text(value: &semio_framework_value::DslValue) -> Option<String> {
    use semio_framework_value::DslValue;
    match value {
        DslValue::String(text) if text.len() > 1_024 => Some(text.clone()),
        DslValue::Array(pages) if !pages.is_empty() && pages.iter().all(|page| matches!(page, DslValue::Array(_))) => {
            let mut joined = String::new();
            for page in pages {
                let DslValue::Array(chunks) = page else { return None };
                for chunk in chunks { joined.push_str(chunk.as_str()?); }
            }
            Some(joined)
        }
        _ => None,
    }
}

//#region 🔖️Drafts
/// 🗒️ One persisted unfinished answer with the question as the respondent saw it.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub question_id: String,
    pub label: String,
    pub kind: String,
    pub value: Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftReason {
    Removed,
    Changed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DraftChange {
    pub question_id: String,
    pub label: String,
    pub reason: DraftReason,
}

/// 💾️ Merges the current answers into the drafts; file contents are never kept.
pub fn drafts_from(definition: &FormsDefinition, before: Vec<Draft>, values: &[(String, Value)]) -> Vec<Draft> {
    let mut drafts: std::collections::BTreeMap<String, Draft> = before.into_iter().map(|draft| (draft.question_id.clone(), draft)).collect();
    for (key, value) in values {
        let Some(question) = question(definition, key) else { continue };
        let kept = match value {
            Value::Object(object) if question.kind == "file" => Value::Object(object.clone().into_iter().filter(|(name, _)| name != "content").collect()),
            other => other.clone(),
        };
        let seen = drafts.get(key);
        let label = seen.map_or_else(|| question.label.clone(), |seen| seen.label.clone());
        let kind = seen.map_or_else(|| question.kind.clone(), |seen| seen.kind.clone());
        drafts.insert(key.clone(), Draft { question_id: key.clone(), label, kind, value: kept });
    }
    drafts.into_values().collect()
}

/// 🔔️ The answered questions that were deleted or reworded since the respondent saw them.
pub fn draft_changes(definition: &FormsDefinition, drafts: &[Draft]) -> Vec<DraftChange> {
    drafts
        .iter()
        .filter_map(|draft| {
            let reason = match question(definition, &draft.question_id) {
                None => DraftReason::Removed,
                Some(question) if question.label != draft.label || question.kind != draft.kind => DraftReason::Changed,
                Some(_) => return None,
            };
            Some(DraftChange { question_id: draft.question_id.clone(), label: draft.label.clone(), reason })
        })
        .collect()
}

/// 👌️ Forgets removed answers and takes the current wording as seen.
pub fn acknowledged(definition: &FormsDefinition, drafts: Vec<Draft>) -> Vec<Draft> {
    drafts.into_iter().filter_map(|draft| question(definition, &draft.question_id).map(|question| Draft { label: question.label.clone(), kind: question.kind.clone(), ..draft })).collect()
}
//#endregion 🔖️Drafts

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
