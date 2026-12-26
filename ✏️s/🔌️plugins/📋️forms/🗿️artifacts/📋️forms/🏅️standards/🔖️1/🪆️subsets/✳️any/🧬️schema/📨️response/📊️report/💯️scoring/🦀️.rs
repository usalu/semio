//! 💯️ Quiz scoring: all or nothing per scored question, the total and the result text of its range. Only the answers a response
//! holds count, so hidden questions contribute nothing. The TypeScript twin `🟦️.ts` runs the same fixtures.

use crate::schema::definition::FormsDefinition;
use crate::schema::response::FormsAnswer;
use semio_framework_value::DslValue;
use crate::standards::v1::subsets::any::schema::value::number_order;
use semio_framework_value::Number;
use std::collections::HashMap;

/// 🏅️ What one response reached.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct FormsScore {
    pub points: u32,
    pub maximum: u32,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// ✅️ How one scored question of a response came out.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct FormsQuestionResult {
    pub question_id: String,
    pub correct: bool,
}

fn folded(text: &str) -> String {
    text.trim().to_lowercase()
}

fn equal(left: &DslValue, right: &DslValue) -> bool {
    match (left, right) {
        (DslValue::Number(left), DslValue::Number(right)) => !matches!(left, Number::Float(value) if value.is_nan()) && !matches!(right, Number::Float(value) if value.is_nan()) && number_order(*left, *right).is_eq(),
        (DslValue::Array(left), DslValue::Array(right)) => left.len() == right.len() && left.iter().zip(right).all(|(left, right)| equal(left, right)),
        (DslValue::Object(left), DslValue::Object(right)) => left.len() == right.len() && left.iter().all(|(name, value)| right.iter().any(|(other, expected)| name == other && equal(value, expected))),
        _ => left == right,
    }
}

/// ✅️ Whether `value` is the correct answer of a question of `kind`: text ignores case and outer space, a selection ignores order.
pub fn is_correct(kind: &str, correct: &DslValue, value: &DslValue) -> bool {
    match (kind, correct, value) {
        (_, DslValue::Null, _) | (_, _, DslValue::Null) => false,
        ("text" | "longText" | "email" | "url" | "phone" | "calculated", DslValue::String(correct), DslValue::String(value)) => folded(correct) == folded(value),
        ("multi", DslValue::Array(correct), DslValue::Array(value)) => correct.len() == value.len() && correct.iter().all(|item| value.iter().any(|other| equal(item, other))),
        _ => equal(correct, value),
    }
}

fn answer_index(answers: &[FormsAnswer]) -> HashMap<&str, &FormsAnswer> {
    let mut index = HashMap::with_capacity(answers.len());
    for answer in answers { index.entry(answer.question_id.as_str()).or_insert(answer); }
    index
}

/// 🏅️ The score of one response against the current definition; `None` when no question it answers or was shown is scored.
pub fn score(definition: &FormsDefinition, answers: &[FormsAnswer]) -> Option<FormsScore> {
    let answers = answer_index(answers);
    let (mut points, mut maximum, mut scored) = (0u32, 0u32, false);
    for question in definition.steps.iter().flat_map(|step| &step.blocks) {
        let Some(rule) = &question.score else { continue };
        if rule.correct == DslValue::Null { continue; }
        let Some(answer) = answers.get(question.id.as_str()) else { continue };
        scored = true;
        maximum = maximum.saturating_add(rule.points);
        if is_correct(&question.kind, &rule.correct, &answer.value) { points = points.saturating_add(rule.points); }
    }
    let result = definition.results.iter().flatten().find(|range| (range.min..=range.max).contains(&points)).map(|range| range.text.clone());
    scored.then_some(FormsScore { points, maximum, result })
}

/// 📋️ Right or wrong per scored question the response answers or was shown, in form order; a question without a correct answer
/// yet is left out.
pub fn question_results(definition: &FormsDefinition, answers: &[FormsAnswer]) -> Vec<FormsQuestionResult> {
    let answers = answer_index(answers);
    definition
        .steps
        .iter()
        .flat_map(|step| &step.blocks)
        .filter_map(|question| {
            let rule = question.score.as_ref().filter(|rule| rule.correct != DslValue::Null)?;
            let answer = answers.get(question.id.as_str())?;
            Some(FormsQuestionResult { question_id: question.id.clone(), correct: is_correct(&question.kind, &rule.correct, &answer.value) })
        })
        .collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
