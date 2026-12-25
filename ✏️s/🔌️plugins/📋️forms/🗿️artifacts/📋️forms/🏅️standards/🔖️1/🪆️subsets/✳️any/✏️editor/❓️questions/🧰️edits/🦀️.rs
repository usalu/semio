//! 🧰️ Selection-wide authoring edits: place, remove, duplicate, move, paste and bulk choices, each as one batch of neighbour-addressed events.
use crate::playbook::PlaybookBlockOption as QuestionOption;
use crate::{FormExpr, FormMutation, FormQuestion, FormStep};
use crate::mutations::{create_block, create_step, delete_block, delete_step, move_block_to_step, reorder_step};
use std::collections::{HashMap, HashSet};

pub const MAXIMUM_BULK_OPTIONS: usize = 200;

/// 🎯️ The framework selection in document order. A selected step covers its questions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selection {
    pub step: Option<String>,
    pub questions: Vec<String>,
}

impl Selection {
    /// 🈳️ Whether no live step or question is selected.
    pub fn is_empty(&self) -> bool { self.step.is_none() && self.questions.is_empty() }
}

/// 🧭️ Resolves selected ids (`step:<id>` rows and question ids), dropping stale ones.
pub fn resolve_selection(steps: &[FormStep], ids: &[String]) -> Selection {
    let ids: HashSet<&str> = ids.iter().map(String::as_str).collect();
    if let Some(step) = steps.iter().find(|step| ids.contains(format!("step:{}", step.id).as_str())) {
        return Selection { step: Some(step.id.clone()), questions: Vec::new() };
    }
    Selection { step: None, questions: steps.iter().flat_map(|step| &step.blocks).filter(|question| ids.contains(question.id.as_str())).map(|question| question.id.clone()).collect() }
}

fn locate<'a>(steps: &'a [FormStep], question_id: &str) -> Option<(usize, usize)> {
    steps.iter().enumerate().find_map(|(at, step)| step.blocks.iter().position(|question| question.id == question_id).map(|index| (at, index)))
}

/// 📍️ Where a new question lands: after the selection, otherwise at the end of the given or last step.
pub fn insertion_point(steps: &[FormStep], selection: &Selection, step_id: Option<&str>) -> (Option<String>, Option<usize>) {
    let last = selection.questions.iter().rev().filter_map(|id| locate(steps, id)).find(|(at, _)| step_id.is_none_or(|wanted| steps[*at].id == wanted));
    match (last, step_id) {
        (Some((at, index)), _) => (Some(steps[at].id.clone()), Some(index + 1)),
        (None, Some(wanted)) => (Some(wanted.to_string()), None),
        (None, None) => (selection.step.clone().or_else(|| steps.last().map(|step| step.id.clone())), None),
    }
}

/// 📍️ Where a new step lands: after the selected step or the step of the selection, otherwise at the end.
pub fn step_insert_index(steps: &[FormStep], selection: &Selection) -> Option<usize> {
    selection.step.as_ref().and_then(|id| steps.iter().position(|step| step.id == *id)).or_else(|| selection.questions.iter().filter_map(|id| locate(steps, id)).map(|(at, _)| at).max()).map(|at| at + 1)
}

/// 🗑️ Removes the selected step with its questions, or every selected question.
pub fn removal(steps: &[FormStep], selection: &Selection) -> Vec<FormMutation> {
    if let Some(id) = &selection.step {
        return vec![FormMutation::DeleteStep(delete_step::mutation::DeleteStep { id: id.clone() })];
    }
    selection.questions.iter().filter_map(|id| locate(steps, id).map(|(at, _)| FormMutation::DeleteBlock(delete_block::mutation::DeleteBlock { step_id: steps[at].id.clone(), id: id.clone() }))).collect()
}

fn remap(expression: &FormExpr, names: &HashMap<String, String>) -> FormExpr {
    let next = |expression: &FormExpr| Box::new(remap(expression, names));
    let all = |items: &[FormExpr]| -> Vec<FormExpr> { items.iter().map(|item| remap(item, names)).collect() };
    match expression {
        FormExpr::Const { value } => FormExpr::Const { value: value.clone() },
        FormExpr::Var { name } => FormExpr::Var { name: names.get(name).unwrap_or(name).clone() },
        FormExpr::Eq { left, right } => FormExpr::Eq { left: next(left), right: next(right) },
        FormExpr::Greater { left, right } => FormExpr::Greater { left: next(left), right: next(right) },
        FormExpr::Less { left, right } => FormExpr::Less { left: next(left), right: next(right) },
        FormExpr::Contains { left, right } => FormExpr::Contains { left: next(left), right: next(right) },
        FormExpr::And { items } => FormExpr::And { items: all(items) },
        FormExpr::Or { items } => FormExpr::Or { items: all(items) },
        FormExpr::Not { expr } => FormExpr::Not { expr: next(expr) },
        FormExpr::Truthy { expr } => FormExpr::Truthy { expr: next(expr) },
        FormExpr::Add { left, right } => FormExpr::Add { left: next(left), right: next(right) },
        FormExpr::Subtract { left, right } => FormExpr::Subtract { left: next(left), right: next(right) },
        FormExpr::Multiply { left, right } => FormExpr::Multiply { left: next(left), right: next(right) },
        FormExpr::Divide { left, right } => FormExpr::Divide { left: next(left), right: next(right) },
        FormExpr::Concat { items } => FormExpr::Concat { items: all(items) },
    }
}

/// 🪪️ Copies questions under new identities; rules among the copies follow the copies.
fn fresh_questions(questions: &[&FormQuestion], names: &mut HashMap<String, String>, next_id: &mut dyn FnMut(&str) -> String) -> Vec<FormQuestion> {
    let ids: Vec<String> = questions.iter().map(|question| { let id = next_id("q"); names.insert(question.id.clone(), id.clone()); id }).collect();
    questions.iter().zip(ids).map(|(question, id)| {
        let mut copy = (*question).clone();
        copy.id = id;
        copy.condition = copy.condition.as_ref().map(|condition| remap(condition, names));
        copy.expression = copy.expression.as_ref().map(|expression| remap(expression, names));
        copy
    }).collect()
}

fn fresh_step(step: &FormStep, names: &mut HashMap<String, String>, next_id: &mut dyn FnMut(&str) -> String) -> FormStep {
    let id = next_id("step");
    let blocks = fresh_questions(&step.blocks.iter().collect::<Vec<_>>(), names, next_id);
    FormStep { id, title: step.title.clone(), description: step.description.clone(), condition: step.condition.as_ref().map(|condition| remap(condition, names)), blocks }
}

fn create_questions(step_id: &str, index: usize, questions: Vec<FormQuestion>) -> impl Iterator<Item = FormMutation> + '_ {
    questions.into_iter().enumerate().map(move |(offset, block)| FormMutation::CreateBlock(create_block::mutation::CreateBlock { step_id: step_id.to_string(), block, index: Some(index + offset) }))
}

/// 🪞️ Inserts copies behind the selected step, or behind the last selected question of each step.
pub fn duplication(steps: &[FormStep], selection: &Selection, next_id: &mut dyn FnMut(&str) -> String) -> Vec<FormMutation> {
    let mut names = HashMap::new();
    if let Some(id) = &selection.step {
        return steps.iter().position(|step| step.id == *id).map(|at| FormMutation::CreateStep(create_step::mutation::CreateStep { step: fresh_step(&steps[at], &mut names, next_id), index: Some(at + 1) })).into_iter().collect();
    }
    let selected: HashSet<&str> = selection.questions.iter().map(String::as_str).collect();
    let mut events = Vec::new();
    for step in steps {
        let originals: Vec<&FormQuestion> = step.blocks.iter().filter(|question| selected.contains(question.id.as_str())).collect();
        let Some(last) = step.blocks.iter().rposition(|question| selected.contains(question.id.as_str())) else { continue; };
        let copies = fresh_questions(&originals, &mut names, next_id);
        events.extend(create_questions(&step.id, last + 1, copies));
    }
    events
}

/// 🗺️ Question order per step while a batch of moves is planned.
struct Outline(Vec<(String, Vec<String>)>);

impl Outline {
    fn new(steps: &[FormStep]) -> Self { Self(steps.iter().map(|step| (step.id.clone(), step.blocks.iter().map(|question| question.id.clone()).collect())).collect()) }

    fn locate(&self, question_id: &str) -> Option<(usize, usize)> {
        self.0.iter().enumerate().find_map(|(at, (_, questions))| questions.iter().position(|id| id == question_id).map(|index| (at, index)))
    }

    /// 📦️ Records one move unless it would leave the question where it already is.
    fn place(&mut self, events: &mut Vec<FormMutation>, question_id: &str, to: usize, before: Option<String>) {
        let Some((at, index)) = self.locate(question_id) else { return; };
        if at == to && self.0[at].1.get(index + 1) == before.as_ref() { return; }
        self.0[at].1.remove(index);
        let position = before.as_ref().and_then(|before| self.0[to].1.iter().position(|id| id == before)).unwrap_or(self.0[to].1.len());
        self.0[to].1.insert(position, question_id.to_string());
        events.push(FormMutation::MoveBlockToStep(move_block_to_step::mutation::MoveBlockToStep { step_id: self.0[at].0.clone(), block_id: question_id.to_string(), to_step_id: self.0[to].0.clone(), before_id: before }));
    }
}

/// ↕️ Moves the selected step or questions one position; questions cross into the neighbouring step at the ends.
pub fn movement(steps: &[FormStep], selection: &Selection, up: bool) -> Vec<FormMutation> {
    if let Some(id) = &selection.step {
        let Some(at) = steps.iter().position(|step| step.id == *id) else { return Vec::new(); };
        let before_id = match (up, at) {
            (true, 0) => return Vec::new(),
            (true, _) => Some(steps[at - 1].id.clone()),
            (false, _) if at + 1 == steps.len() => return Vec::new(),
            (false, _) => steps.get(at + 2).map(|step| step.id.clone()),
        };
        return vec![FormMutation::ReorderStep(reorder_step::mutation::ReorderStep { id: id.clone(), before_id })];
    }
    let selected: HashSet<&str> = selection.questions.iter().map(String::as_str).collect();
    let mut outline = Outline::new(steps);
    let mut events = Vec::new();
    let mut order: Vec<&str> = selection.questions.iter().map(String::as_str).collect();
    if !up { order.reverse(); }
    for id in order {
        let Some((at, index)) = outline.locate(id) else { continue; };
        let blocks = &outline.0[at].1;
        let target = if up {
            if index > 0 { (!selected.contains(blocks[index - 1].as_str())).then(|| (at, Some(blocks[index - 1].clone()))) }
            else { at.checked_sub(1).map(|previous| (previous, None)) }
        } else if let Some(next) = blocks.get(index + 1) {
            (!selected.contains(next.as_str())).then(|| (at, blocks.get(index + 2).cloned()))
        } else {
            outline.0.get(at + 1).map(|(_, following)| (at + 1, following.first().cloned()))
        };
        if let Some((to, before)) = target { outline.place(&mut events, id, to, before); }
    }
    events
}

/// 🚚️ Lands the questions contiguously at `index` of the step, counted without them.
pub fn relocation(steps: &[FormStep], question_ids: &[String], to_step_id: &str, index: usize) -> Result<Vec<FormMutation>, String> {
    let mut outline = Outline::new(steps);
    let to = outline.0.iter().position(|(id, _)| id == to_step_id).ok_or("forms.question.missing-step")?;
    if question_ids.is_empty() || question_ids.iter().any(|id| outline.locate(id).is_none()) { return Err("forms.question.missing".into()); }
    let moving: HashSet<&str> = question_ids.iter().map(String::as_str).collect();
    let before = outline.0[to].1.iter().filter(|id| !moving.contains(id.as_str())).nth(index).cloned();
    let mut events = Vec::new();
    for id in question_ids { outline.place(&mut events, id, to, before.clone()); }
    Ok(events)
}

/// 📋️ What a copy holds: one step or an ordered run of questions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clipboard {
    pub steps: Vec<FormStep>,
    pub questions: Vec<FormQuestion>,
}

/// 📋️ The selected step or questions, unchanged.
pub fn copying(steps: &[FormStep], selection: &Selection) -> Clipboard {
    let selected: HashSet<&str> = selection.questions.iter().map(String::as_str).collect();
    Clipboard {
        steps: steps.iter().filter(|step| selection.step.as_ref() == Some(&step.id)).cloned().collect(),
        questions: steps.iter().flat_map(|step| &step.blocks).filter(|question| selected.contains(question.id.as_str())).cloned().collect(),
    }
}

/// 📥️ Inserts clipboard content after the selection under new identities.
pub fn pasting(steps: &[FormStep], selection: &Selection, clipboard: &Clipboard, next_id: &mut dyn FnMut(&str) -> String) -> Vec<FormMutation> {
    let mut names = HashMap::new();
    let mut events = Vec::new();
    let start = step_insert_index(steps, selection);
    for (offset, step) in clipboard.steps.iter().enumerate() {
        events.push(FormMutation::CreateStep(create_step::mutation::CreateStep { step: fresh_step(step, &mut names, next_id), index: start.map(|at| at + offset) }));
    }
    if clipboard.questions.is_empty() { return events; }
    let copies = fresh_questions(&clipboard.questions.iter().collect::<Vec<_>>(), &mut names, next_id);
    let (step_id, index) = insertion_point(steps, selection, None);
    match step_id.as_ref().and_then(|id| steps.iter().find(|step| step.id == *id)) {
        Some(step) => events.extend(create_questions(&step.id, index.unwrap_or(step.blocks.len()), copies)),
        None => events.push(FormMutation::CreateStep(create_step::mutation::CreateStep { step: FormStep { id: next_id("step"), title: String::new(), description: None, condition: None, blocks: copies }, index: None })),
    }
    events
}

/// 🔤️ One choice per non-empty line. A line naming an existing label keeps that choice's value and image.
pub fn bulk_options(existing: &[QuestionOption], text: &str) -> Result<Vec<QuestionOption>, String> {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    if lines.is_empty() { return Err("forms.options.empty".into()); }
    if lines.len() > MAXIMUM_BULK_OPTIONS { return Err("forms.options.too-many".into()); }
    let mut remaining: Vec<Option<&QuestionOption>> = existing.iter().map(Some).collect();
    let kept: Vec<Option<QuestionOption>> = lines.iter().map(|line| remaining.iter_mut().find(|slot| slot.is_some_and(|option| option.label == *line)).and_then(Option::take).cloned()).collect();
    let mut taken: HashSet<String> = kept.iter().flatten().map(|option| option.value.clone()).collect();
    let mut number = 0usize;
    Ok(kept.into_iter().zip(lines).map(|(option, line)| option.unwrap_or_else(|| {
        let value = loop {
            number += 1;
            let candidate = format!("option{number}");
            if !taken.contains(&candidate) && !existing.iter().any(|option| option.value == candidate) { break candidate; }
        };
        taken.insert(value.clone());
        QuestionOption { value, label: line.to_string(), src: None }
    })).collect())
}
