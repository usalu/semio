//! 📨️ An immutable submission keeps the labels and kinds that accompanied its answers.

#[path = "📊️report/🦀️.rs"]
pub mod report;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FormsAnswer {
    pub question_id: String,
    pub label: String,
    pub kind: String,
    pub value: semio_framework_value::DslValue,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FormsResponse {
    pub id: String,
    pub submitted_at: u64,
    pub definition_version: String,
    pub answers: Vec<FormsAnswer>,
}

impl FormsResponse {
    /// 🪪️ Submission and answer identities must remain unambiguous after later form edits.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() || self.definition_version.is_empty() { return Err("invalid response identity".into()); }
        if self.submitted_at > 9_007_199_254_740_991 { return Err("invalid response timestamp".into()); }
        let mut ids = std::collections::HashSet::new();
        if self.answers.iter().any(|answer| answer.question_id.is_empty() || !ids.insert(&answer.question_id)) { return Err("invalid or duplicate response answer".into()); }
        Ok(())
    }
}

/// ✅️ Validates all shown answers before atomically admitting an immutable response.
pub fn prepare_response(
    definition: &crate::schema::definition::FormsDefinition,
    values: &crate::playbook::PlaybookValues,
    id: String,
    submitted_at: u64,
    definition_version: String,
) -> Result<FormsResponse, Vec<crate::schema::validation::FormsAnswerError>> {
    let effective = crate::playbook::effective_values(&definition.steps, values);
    let errors: Vec<_> = definition.steps.iter().flat_map(|step| crate::schema::validation::step_errors(step, &effective)).collect();
    if !errors.is_empty() { return Err(errors); }
    let answers = definition.steps.iter().flat_map(|step| crate::playbook::visible_blocks(step, &effective)).filter(|question| !matches!(question.kind.as_str(), "note" | "image")).map(|question| FormsAnswer {
        question_id: question.id.clone(),
        label: question.label.clone(),
        kind: question.kind.clone(),
        value: effective.get(&question.id).cloned().unwrap_or(semio_framework_value::DslValue::Null),
    }).collect();
    Ok(FormsResponse { id, submitted_at, definition_version, answers })
}

/// 🔀️ One way the form differs from the one the respondent filled in: `removed`, `changed` or `added`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct FormsAnswerDrift {
    pub question_id: String,
    pub label: String,
    pub change: String,
}

/// 🧭️ What to tell the respondent before submitting against `current` what was answered on `seen`: answers whose question
/// is gone or now hidden, answered questions that ask something else, and questions that are new.
pub fn answer_drift(seen: &crate::schema::definition::FormsDefinition, current: &crate::schema::definition::FormsDefinition, values: &crate::playbook::PlaybookValues) -> Vec<FormsAnswerDrift> {
    let effective = crate::playbook::effective_values(&current.steps, values);
    let answerable = |definition: &'_ crate::schema::definition::FormsDefinition| -> Vec<crate::FormQuestion> { definition.steps.iter().flat_map(|step| &step.blocks).filter(|question| !matches!(question.kind.as_str(), "note" | "image")).cloned().collect() };
    let before = answerable(seen);
    let after = answerable(current);
    let shown: std::collections::HashSet<&str> = current.steps.iter().flat_map(|step| crate::playbook::visible_blocks(step, &effective)).map(|question| question.id.as_str()).collect();
    let now: std::collections::HashMap<&str, &crate::FormQuestion> = after.iter().map(|question| (question.id.as_str(), question)).collect();
    let known: std::collections::HashSet<&str> = before.iter().map(|question| question.id.as_str()).collect();
    let answered_on = crate::playbook::effective_values(&seen.steps, values);
    let was_shown: std::collections::HashSet<&str> = seen.steps.iter().flat_map(|step| crate::playbook::visible_blocks(step, &answered_on)).map(|question| question.id.as_str()).collect();
    let drift = |question: &crate::FormQuestion, change: &str| FormsAnswerDrift { question_id: question.id.clone(), label: question.label.clone(), change: change.into() };
    let mut drifts = Vec::new();
    for question in &before {
        if values.get(&question.id).is_none_or(|value| crate::schema::validation::is_unanswered(question, value)) { continue; }
        match now.get(question.id.as_str()) {
            Some(next) if shown.contains(question.id.as_str()) => if asks_something_else(question, next) { drifts.push(drift(next, "changed")); },
            None => drifts.push(drift(question, "removed")),
            Some(_) => if was_shown.contains(question.id.as_str()) { drifts.push(drift(question, "removed")); },
        }
    }
    drifts.extend(after.iter().filter(|question| !known.contains(question.id.as_str()) && shown.contains(question.id.as_str())).map(|question| drift(question, "added")));
    drifts
}

/// ⚖️ Whether an answer to `before` may mean something else as an answer to `after`.
fn asks_something_else(before: &crate::FormQuestion, after: &crate::FormQuestion) -> bool {
    before.kind != after.kind || before.label != after.label || before.required != after.required || before.options != after.options || before.rows != after.rows || before.rules != after.rules || before.allow_other != after.allow_other || before.min != after.min || before.max != after.max || before.step != after.step || before.unit != after.unit || before.fields != after.fields
}
