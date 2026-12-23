//! 📝️ The authoritative, durable form definition shared by authoring and answering.
use crate::FormStep;
use crate::playbook::PlaybookBlockRules;
use crate::schema::validation::{is_temporal, pattern::compile_pattern};

/// 👋️ The page shown before the first step.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FormsWelcome {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub button: Option<String>,
}

/// 🙏️ The page shown after a submission.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FormsThanks {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// ⚙️ How the form is answered.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FormsSettings {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub submit_label: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub show_progress: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub response_limit: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct FormsDefinition {
    pub steps: Vec<FormStep>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub welcome: Option<FormsWelcome>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub thanks: Option<FormsThanks>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<FormsSettings>,
}

impl FormsDefinition {
    /// 🪪️ Rejects ambiguous identities and invalid field constraints before persistence.
    pub fn validate(&self) -> Result<(), String> {
        self.validate_changed(|_| true)
    }

    /// 🩹️ Identities stay unique across the whole form; field constraints are checked on the pages `changed` names.
    pub fn validate_changed(&self, changed: impl Fn(&str) -> bool) -> Result<(), String> {
        let mut steps = std::collections::HashSet::new();
        let mut questions = std::collections::HashSet::new();
        for step in &self.steps {
            if step.id.is_empty() || !steps.insert(&step.id) { return Err("invalid or duplicate step id".into()); }
            let check = changed(&step.id);
            for question in &step.blocks {
                if question.id.is_empty() || !questions.insert(&question.id) || question.kind.trim().is_empty() { return Err("invalid or duplicate question id or kind".into()); }
                if !check { continue; }
                if [question.min, question.max, question.step].into_iter().flatten().any(|value| !value.is_finite()) || question.min.zip(question.max).is_some_and(|(min, max)| min > max) || question.step.is_some_and(|step| step <= 0.0) { return Err("invalid question range".into()); }
                let mut options = std::collections::HashSet::new();
                if question.options.iter().flatten().any(|option| option.value.is_empty() || !options.insert(&option.value)) { return Err("invalid or duplicate option value".into()); }
                let mut fields = std::collections::HashSet::new();
                if question.fields.iter().flatten().any(|field| field.key.is_empty() || !fields.insert(&field.key) || field.value.is_some_and(|value| !value.is_finite())) { return Err("invalid or duplicate vector field".into()); }
                let mut rows = std::collections::HashSet::new();
                if question.rows.iter().flatten().any(|row| row.value.is_empty() || !rows.insert(&row.value)) { return Err("invalid or duplicate row value".into()); }
                if let Some(reason) = question.rules.as_ref().and_then(rules_refusal) { return Err(reason.into()); }
                if question.params.as_ref().is_some_and(|value| !matches!(value, semio_framework_value::DslValue::Object(_))) { return Err("invalid extension parameters".into()); }
            }
        }
        Ok(())
    }
}

/// 📏️ Why a rule record contradicts itself or holds a pattern outside the owned subset.
pub fn rules_refusal(rules: &PlaybookBlockRules) -> Option<&'static str> {
    if rules.min_length.zip(rules.max_length).is_some_and(|(minimum, maximum)| minimum > maximum) { return Some("minimum length exceeds maximum length"); }
    if rules.min_selected.zip(rules.max_selected).is_some_and(|(minimum, maximum)| minimum > maximum) { return Some("minimum selection exceeds maximum selection"); }
    let ordered = |kind: &str| rules.earliest.as_deref().zip(rules.latest.as_deref()).is_some_and(|(earliest, latest)| is_temporal(kind, earliest) && is_temporal(kind, latest) && earliest > latest);
    if ["date", "time", "dateTime"].into_iter().any(ordered) { return Some("earliest is after latest"); }
    rules.pattern.as_deref().filter(|pattern| !pattern.is_empty() && compile_pattern(pattern).is_none()).map(|_| "pattern is outside the supported subset")
}
