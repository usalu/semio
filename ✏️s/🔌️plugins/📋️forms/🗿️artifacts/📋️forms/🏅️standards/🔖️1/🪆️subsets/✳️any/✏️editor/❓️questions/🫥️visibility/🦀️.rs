//! 🫥️ Condition rules a person can read and edit: the rule tree behind a `FormExpr`, its operators per question kind,
//! its diagnostics, repairs and sentences. The TypeScript twin `🟦️.ts` runs the same fixtures.
use crate::standards::v1::subsets::any::io::text::snapshot::value_to_dsl;
use crate::{FormExpr, FormQuestion, FormStep};
use semio_framework_pack_json::Value;
use semio_framework_value::DslValue;

const MAX_RULE_DEPTH: usize = 32;

/// 🎯️ Whose condition is read or edited: a question's own or a page's (branching).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionTarget<'a> {
    Question(&'a str),
    Step(&'a str),
}

/// ⚖️ The operators a person picks; `id` is the wire name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Is,
    IsNot,
    Answered,
    Empty,
    Greater,
    Less,
    Contains,
    NotContains,
    Before,
    After,
}

impl Operator {
    const ALL: [Operator; 10] = [Self::Is, Self::IsNot, Self::Answered, Self::Empty, Self::Greater, Self::Less, Self::Contains, Self::NotContains, Self::Before, Self::After];

    pub fn id(self) -> &'static str {
        match self {
            Self::Is => "is", Self::IsNot => "isNot", Self::Answered => "answered", Self::Empty => "empty", Self::Greater => "greater",
            Self::Less => "less", Self::Contains => "contains", Self::NotContains => "notContains", Self::Before => "before", Self::After => "after",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> { Self::ALL.into_iter().find(|operator| operator.id() == id) }

    pub fn takes_value(self) -> bool { !matches!(self, Self::Answered | Self::Empty) }

    /// 🗣️ The verb of the rule sentence and the label of the operator control.
    pub fn verb(self, german: bool) -> &'static str {
        let (en, de) = match self {
            Self::Is => ("is", "ist"), Self::IsNot => ("is not", "ist nicht"), Self::Answered => ("is answered", "ist beantwortet"),
            Self::Empty => ("is empty", "ist leer"), Self::Greater => ("is greater than", "ist größer als"), Self::Less => ("is less than", "ist kleiner als"),
            Self::Contains => ("contains", "enthält"), Self::NotContains => ("does not contain", "enthält nicht"),
            Self::Before => ("is before", "ist vor"), Self::After => ("is after", "ist nach"),
        };
        if german { de } else { en }
    }
}

/// 🗂️ How a rule compares against a question of one kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueControl {
    Option,
    Number,
    Date,
    Time,
    DateTime,
    Boolean,
    Text,
    Color,
    None,
}

pub fn value_control(kind: &str) -> ValueControl {
    match kind {
        "single" | "multi" => ValueControl::Option,
        "number" | "slider" | "rating" | "scale" => ValueControl::Number,
        "date" => ValueControl::Date,
        "time" => ValueControl::Time,
        "dateTime" => ValueControl::DateTime,
        "boolean" => ValueControl::Boolean,
        "text" | "longText" | "email" | "url" | "phone" => ValueControl::Text,
        "color" => ValueControl::Color,
        _ => ValueControl::None,
    }
}

/// 🎛️ The operators that make sense for `kind`; the first one needing no choice seeds a new rule.
pub fn operators_for(kind: &str) -> &'static [Operator] {
    use Operator::*;
    match (kind, value_control(kind)) {
        ("multi", _) => &[Contains, NotContains, Answered, Empty],
        (_, ValueControl::Option | ValueControl::Color | ValueControl::Boolean) => &[Is, IsNot, Answered, Empty],
        (_, ValueControl::Text) => &[Is, IsNot, Contains, NotContains, Answered, Empty],
        (_, ValueControl::Number) => &[Is, IsNot, Greater, Less, Answered, Empty],
        (_, ValueControl::Date | ValueControl::Time | ValueControl::DateTime) => &[Is, IsNot, Before, After, Answered, Empty],
        (_, ValueControl::None) => &[Answered, Empty],
    }
}

/// 🌳️ The editable reading of a condition. `Custom` keeps an expression the editor cannot express.
#[derive(Clone, Debug, PartialEq)]
pub enum Rule {
    Group { any: bool, items: Vec<Rule> },
    Clause { question: String, operator: Operator, value: Option<DslValue> },
    Custom(FormExpr),
}

fn operand(left: &FormExpr, right: &FormExpr) -> Option<(String, DslValue)> {
    match (left, right) {
        (FormExpr::Var { name }, FormExpr::Const { value }) => Some((name.clone(), value.clone())),
        _ => None,
    }
}

fn variable(expr: &FormExpr) -> Option<&str> { match expr { FormExpr::Var { name } => Some(name), _ => None } }

fn blank_values() -> [DslValue; 3] { [DslValue::Null, DslValue::String(String::new()), DslValue::Array(Vec::new())] }

fn empty_subject(items: &[FormExpr]) -> Option<String> {
    let blanks = blank_values();
    if items.len() != blanks.len() { return None; }
    let mut subject: Option<String> = None;
    for (item, blank) in items.iter().zip(blanks) {
        let FormExpr::Eq { left, right } = item else { return None; };
        let (name, value) = operand(left, right)?;
        if value != blank || subject.as_ref().is_some_and(|subject| *subject != name) { return None; }
        subject = Some(name);
    }
    subject
}

fn clause(question: String, operator: Operator, value: Option<DslValue>) -> Rule { Rule::Clause { question, operator, value } }

pub fn parse_rule(expr: &FormExpr) -> Rule { parse_at(expr, 0) }

fn parse_at(expr: &FormExpr, depth: usize) -> Rule {
    let ordered = |left: &FormExpr, right: &FormExpr, number: Operator, temporal: Operator| {
        operand(left, right).map(|(name, value)| clause(name, if matches!(value, DslValue::String(_)) { temporal } else { number }, Some(value)))
    };
    let parsed = match expr {
        FormExpr::Eq { left, right } => operand(left, right).map(|(name, value)| clause(name, Operator::Is, Some(value))),
        FormExpr::Truthy { expr } => variable(expr).map(|name| clause(name.into(), Operator::Is, Some(DslValue::Bool(true)))),
        FormExpr::Greater { left, right } => ordered(left, right, Operator::Greater, Operator::After),
        FormExpr::Less { left, right } => ordered(left, right, Operator::Less, Operator::Before),
        FormExpr::Contains { left, right } => operand(left, right).map(|(name, value)| clause(name, Operator::Contains, Some(value))),
        FormExpr::Not { expr } => match &**expr {
            FormExpr::Eq { left, right } => operand(left, right).map(|(name, value)| clause(name, Operator::IsNot, Some(value))),
            FormExpr::Truthy { expr } => variable(expr).map(|name| clause(name.into(), Operator::IsNot, Some(DslValue::Bool(true)))),
            FormExpr::Contains { left, right } => operand(left, right).map(|(name, value)| clause(name, Operator::NotContains, Some(value))),
            FormExpr::Or { items } => empty_subject(items).map(|name| clause(name, Operator::Answered, None)),
            _ => None,
        },
        FormExpr::Or { items } if empty_subject(items).is_some() => empty_subject(items).map(|name| clause(name, Operator::Empty, None)),
        FormExpr::And { items } | FormExpr::Or { items } if depth < MAX_RULE_DEPTH => Some(Rule::Group { any: matches!(expr, FormExpr::Or { .. }), items: items.iter().map(|item| parse_at(item, depth + 1)).collect() }),
        _ => None,
    };
    parsed.unwrap_or_else(|| Rule::Custom(expr.clone()))
}

pub fn rule_expr(rule: &Rule) -> FormExpr {
    match rule {
        Rule::Custom(expr) => expr.clone(),
        Rule::Group { any: true, items } => FormExpr::Or { items: items.iter().map(rule_expr).collect() },
        Rule::Group { any: false, items } => FormExpr::And { items: items.iter().map(rule_expr).collect() },
        Rule::Clause { question, operator, value } => {
            let var = || Box::new(FormExpr::Var { name: question.clone() });
            let constant = |value: DslValue| Box::new(FormExpr::Const { value });
            let given = || constant(value.clone().unwrap_or(DslValue::Null));
            let empty = || FormExpr::Or { items: blank_values().into_iter().map(|blank| FormExpr::Eq { left: var(), right: constant(blank) }).collect() };
            let negated = |expr: FormExpr| FormExpr::Not { expr: Box::new(expr) };
            match operator {
                Operator::Is => FormExpr::Eq { left: var(), right: given() },
                Operator::IsNot => negated(FormExpr::Eq { left: var(), right: given() }),
                Operator::Greater | Operator::After => FormExpr::Greater { left: var(), right: given() },
                Operator::Less | Operator::Before => FormExpr::Less { left: var(), right: given() },
                Operator::Contains => FormExpr::Contains { left: var(), right: given() },
                Operator::NotContains => negated(FormExpr::Contains { left: var(), right: given() }),
                Operator::Empty => empty(),
                Operator::Answered => negated(empty()),
            }
        }
    }
}

fn questions(steps: &[FormStep]) -> impl Iterator<Item = &FormQuestion> { steps.iter().flat_map(|step| &step.blocks) }

/// ⬆️ The answerable questions that come before the target, in document order: the only ones a rule may read.
pub fn earlier_questions<'a>(steps: &'a [FormStep], target: ConditionTarget<'_>) -> Vec<&'a FormQuestion> {
    let mut earlier = Vec::new();
    for step in steps {
        if target == ConditionTarget::Step(&step.id) { return earlier; }
        for question in &step.blocks {
            if target == ConditionTarget::Question(&question.id) { return earlier; }
            if !matches!(question.kind.as_str(), "note" | "image") { earlier.push(question); }
        }
    }
    Vec::new()
}

pub fn target_condition<'a>(steps: &'a [FormStep], target: ConditionTarget<'_>) -> Option<&'a FormExpr> {
    match target {
        ConditionTarget::Question(id) => questions(steps).find(|question| question.id == id).and_then(|question| question.condition.as_ref()),
        ConditionTarget::Step(id) => steps.iter().find(|step| step.id == id).and_then(|step| step.condition.as_ref()),
    }
}

fn option_values(question: &FormQuestion) -> impl Iterator<Item = &str> { question.options.iter().flatten().map(|option| option.value.as_str()) }

fn shaped(value: &str, pattern: &str) -> bool { value.len() == pattern.len() && value.bytes().zip(pattern.bytes()).all(|(byte, slot)| if slot == b'0' { byte.is_ascii_digit() } else { byte == slot }) }

fn temporal_shape(control: ValueControl) -> &'static str {
    match control { ValueControl::Time => "00:00", ValueControl::DateTime => "0000-00-00T00:00", _ => "0000-00-00" }
}

fn fits(control: ValueControl, value: &DslValue) -> bool {
    match (control, value) {
        (ValueControl::Option | ValueControl::Text | ValueControl::Color, DslValue::String(_)) => true,
        (ValueControl::Number, DslValue::Number(_)) | (ValueControl::Boolean, DslValue::Bool(_)) => true,
        (ValueControl::Date | ValueControl::Time | ValueControl::DateTime, DslValue::String(text)) => shaped(text, temporal_shape(control)),
        _ => false,
    }
}

fn number(value: f64) -> DslValue {
    if value.fract() == 0.0 && value.abs() < 9e15 { value_to_dsl(&Value::from(value as i64)) } else { value_to_dsl(&Value::from(value)) }
}

fn default_value(question: &FormQuestion) -> Option<DslValue> {
    let control = value_control(&question.kind);
    let temporal = |fallback: &str| {
        let earliest = question.rules.as_ref().and_then(|rules| rules.earliest.clone()).filter(|value| shaped(value, temporal_shape(control)));
        Some(DslValue::String(earliest.unwrap_or_else(|| fallback.into())))
    };
    match control {
        ValueControl::Option => option_values(question).next().map(|value| DslValue::String(value.into())),
        ValueControl::Number => Some(number(question.min.unwrap_or(if question.kind == "rating" { 1.0 } else { 0.0 }))),
        ValueControl::Boolean => Some(DslValue::Bool(true)),
        ValueControl::Text => Some(DslValue::String(String::new())),
        ValueControl::Color => Some(DslValue::String("#000000".into())),
        ValueControl::Date => temporal("2000-01-01"),
        ValueControl::Time => temporal("12:00"),
        ValueControl::DateTime => temporal("2000-01-01T12:00"),
        ValueControl::None => None,
    }
}

/// 🌱️ The clause a new rule or a changed operator starts from, keeping a value that still fits.
fn seeded(question: &FormQuestion, operator: Option<Operator>, value: Option<DslValue>) -> Rule {
    let operators = operators_for(&question.kind);
    let fallback = if matches!(value_control(&question.kind), ValueControl::Option | ValueControl::Boolean) && default_value(question).is_some() { operators[0] } else { Operator::Answered };
    let operator = operator.filter(|operator| operators.contains(operator)).unwrap_or(fallback);
    let value = operator.takes_value().then(|| value.filter(|value| value_fits(question, value)).or_else(|| default_value(question))).flatten();
    clause(question.id.clone(), operator, value)
}

fn value_fits(question: &FormQuestion, value: &DslValue) -> bool {
    let control = value_control(&question.kind);
    fits(control, value) && (control != ValueControl::Option || value.as_str().is_some_and(|value| option_values(question).any(|option| option == value)))
}

/// ⚠️ One broken rule: where it sits, what is wrong and which question it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConditionIssue {
    pub path: String,
    pub code: &'static str,
    pub question: String,
}

fn clause_issue(steps: &[FormStep], earlier: &[&FormQuestion], question: &str, operator: Operator, value: Option<&DslValue>) -> Option<&'static str> {
    let Some(source) = questions(steps).find(|candidate| candidate.id == question) else { return Some("missing-question"); };
    if !earlier.iter().any(|candidate| candidate.id == question) { return Some(if matches!(source.kind.as_str(), "note" | "image") { "operator-mismatch" } else { "later-question" }); }
    if !operators_for(&source.kind).contains(&operator) { return Some("operator-mismatch"); }
    if !operator.takes_value() { return None; }
    let control = value_control(&source.kind);
    match value {
        Some(value) if fits(control, value) => (!value_fits(source, value)).then_some("missing-option"),
        _ => Some("value-mismatch"),
    }
}

fn join_path(path: &str, index: usize) -> String { if path.is_empty() { index.to_string() } else { format!("{path}/{index}") } }

fn collect_issues(rule: &Rule, path: &str, steps: &[FormStep], earlier: &[&FormQuestion], issues: &mut Vec<ConditionIssue>) {
    match rule {
        Rule::Group { items, .. } => for (index, item) in items.iter().enumerate() { collect_issues(item, &join_path(path, index), steps, earlier, issues); },
        Rule::Custom(_) => issues.push(ConditionIssue { path: path.into(), code: "unsupported", question: String::new() }),
        Rule::Clause { question, operator, value } => if let Some(code) = clause_issue(steps, earlier, question, *operator, value.as_ref()) {
            issues.push(ConditionIssue { path: path.into(), code, question: question.clone() });
        },
    }
}

/// 🩺️ Every rule of the target's condition that no longer means what it says.
pub fn condition_issues(steps: &[FormStep], target: ConditionTarget<'_>) -> Vec<ConditionIssue> {
    let mut issues = Vec::new();
    if let Some(expr) = target_condition(steps, target) { collect_issues(&parse_rule(expr), "", steps, &earlier_questions(steps, target), &mut issues); }
    issues
}

fn indices(path: &str) -> Result<Vec<usize>, String> {
    if path.is_empty() { return Ok(Vec::new()); }
    let parts: Vec<usize> = path.split('/').map(|part| {
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) { return Err("invalid-path".to_string()); }
        part.parse().map_err(|_| "invalid-path".to_string())
    }).collect::<Result<_, _>>()?;
    if parts.len() > MAX_RULE_DEPTH { return Err("invalid-path".into()); }
    Ok(parts)
}

fn node<'a>(rule: &'a mut Rule, path: &[usize]) -> Result<&'a mut Rule, String> {
    let Some((&index, rest)) = path.split_first() else { return Ok(rule); };
    match rule {
        Rule::Group { items, .. } => node(items.get_mut(index).ok_or("invalid-path")?, rest),
        _ => Err("invalid-path".into()),
    }
}

/// ➖️ Removes the node at `path`; a group left without rules goes with it.
fn remove(rule: Rule, path: &[usize]) -> Result<Option<Rule>, String> {
    let Some((&index, rest)) = path.split_first() else { return Ok(None); };
    let Rule::Group { any, mut items } = rule else { return Err("invalid-path".into()); };
    if index >= items.len() { return Err("invalid-path".into()); }
    let child = items.remove(index);
    if let Some(child) = remove(child, rest)? { items.insert(index, child); }
    Ok((!items.is_empty()).then_some(Rule::Group { any, items }))
}

fn coerce(question: &FormQuestion, value: &Value) -> Result<DslValue, String> {
    let parsed = match value_control(&question.kind) {
        ValueControl::Number => value.as_f64().or_else(|| value.as_str().and_then(|text| text.trim().parse().ok())).filter(|number| number.is_finite()).map(number),
        ValueControl::Boolean => value.as_bool().or_else(|| match value.as_str() { Some("true") => Some(true), Some("false") => Some(false), _ => None }).map(DslValue::Bool),
        ValueControl::None => None,
        _ => value.as_str().map(|text| DslValue::String(text.into())),
    };
    parsed.filter(|parsed| value_fits(question, parsed)).ok_or_else(|| "invalid-value".into())
}

/// 🧭️ Applies one rule edit to the target's condition; `None` means always shown. Actions: `add`, `addGroup`, `remove`,
/// `mode`, `question`, `operator`, `value`, `repair`, `clear`; `path` names a rule by child indexes, `""` is the root.
pub fn patch_condition(steps: &[FormStep], target: ConditionTarget<'_>, path: &str, action: &str, value: &Value) -> Result<Option<FormExpr>, String> {
    let at = indices(path)?;
    let current = target_condition(steps, target);
    if action == "clear" { return Ok(None); }
    let earlier = earlier_questions(steps, target);
    let source = |id: &str| earlier.iter().copied().find(|question| question.id == id).ok_or_else(|| "unknown-question".to_string());
    let fresh = || earlier.last().map(|question| seeded(question, None, None)).ok_or_else(|| "no-earlier-question".to_string());
    let text = || value.as_str().ok_or_else(|| "invalid-value".to_string());
    let Some(expr) = current else {
        return match action { "add" | "addGroup" if at.is_empty() => Ok(Some(rule_expr(&fresh()?))), _ => Err("invalid-path".into()) };
    };
    let mut root = parse_rule(expr);
    let next = match action {
        "remove" => remove(root, &at)?,
        "add" | "addGroup" => {
            let added = fresh()?;
            let slot = node(&mut root, &at)?;
            let parent_any = matches!(slot, Rule::Group { any: true, .. });
            let added = if action == "add" { added } else { Rule::Group { any: !parent_any, items: vec![added] } };
            match slot {
                Rule::Group { items, .. } => items.push(added),
                leaf if at.is_empty() => *leaf = Rule::Group { any: false, items: vec![leaf.clone(), added] },
                _ => return Err("invalid-path".into()),
            }
            Some(root)
        }
        "mode" => {
            let any = match text()? { "all" => false, "any" => true, _ => return Err("invalid-value".into()) };
            let Rule::Group { any: mode, .. } = node(&mut root, &at)? else { return Err("invalid-condition-edit".into()); };
            *mode = any;
            Some(root)
        }
        "question" | "operator" | "value" => {
            let slot = node(&mut root, &at)?;
            let Rule::Clause { question, operator, value: held } = slot.clone() else { return Err("invalid-condition-edit".into()); };
            *slot = match action {
                "question" => seeded(source(text()?)?, Some(operator), held),
                "operator" => {
                    let chosen = Operator::from_id(text()?).ok_or("invalid-value")?;
                    let source = source(&question)?;
                    if !operators_for(&source.kind).contains(&chosen) { return Err("invalid-value".into()); }
                    seeded(source, Some(chosen), held)
                }
                _ => {
                    if !operator.takes_value() { return Err("invalid-condition-edit".into()); }
                    clause(question.clone(), operator, Some(coerce(source(&question)?, value)?))
                }
            };
            Some(root)
        }
        "repair" => {
            let slot = node(&mut root, &at)?;
            let code = match slot {
                Rule::Custom(_) => Some("unsupported"),
                Rule::Clause { question, operator, value } => clause_issue(steps, &earlier, question, *operator, value.as_ref()),
                Rule::Group { .. } => None,
            };
            match (code, slot.clone()) {
                (None, _) => Some(root),
                (Some("operator-mismatch" | "value-mismatch" | "missing-option"), Rule::Clause { question, operator, .. }) if source(&question).is_ok() => {
                    let repaired = seeded(source(&question)?, Some(operator), None);
                    if matches!(&repaired, Rule::Clause { operator, value: None, .. } if operator.takes_value()) { remove(root, &at)? } else { *slot = repaired; Some(root) }
                }
                _ => remove(root, &at)?,
            }
        }
        _ => return Err("invalid-condition-edit".into()),
    };
    Ok(next.as_ref().map(rule_expr))
}

/// 🔢️ A compared value as a person reads it: the option's label, yes or no, or quoted text.
fn value_text(source: Option<&FormQuestion>, value: &DslValue, german: bool) -> String {
    let quoted = |text: &str| if german { format!("„{text}“") } else { format!("“{text}”") };
    match value {
        DslValue::Bool(true) => if german { "Ja" } else { "Yes" }.into(),
        DslValue::Bool(false) => if german { "Nein" } else { "No" }.into(),
        DslValue::Number(_) => value.as_f64().map(|number| format!("{number}")).unwrap_or_default(),
        DslValue::String(text) => match source.map(|source| (source, value_control(&source.kind))) {
            Some((source, ValueControl::Option)) => quoted(source.options.iter().flatten().find(|option| option.value == *text).map_or(text, |option| &option.label)),
            Some((_, ValueControl::Date | ValueControl::Time | ValueControl::DateTime)) => text.clone(),
            _ => quoted(text),
        },
        _ => if german { "leer" } else { "empty" }.into(),
    }
}

/// 🗣️ One rule without the leading "Shown when"; nested groups are parenthesised.
pub fn rule_phrase(steps: &[FormStep], rule: &Rule, german: bool) -> String {
    match rule {
        Rule::Custom(_) => if german { "eine nicht darstellbare Regel gilt" } else { "a rule that cannot be shown holds" }.into(),
        Rule::Group { any, items } => {
            if items.is_empty() { return match (any, german) { (false, false) => "always", (false, true) => "immer", (true, false) => "never", (true, true) => "nie" }.into(); }
            let join = match (any, german) { (false, false) => " and ", (false, true) => " und ", (true, false) => " or ", (true, true) => " oder " };
            items.iter().map(|item| {
                let phrase = rule_phrase(steps, item, german);
                if matches!(item, Rule::Group { items, .. } if items.len() > 1) { format!("({phrase})") } else { phrase }
            }).collect::<Vec<_>>().join(join)
        }
        Rule::Clause { question, operator, value } => {
            let source = questions(steps).find(|candidate| candidate.id == *question);
            let subject = match source {
                Some(source) => if german { format!("„{}“", source.label) } else { format!("“{}”", source.label) },
                None => if german { "eine gelöschte Frage" } else { "a deleted question" }.into(),
            };
            let value = value.as_ref().filter(|_| operator.takes_value()).map(|value| format!(" {}", value_text(source, value, german))).unwrap_or_default();
            format!("{subject} {}{value}", operator.verb(german))
        }
    }
}

/// 📜️ The whole condition as one sentence.
pub fn condition_sentence(steps: &[FormStep], condition: Option<&FormExpr>, german: bool) -> String {
    let Some(condition) = condition else { return if german { "Wird immer angezeigt." } else { "Always shown." }.into(); };
    let phrase = rule_phrase(steps, &parse_rule(condition), german);
    if german { format!("Angezeigt, wenn {phrase}.") } else { format!("Shown when {phrase}.") }
}

fn rename_in(expr: &mut FormExpr, question: &str, old: &str, new: &str) -> bool {
    match expr {
        FormExpr::Eq { left, right } if matches!((&**right, &**left), (FormExpr::Var { name }, FormExpr::Const { value }) if name == question && value.as_str() == Some(old)) => {
            **left = FormExpr::Const { value: DslValue::String(new.into()) };
            true
        }
        FormExpr::Eq { left, right } | FormExpr::Contains { left, right } => {
            let compared = matches!((&**left, &**right), (FormExpr::Var { name }, FormExpr::Const { value }) if name == question && value.as_str() == Some(old));
            if compared { **right = FormExpr::Const { value: DslValue::String(new.into()) }; true } else { rename_in(left, question, old, new) | rename_in(right, question, old, new) }
        }
        FormExpr::Greater { left, right } | FormExpr::Less { left, right } => rename_in(left, question, old, new) | rename_in(right, question, old, new),
        FormExpr::And { items } | FormExpr::Or { items } => items.iter_mut().fold(false, |changed, item| rename_in(item, question, old, new) | changed),
        FormExpr::Truthy { expr } | FormExpr::Not { expr } => rename_in(expr, question, old, new),
        FormExpr::Add { left, right } | FormExpr::Subtract { left, right } | FormExpr::Multiply { left, right } | FormExpr::Divide { left, right } => rename_in(left, question, old, new) | rename_in(right, question, old, new),
        FormExpr::Concat { items } => items.iter_mut().fold(false, |changed, item| rename_in(item, question, old, new) | changed),
        FormExpr::Const { .. } | FormExpr::Var { .. } => false,
    }
}

/// 🔁️ The conditions that compare `question_id` with the option `old`, rewritten to `new`: the command records them in
/// the same edit as the rename.
pub fn renamed_option_conditions<'a>(steps: &'a [FormStep], question_id: &str, old: &str, new: &str) -> Vec<(ConditionTarget<'a>, FormExpr)> {
    let targets = steps.iter().flat_map(|step| std::iter::once((ConditionTarget::Step(&step.id), &step.condition)).chain(step.blocks.iter().map(|question| (ConditionTarget::Question(&question.id), &question.condition))));
    targets.filter_map(|(target, condition)| {
        let mut next = condition.clone()?;
        rename_in(&mut next, question_id, old, new).then_some((target, next))
    }).collect()
}
