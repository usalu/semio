//! 🔺️ `change-block-field` — sparse diff construction: locates the question in whichever step holds it, refuses a value that
//! breaks the question's own invariants, and emits exactly the one field setting.

use crate::standards::v1::subsets::any::schema::mutations::change_block_field::mutation::{BlockField, ChangeBlockField};
use crate::schema::diff::{FormsQuestionPatch, FormsQuestionsDelta, FormsStepPatch, FormsStepsDelta};
use crate::{forms_steps, FormQuestion, FormsDiff, FormsSnapshot};

//#region 🔖️Diff
pub fn diff_change_block_field(payload: &ChangeBlockField, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> {
    let steps = forms_steps(base);
    let Some(step) = steps.iter().find(|step| step.blocks.iter().any(|block| block.id == payload.block_id)) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Question \"{}\" does not exist.", payload.block_id), [payload.block_id.clone()]);
    };
    let existing = step.blocks.iter().find(|block| block.id == payload.block_id).expect("the step holds the question");
    if payload.change.read(existing) == payload.change {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Question \"{}\" already holds that {}.", payload.block_id, payload.change.labels().0));
    }
    if payload.expected.as_ref().is_some_and(|expected| expected.read(existing) != *expected) {
        return protocol::MutationOutcome::error("mutation.target-mismatch", "It was changed elsewhere in the meantime, so nothing was overwritten.", [payload.block_id.clone()]);
    }
    if let Some((code, reason)) = refusal(existing, &payload.change) {
        return protocol::MutationOutcome::fatal(code, reason, vec![payload.block_id.clone()]);
    }
    let blocks = FormsQuestionsDelta::modification(payload.block_id.clone(), FormsQuestionPatch { kind: None, changes: vec![payload.change.clone()] });
    protocol::MutationOutcome::new(FormsDiff { steps: Some(FormsStepsDelta::modification(step.id.clone(), FormsStepPatch { blocks: Some(blocks), ..Default::default() })), ..Default::default() })
}

/// 🛡️ Why setting `change` on `existing` breaks an invariant of the field `change` sets — read from the change and the question's
/// own other bound and kind, never from an edited copy: a non-finite or inverted numeric range, a step that is not positive, a
/// default the question kind cannot answer, parameters that are no object, or an option value / vector key that is empty or repeated.
fn refusal(existing: &FormQuestion, change: &BlockField) -> Option<(&'static str, String)> {
    let finite = |value: Option<f64>| value.is_none_or(f64::is_finite);
    let (min, max) = match change {
        BlockField::Min(value) => (*value, existing.max),
        BlockField::Max(value) => (existing.min, *value),
        _ => (existing.min, existing.max),
    };
    match change {
        BlockField::Min(_) | BlockField::Max(_) if !finite(min) || !finite(max) => Some(("mutation.invariant", "a numeric bound is not a finite number".into())),
        BlockField::Min(_) | BlockField::Max(_) => min.zip(max).filter(|(min, max)| min > max).map(|(min, max)| ("mutation.invariant", format!("the minimum {min} exceeds the maximum {max}"))),
        BlockField::Step(Some(step)) if !step.is_finite() || *step <= 0.0 => Some(("mutation.invariant", format!("the step {step} is not greater than zero"))),
        BlockField::Default(Some(value)) if !default_fits(existing, value) => Some(("mutation.invariant", format!("a {} question cannot default to that value", existing.kind))),
        BlockField::Params(Some(value)) if !matches!(value, semio_framework_value::DslValue::Object(_)) => Some(("mutation.invariant", "parameters are one object".into())),
        BlockField::Options(Some(options)) => unique(options.iter().map(|option| option.value.as_str()), "option value"),
        BlockField::Rows(Some(rows)) => unique(rows.iter().map(|row| row.value.as_str()), "row value"),
        BlockField::Rules(Some(rules)) => crate::schema::definition::rules_refusal(rules).map(|reason| ("mutation.invariant", reason.to_string())),
        BlockField::Score(Some(score)) if score.points == 0 || score.points > crate::schema::definition::FORMS_MAX_POINTS => Some(("mutation.invariant", format!("a question cannot be worth {} points", score.points))),
        BlockField::Fields(Some(fields)) => unique(fields.iter().map(|field| field.key.as_str()), "vector key"),
        _ => None,
    }
}

/// 🎯️ Whether `question` can default to `value` (kinds without a typed answer accept any value).
fn default_fits(question: &FormQuestion, value: &semio_framework_value::DslValue) -> bool {
    let other = question.allow_other.unwrap_or(false);
    match question.kind.as_str() {
        "number" | "slider" | "rating" | "scale" => value.as_f64().is_some_and(f64::is_finite),
        "boolean" => value.as_bool().is_some(),
        "text" | "longText" | "date" | "color" | "email" | "url" | "phone" | "time" | "dateTime" => value.as_str().is_some(),
        "single" => value.as_str().is_some() || other && matches!(value, semio_framework_value::DslValue::Object(_)),
        "ranking" => value.as_array().is_some_and(|items| items.iter().all(|item| item.as_str().is_some())),
        "multi" => value.as_array().is_some_and(|items| items.iter().all(|item| item.as_str().is_some() || other && matches!(item, semio_framework_value::DslValue::Object(_)))),
        _ => true,
    }
}

/// 🆔️ An empty or a repeated identity among `ids`.
fn unique<'a>(ids: impl Iterator<Item = &'a str>, what: &str) -> Option<(&'static str, String)> {
    let mut seen = std::collections::HashSet::new();
    for id in ids {
        if id.is_empty() {
            return Some(("mutation.invariant", format!("an empty {what}")));
        }
        if !seen.insert(id) {
            return Some(("mutation.duplicate-id", format!("the {what} \"{id}\" is repeated")));
        }
    }
    None
}
//#endregion 🔖️Diff
