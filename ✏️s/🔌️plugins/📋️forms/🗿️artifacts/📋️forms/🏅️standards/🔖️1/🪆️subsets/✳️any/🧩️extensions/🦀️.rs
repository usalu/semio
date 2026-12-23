//! 🧩️ Exact authored context passed to a question extension.
use crate::FormQuestion;
use semio_framework_pack_json::{Object, Value};

/// 🪟️ Authoring changes the definition; answering addresses one concrete Fill Form window.
#[derive(Clone, Copy, Debug)]
pub enum ExtensionSurface<'a> {
    Blueprint,
    Try { window_id: &'a str, window_kind_id: &'a str },
    View,
}

/// 🎨️ Carries the selected fixture and preserves explicit answers, including null.
pub fn render_payload(question: &FormQuestion, values: &Object, controller_id: &str, surface: ExtensionSurface<'_>, interactive: bool) -> Value {
    let mut payload = Object::new();
    if let Some(fixture) = &question.example_id { payload.insert("exampleId", Value::from(fixture.clone())); }
    payload.insert("params", values.get(&question.id).cloned().or_else(|| question.params.as_ref().map(crate::standards::v1::subsets::any::io::text::snapshot::dsl_to_value)).unwrap_or_else(|| Value::Object(Object::new())));
    payload.insert("authoredParams", question.params.as_ref().map(crate::standards::v1::subsets::any::io::text::snapshot::dsl_to_value).unwrap_or_else(|| Value::Object(Object::new())));
    payload.insert("questionId", Value::from(question.id.clone()));
    payload.insert("controllerId", Value::from(controller_id));
    match surface {
        ExtensionSurface::Blueprint => { payload.insert("surface", Value::from("blueprint")); }
        ExtensionSurface::View => { payload.insert("surface", Value::from("try")); }
        ExtensionSurface::Try { window_id, window_kind_id } => {
            payload.insert("surface", Value::from("try"));
            payload.insert("windowId", Value::from(window_id));
            payload.insert("windowKindId", Value::from(window_kind_id));
        }
    }
    payload.insert("interactive", Value::from(interactive));
    Value::Object(payload)
}



/// 🗂️ Schema-owned provider metadata for every contributed question kind; `🧬️schema/🔣️contribution.json` and `📓️contributing.md` define it.
#[derive(Clone, Debug, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionKindContribution {
    pub app_id: String,
    pub question_kind: String,
    pub label: semio_ui_locale::LocalizedLabel,
    pub icon_id: String,
    pub params_body_key: String,
    pub preview_body_key: String,
    pub default_value_json: Option<String>,
}

use semio_framework_manifest_contribution::ProgramContributionEntry;
use semio_plugin::{PluginAssemblyError, UiAssemblyResult};
use semio_ui_contract::{Label, UiText, UiValue, UiMapBuilder};

fn ui_admit<T,E>(value: Result<T,E>) -> UiAssemblyResult<T> { value.map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "question extension admission failed")) }
fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<Label> { ui_admit(Label::try_from(value.as_ref())) }
fn ui_text_value(value: impl AsRef<str>) -> UiAssemblyResult<UiText> { UiText::try_from_str(value.as_ref()).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "question extension text admission failed")) }
fn ui_value_text(value: impl AsRef<str>) -> UiAssemblyResult<UiValue> { Ok(UiValue::Text(ui_text_value(value)?)) }
fn ui_value_map<const N: usize>(mut entries: [(&str, UiValue); N]) -> UiAssemblyResult<UiValue> {
    entries.sort_unstable_by(|a,b| a.0.cmp(b.0));
    let mut map = UiMapBuilder::try_new().ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "question extension map admission failed"))?;
    for (key,value) in entries { ui_admit(map.push(key.to_owned(),value))?; }
    Ok(UiValue::Map(map.finish()))
}
pub const FORMS_QUESTION_KIND_TOPIC: &str = "forms.questionKind";

/// 🚨️ Why a contribution is not offered as authored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionKindProblemCode {
    Invalid,
    Reserved,
    Duplicate,
}

impl QuestionKindProblemCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Invalid => "invalid",
            Self::Reserved => "reserved",
            Self::Duplicate => "duplicate",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionKindProblem {
    pub code: QuestionKindProblemCode,
    pub plugin_id: String,
    pub question_kind: Option<String>,
    pub winner: Option<String>,
}

#[derive(Clone, Debug)]
pub struct RegisteredQuestionKind {
    pub plugin_id: String,
    pub contribution: QuestionKindContribution,
}

#[derive(Clone, Debug, Default)]
pub struct QuestionKindRegistry {
    pub kinds: Vec<RegisteredQuestionKind>,
    pub problems: Vec<QuestionKindProblem>,
}

impl QuestionKindRegistry {
    pub fn find(&self, kind: &str) -> Option<&RegisteredQuestionKind> {
        self.kinds.iter().find(|row| row.contribution.question_kind == kind)
    }
}

fn decode_contribution(topic_contribution: &semio_plugin::TopicContribution) -> Option<QuestionKindContribution> {
    let contribution = topic_contribution.decode::<QuestionKindContribution>().ok()?;
    let label = &contribution.label;
    let filled = [&contribution.app_id, &contribution.question_kind, &contribution.icon_id, &contribution.params_body_key, &contribution.preview_body_key].iter().all(|text| !text.is_empty());
    let labelled = [semio_ui_locale::Terminology::Native, semio_ui_locale::Terminology::Reuse].iter().all(|terminology| [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De].iter().all(|locale| !label.resolve(*terminology, *locale).is_empty()));
    let defaulted = contribution.default_value_json.as_deref().is_none_or(|source| matches!(semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject), Ok(Value::Object(_))));
    (filled && labelled && defaulted).then_some(contribution)
}

/// 🗂️ Every usable contributed kind and every refused contribution, independent of the order the host pushed them in: the lowest plugin id owns a kind.
pub fn question_kind_registry(contributions: &[ProgramContributionEntry]) -> QuestionKindRegistry {
    let mut ordered: Vec<_> = contributions.iter().filter_map(|entry| entry.topic_contribution.as_ref().filter(|topic| topic.topic == FORMS_QUESTION_KIND_TOPIC).map(|topic| (entry.plugin_id.as_str(), topic))).collect();
    ordered.sort_by_key(|(plugin_id, _)| *plugin_id);
    let mut registry = QuestionKindRegistry::default();
    for (position, (plugin_id, topic)) in ordered.iter().enumerate() {
        if ordered[..position].iter().any(|(earlier, seen)| earlier == plugin_id && seen.payload == topic.payload) {
            continue;
        }
        let problem = |code, question_kind: Option<String>, winner: Option<String>| QuestionKindProblem { code, plugin_id: plugin_id.to_string(), question_kind, winner };
        let Some(contribution) = decode_contribution(topic) else {
            let kind = topic.payload.get("questionKind").and_then(semio_framework_value::DslValue::as_str).filter(|kind| !kind.is_empty()).map(str::to_owned);
            registry.problems.push(problem(QuestionKindProblemCode::Invalid, kind, None));
            continue;
        };
        let kind = contribution.question_kind.clone();
        if !crate::playbook::is_extension_block_kind(&kind) {
            registry.problems.push(problem(QuestionKindProblemCode::Reserved, Some(kind), None));
        } else if let Some(winner) = registry.find(&kind).map(|row| row.plugin_id.clone()) {
            registry.problems.push(problem(QuestionKindProblemCode::Duplicate, Some(kind), Some(winner)));
        } else {
            registry.kinds.push(RegisteredQuestionKind { plugin_id: plugin_id.to_string(), contribution });
        }
    }
    registry
}

/// 🧩️ Renders a contributed (extension) question kind as a pair of external slots (params editor +
/// preview), or an "Extension unavailable" diagnostic when no contribution is registered for it. Shared
/// by the try wizard and the inspection panel's kind-specific editor fields.
pub fn render_extension_question(question: &FormQuestion, values: &Object, contributions: &[ProgramContributionEntry], controller_id: &str, surface: ExtensionSurface<'_>, interactive: bool, unavailable_label: &str) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_ui_contract::{self as ui, Buildable, HasBase, HasChildren};
    let key = format!("{}.extension", question.id);
    let registry = question_kind_registry(contributions);
    let Some(RegisteredQuestionKind { plugin_id, contribution: route }) = registry.find(&question.kind) else {
        return ui_admit(ui_admit(ui::text(ui_label(format!("{}: {}", unavailable_label, question.kind))?).try_id(&key))?.try_build());
    };
    let mut authored = question.clone();
    if authored.params.is_none() {
        authored.params = route.default_value_json.as_deref().and_then(|source| semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()).map(|value| crate::standards::v1::subsets::any::io::text::snapshot::value_to_dsl(&value));
    }
    let payload = render_payload(&authored, values, controller_id, surface, interactive).to_string();
    let mut column = ui_admit(ui::column().try_id(&key))?;
    for body_key in [&route.params_body_key, &route.preview_body_key] {
        let props = ui_value_map([("bodyKey", ui_value_text(body_key)?), ("paramsJsonChunks", ui_admit(ui::UiValue::try_text_chunks(&payload, 65_536))?)])?;
        let slot = ui_admit(ui::extension(ui_text_value(format!("{plugin_id}/{}", route.app_id))?).props(props).try_id(format!("{}.{}", question.id, body_key)))?;
        column = ui_admit(column.try_child(slot))?;
    }
    ui_admit(column.try_build())
}

