//! 🫥️ The visual condition editor of a question or a page: one readable sentence, then one windowed row per rule or group.
use super::controls::*;
use crate::editor::forms::questions::visibility::{condition_issues, condition_sentence, earlier_questions, operators_for, parse_rule, rule_phrase, target_condition, value_control, ConditionIssue, ConditionTarget, Operator, Rule, ValueControl};
use crate::editor::forms::support::{ui_admit, ui_label, ui_text_value, ui_value_text};
use crate::editor::forms::terminology::{forms_play_labels, FormsLabels};
use crate::{FormQuestion, FormStep};
use semio_framework_value::DslValue;
use semio_plugin::{tree_item_desc, BuiltNode, PanelTreeBuilder, TreeWindows, UiAssemblyResult, UiValue, ViewModel};
use semio_ui_contract as ui;

const MAXIMUM_CHOICES: usize = 30;

/// ✂️ Display text clipped to what one UI string holds.
fn clip(text: &str) -> String {
    if text.len() <= ui::UI_TEXT_MAX_BYTES { return text.to_owned(); }
    let mut end = ui::UI_TEXT_MAX_BYTES - ui::UI_TEXT_CLIP_MARK.len();
    while !text.is_char_boundary(end) { end -= 1; }
    format!("{}{}", &text[..end], ui::UI_TEXT_CLIP_MARK)
}

enum Entry {
    Sentence,
    Node { path: String, rule: Rule },
    Add,
    AddGroup,
    Clear,
    NoSource,
}

struct Editor<'a> {
    steps: &'a [FormStep],
    target: ConditionTarget<'a>,
    earlier: Vec<&'a FormQuestion>,
    issues: Vec<ConditionIssue>,
    labels: &'static FormsLabels,
    german: bool,
}

impl Editor<'_> {
    fn args(&self, path: &str, action: &str, button: bool) -> UiAssemblyResult<UiValue> {
        let mut entries = match self.target {
            ConditionTarget::Question(id) => vec![("field", ui_value_text(format!("condition.{action}"))?), ("paramKey", ui_value_text(path)?), ("questionIds", question_ids(&[id.to_owned()])?)],
            ConditionTarget::Step(id) => vec![("field", ui_value_text(format!("condition.{action}:{path}"))?), ("stepId", ui_value_text(id)?)],
        };
        if button { entries.push(("value", ui_value_text("")?)); }
        arguments(entries)
    }

    fn command(&self) -> &'static str {
        match self.target { ConditionTarget::Question(_) => "patchQuestions", ConditionTarget::Step(_) => "patchStep" }
    }

    fn id(&self, path: &str) -> String {
        let scope = match self.target { ConditionTarget::Question(_) => "question", ConditionTarget::Step(_) => "step" };
        format!("forms-play-inspector.condition.{scope}.{}", if path.is_empty() { "root".into() } else { path.replace('/', ".") })
    }

    fn press(&self, path: &str, action: &str, label: &str) -> UiAssemblyResult<BuiltNode> {
        button(&format!("{}.{action}", self.id(path)), label, self.command(), self.args(path, action, true)?)
    }

    fn choose(&self, path: &str, action: &str, label: &str, current: &str, choices: Vec<(String, String)>) -> UiAssemblyResult<BuiltNode> {
        let mut select = ui::select(ui_text_value(current)?);
        for (value, text) in choices { select = ui_admit(select.try_item(ui_text_value(value)?, ui_label(clip(&text))?))?; }
        row(&format!("{}.{action}", self.id(path)), label, select, self.command(), self.args(path, action, false)?)
    }

    fn issue(&self, path: &str) -> Option<&str> {
        let code = self.issues.iter().find(|issue| issue.path == path)?.code;
        Some(match code {
            "missing-question" => self.labels.rule_missing_question.as_str(),
            "later-question" => self.labels.rule_later_question.as_str(),
            "operator-mismatch" => self.labels.rule_operator_mismatch.as_str(),
            "value-mismatch" => self.labels.rule_value_mismatch.as_str(),
            "missing-option" => self.labels.rule_missing_option.as_str(),
            _ => self.labels.rule_unsupported.as_str(),
        })
    }

    /// 🔢️ `Rule 1.2: …`, so a screen reader hears where a rule sits before what it says.
    fn title(&self, path: &str, phrase: &str) -> String {
        if path.is_empty() { return phrase.to_owned(); }
        let number = path.split('/').map(|part| (part.parse::<usize>().unwrap_or(0) + 1).to_string()).collect::<Vec<_>>().join(".");
        format!("{} {number}: {phrase}", self.labels.rule.as_str())
    }

    fn value_row(&self, path: &str, source: &FormQuestion, value: &DslValue) -> UiAssemblyResult<BuiltNode> {
        let label = self.labels.value.as_str();
        let text = value.as_str().map(str::to_owned).or_else(|| value.as_f64().map(|number| number.to_string())).unwrap_or_default();
        let control = value_control(&source.kind);
        match control {
            ValueControl::Option => {
                let mut choices: Vec<(String, String)> = source.options.iter().flatten().take(MAXIMUM_CHOICES).map(|option| (option.value.clone(), option.label.clone())).collect();
                if !choices.iter().any(|(value, _)| *value == text) { choices.push((text.clone(), self.labels.removed_choice.as_str().into())); }
                self.choose(path, "value", label, &text, choices)
            }
            ValueControl::Boolean => {
                let current = if value.as_bool() == Some(true) { "true" } else { "false" };
                self.choose(path, "value", label, current, vec![("true".into(), self.labels.yes.as_str().into()), ("false".into(), self.labels.no.as_str().into())])
            }
            _ => {
                let kind = match control {
                    ValueControl::Number => ui::InputKind::Number, ValueControl::Date => ui::InputKind::Date, ValueControl::Time => ui::InputKind::Time,
                    ValueControl::DateTime => ui::InputKind::DateTime, ValueControl::Color => ui::InputKind::Color, _ => ui::InputKind::Text,
                };
                input_row(&format!("{}.value", self.id(path)), label, kind, text, self.command(), self.args(path, "value", false)?)
            }
        }
    }

    fn clause_rows(&self, path: &str, question: &str, operator: Operator, value: Option<&DslValue>) -> UiAssemblyResult<Vec<BuiltNode>> {
        let source = self.earlier.iter().copied().find(|source| source.id == question);
        let mut choices: Vec<(String, String)> = self.earlier.iter().rev().take(MAXIMUM_CHOICES).rev().map(|source| (source.id.clone(), source.label.clone())).collect();
        if !choices.iter().any(|(id, _)| id == question) {
            let label = self.steps.iter().flat_map(|step| &step.blocks).find(|candidate| candidate.id == question).map(|candidate| candidate.label.clone());
            match source { Some(source) => choices.insert(0, (source.id.clone(), source.label.clone())), None => choices.push((question.into(), label.unwrap_or_else(|| self.labels.unavailable_question.as_str().into()))) }
        }
        let mut rows = vec![self.choose(path, "question", self.labels.question.as_str(), question, choices)?];
        if let Some(source) = source {
            let mut operators: Vec<Operator> = operators_for(&source.kind).to_vec();
            if !operators.contains(&operator) { operators.push(operator); }
            let choices = operators.into_iter().map(|operator| (operator.id().to_owned(), operator.verb(self.german).to_owned())).collect();
            rows.push(self.choose(path, "operator", self.labels.rule_operator.as_str(), operator.id(), choices)?);
            if let Some(value) = value.filter(|_| operator.takes_value() && value_control(&source.kind) != ValueControl::None) { rows.push(self.value_row(path, source, value)?); }
        }
        Ok(rows)
    }

    fn node(&self, path: &str, rule: &Rule) -> UiAssemblyResult<BuiltNode> {
        let id = self.id(path);
        let mut rows = Vec::new();
        let title = match rule {
            Rule::Group { any, .. } => {
                let choices = vec![("all".into(), self.labels.rule_group_all.as_str().into()), ("any".into(), self.labels.rule_group_any.as_str().into())];
                rows.push(self.choose(path, "mode", self.labels.rule_match.as_str(), if *any { "any" } else { "all" }, choices)?);
                if !self.earlier.is_empty() {
                    rows.push(self.press(path, "add", self.labels.add_condition.as_str())?);
                    rows.push(self.press(path, "addGroup", self.labels.add_condition_group.as_str())?);
                }
                if !path.is_empty() { rows.push(self.press(path, "remove", self.labels.remove_condition_group.as_str())?); }
                self.title(path, if *any { self.labels.rule_group_any.as_str() } else { self.labels.rule_group_all.as_str() })
            }
            _ => {
                if let Rule::Clause { question, operator, value } = rule { rows = self.clause_rows(path, question, *operator, value.as_ref())?; }
                rows.push(self.press(path, "remove", self.labels.remove_condition.as_str())?);
                self.title(path, &rule_phrase(self.steps, rule, self.german))
            }
        };
        if let Some(problem) = self.issue(path) {
            rows.insert(0, tree_item_desc(format!("{id}.problem"), self.labels.rule_problem.as_str(), Some(problem.to_owned()))?);
            rows.insert(1, self.press(path, "repair", self.labels.repair_rule.as_str())?);
        }
        group(&id, &clip(&title), rows)
    }

    fn entry(&self, entry: &Entry) -> UiAssemblyResult<BuiltNode> {
        match entry {
            Entry::Sentence => tree_item_desc(format!("{}.sentence", self.id("")), clip(&condition_sentence(self.steps, target_condition(self.steps, self.target), self.german)).as_str(), None),
            Entry::Node { path, rule } => self.node(path, rule),
            Entry::Add => self.press("", "add", self.labels.add_condition.as_str()),
            Entry::AddGroup => self.press("", "addGroup", self.labels.add_condition_group.as_str()),
            Entry::Clear => self.press("", "clear", self.labels.always_show.as_str()),
            Entry::NoSource => tree_item_desc(format!("{}.no-source", self.id("")), self.labels.no_earlier_question.as_str(), None),
        }
    }
}

/// 🌳️ Groups and rules in reading order; each is one row, so only the visible part of a large condition is built.
fn flatten(path: String, rule: Rule, entries: &mut Vec<Entry>) {
    let children = match &rule { Rule::Group { items, .. } => items.clone(), _ => Vec::new() };
    let base = path.clone();
    entries.push(Entry::Node { path, rule });
    for (index, child) in children.into_iter().enumerate() {
        flatten(if base.is_empty() { index.to_string() } else { format!("{base}/{index}") }, child, entries);
    }
}

/// 🪟️ Adds the condition section of a question (`ConditionTarget::Question`) or of a page (`ConditionTarget::Step`).
pub fn section<'a>(panel: PanelTreeBuilder, windows: &TreeWindows<'_>, steps: &'a [FormStep], target: ConditionTarget<'a>, view: &ViewModel) -> UiAssemblyResult<PanelTreeBuilder> {
    let labels = forms_play_labels(view);
    let editor = Editor { steps, target, earlier: earlier_questions(steps, target), issues: condition_issues(steps, target), labels, german: view.locale == semio_ui_locale::Locale::De };
    let mut entries = vec![Entry::Sentence];
    match target_condition(steps, target).map(parse_rule) {
        Some(rule) => {
            let grouped = matches!(rule, Rule::Group { .. });
            flatten(String::new(), rule, &mut entries);
            if !grouped && !editor.earlier.is_empty() { entries.extend([Entry::Add, Entry::AddGroup]); }
            entries.push(Entry::Clear);
        }
        None => entries.push(if editor.earlier.is_empty() { Entry::NoSource } else { Entry::Add }),
    }
    let id = match target { ConditionTarget::Question(_) => "forms-play-inspector.visibility", ConditionTarget::Step(_) => "forms-play-inspector.step.visibility" };
    panel.window_section(windows, id, Some(ui_label(labels.visibility.as_str())?), true, &entries, |entry| editor.entry(entry))
}
