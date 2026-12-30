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
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub link_label: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub link_url: Option<String>,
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
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub show_answers: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub opens_at: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub closes_at: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub shuffle_questions: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub shuffle_options: Option<bool>,
}

/// 🕛️ The instant `YYYY-MM-DDTHH:MM` names, in epoch milliseconds; a schedule is read as UTC, so every respondent shares it.
pub fn schedule_instant(value: &str) -> Option<i64> {
    if !is_temporal("dateTime", value) { return None; }
    let part = |from: usize, to: usize| value[from..to].parse::<i64>().unwrap_or(0);
    let (year, month, day) = (part(0, 4), part(5, 7), part(8, 10));
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468;
    Some(((days * 24 + part(11, 13)) * 60 + part(14, 16)) * 60_000)
}

/// 📅️ Whether the form takes answers at one instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormsSchedule {
    Open,
    Upcoming,
    Ended,
}

/// ⏳️ The form opens at `opensAt` and takes no more answers from `closesAt` on.
pub fn schedule(settings: Option<&FormsSettings>, now_millis: u64) -> FormsSchedule {
    let now = i64::try_from(now_millis).unwrap_or(i64::MAX);
    let instant = |value: Option<&String>| value.and_then(|value| schedule_instant(value));
    if instant(settings.and_then(|settings| settings.opens_at.as_ref())).is_some_and(|opens| now < opens) { return FormsSchedule::Upcoming; }
    if instant(settings.and_then(|settings| settings.closes_at.as_ref())).is_some_and(|closes| now >= closes) { return FormsSchedule::Ended; }
    FormsSchedule::Open
}

/// 🚧️ Why the answering settings are refused.
pub fn settings_refusal(settings: &FormsSettings) -> Option<&'static str> {
    let times = [settings.opens_at.as_deref(), settings.closes_at.as_deref()];
    if times.iter().flatten().any(|value| schedule_instant(value).is_none()) { return Some("opening or closing time is not YYYY-MM-DDTHH:MM"); }
    if times[0].zip(times[1]).is_some_and(|(opens, closes)| schedule_instant(opens) >= schedule_instant(closes)) { return Some("the form would close before it opens"); }
    None
}

/// 🔒️ Whether a thank-you link leads to an `https` address.
pub fn is_thanks_link(address: &str) -> bool {
    address.starts_with("https://") && semio_ui_contract::is_external_link(address)
}

/// 🚫️ Why the thank-you page is refused.
pub fn thanks_refusal(thanks: &FormsThanks) -> Option<&'static str> {
    thanks.link_url.as_deref().is_some_and(|address| !is_thanks_link(address)).then_some("the thank-you link is not an https address")
}

/// 🏆️ The text shown when a quiz total lies within `min..=max`.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FormsResultRange {
    pub min: u32,
    pub max: u32,
    pub text: String,
}

/// 📏️ The longest data URL a theme picture may be; it travels inside the form and its link.
pub const FORMS_PICTURE_MAXIMUM_BYTES: usize = 16_384;

/// 🖼️ A raster picture carried inside the form as a data URL, with what it shows.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FormsPicture {
    pub src: String,
    pub alt: String,
}

/// 🎨️ How the form looks to respondents; every field is optional and absent means the app's own look.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FormsTheme {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub scheme: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub corners: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<FormsPicture>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<FormsPicture>,
}

/// 🛡️ Why a theme is refused: a value outside its closed set, or a picture that is not a bounded inline raster image.
pub fn theme_refusal(theme: &FormsTheme) -> Option<&'static str> {
    let outside = |value: &Option<String>, allowed: &[&str]| value.as_deref().is_some_and(|value| !allowed.contains(&value));
    if theme.accent.as_deref().is_some_and(|accent| accent.len() != 7 || !accent.starts_with('#') || !accent[1..].bytes().all(|byte| byte.is_ascii_hexdigit())) { return Some("accent colour is not #rrggbb"); }
    if outside(&theme.scheme, &["light", "dark", "auto"]) || outside(&theme.font, &["sans", "serif", "mono"]) || outside(&theme.corners, &["square", "rounded", "round"]) { return Some("unknown theme choice"); }
    let picture = |picture: &FormsPicture| picture.src.len() <= FORMS_PICTURE_MAXIMUM_BYTES && picture.alt.chars().count() <= 256 && ["png", "jpeg", "webp", "gif"].iter().any(|kind| picture.src.strip_prefix("data:image/").and_then(|rest| rest.strip_prefix(kind)).and_then(|rest| rest.strip_prefix(";base64,")).is_some_and(|data| data.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='))));
    if [&theme.cover, &theme.logo].into_iter().flatten().any(|entry| !picture(entry)) { return Some("theme picture is not an inline PNG, JPEG, WebP or GIF within the size limit"); }
    None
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
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<FormsResultRange>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<FormsTheme>,
}

impl FormsDefinition {
    /// 🪪️ Rejects ambiguous identities and invalid field constraints before persistence.
    pub fn validate(&self) -> Result<(), String> {
        self.validate_changed(|_| true)
    }

    /// 🩹️ Identities stay unique across the whole form; field constraints are checked on the pages `changed` names.
    pub fn validate_changed(&self, changed: impl Fn(&str) -> bool) -> Result<(), String> {
        if let Some(reason) = self.theme.as_ref().and_then(theme_refusal) { return Err(reason.into()); }
        if let Some(reason) = self.settings.as_ref().and_then(settings_refusal).or_else(|| self.thanks.as_ref().and_then(thanks_refusal)) { return Err(reason.into()); }
        let mut steps = std::collections::HashSet::new();
        let mut questions = std::collections::HashSet::new();
        if self.results.iter().flatten().any(|range| range.min > range.max) { return Err("invalid result range".into()); }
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
                if question.score.as_ref().is_some_and(|score| score.points == 0 || score.points > FORMS_MAX_POINTS) { return Err("invalid question points".into()); }
                if question.params.as_ref().is_some_and(|value| !matches!(value, semio_framework_value::DslValue::Object(_))) { return Err("invalid extension parameters".into()); }
            }
        }
        Ok(())
    }
}

/// 📖️ Result ranges as authored text, one `min-max: text` (or `points: text`) per line; `None` when a line is neither.
pub fn parse_result_ranges(text: &str) -> Option<Vec<FormsResultRange>> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (bounds, text) = line.split_once(':')?;
            let (min, max) = bounds.split_once('-').unwrap_or((bounds, bounds));
            let bound = |value: &str| Some(value.trim()).filter(|value| !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()))?.parse::<u32>().ok();
            let (min, max) = (bound(min)?, bound(max)?);
            let text = text.trim();
            (min <= max && !text.is_empty()).then(|| FormsResultRange { min, max, text: text.to_string() })
        })
        .collect()
}

/// ✍️ The authored text of `ranges`, read back by [`parse_result_ranges`].
pub fn result_ranges_text(ranges: &[FormsResultRange]) -> String {
    ranges.iter().map(|range| if range.min == range.max { format!("{}: {}", range.min, range.text) } else { format!("{}-{}: {}", range.min, range.max, range.text) }).collect::<Vec<_>>().join("\n")
}

/// 💯️ Whether an answer of `kind` can be right or wrong.
pub fn is_scorable(kind: &str) -> bool {
    !matches!(kind, "note" | "image" | "file" | "signature") && !crate::playbook::is_extension_block_kind(kind)
}

/// 🔤️ A choice named by its value or its label.
fn choice<'a>(choices: Option<&'a [crate::playbook::PlaybookBlockOption]>, text: &str) -> Option<&'a str> {
    let choices = choices.unwrap_or_default();
    choices.iter().find(|option| option.value == text).or_else(|| choices.iter().find(|option| option.label == text)).map(|option| option.value.as_str())
}

/// 🎯️ The correct answer an author typed, in the shape answers of the question have; empty text means none yet.
pub fn parse_correct(question: &crate::FormQuestion, text: &str) -> Option<semio_framework_value::DslValue> {
    use semio_framework_value::{DslValue, Number};
    let text = text.trim();
    if text.is_empty() { return Some(DslValue::Null); }
    let number = |text: &str| {
        let text = text.trim();
        if let Ok(number) = text.parse::<i64>() { return Some(DslValue::Number(Number::Int(number))); }
        if let Ok(number) = text.parse::<u64>() { return Some(DslValue::Number(Number::UInt(number))); }
        text.parse::<f64>().ok().filter(|number| number.is_finite()).map(|number| if number.fract() == 0.0 && number.abs() < 9.0e15 { DslValue::Number(Number::Int(number as i64)) } else { DslValue::float(number) })
    };
    let options = question.options.as_deref();
    let chosen = |text: &str| choice(options, text.trim()).map(|value| DslValue::String(value.to_string()));
    let listed = || text.split(';').filter(|part| !part.trim().is_empty());
    match question.kind.as_str() {
        "number" | "slider" | "rating" | "scale" => number(text),
        "calculated" => Some(number(text).unwrap_or_else(|| DslValue::String(text.to_string()))),
        "boolean" => match text.to_lowercase().as_str() {
            "true" | "yes" | "ja" => Some(DslValue::Bool(true)),
            "false" | "no" | "nein" => Some(DslValue::Bool(false)),
            _ => None,
        },
        "single" => chosen(text),
        "multi" | "ranking" => listed().map(chosen).collect::<Option<Vec<_>>>().map(DslValue::Array),
        "vector" => listed().map(number).collect::<Option<Vec<_>>>().map(DslValue::Array),
        "matrix" => listed()
            .map(|part| {
                let (row, value) = part.split_once('=')?;
                let row = choice(question.rows.as_deref(), row.trim())?;
                Some((row.to_string(), chosen(value)?))
            })
            .collect::<Option<Vec<_>>>()
            .map(DslValue::Object),
        _ => Some(DslValue::String(text.to_string())),
    }
}

/// ✍️ The correct answer as the text [`parse_correct`] reads; choices show their labels.
pub fn correct_text(question: &crate::FormQuestion, correct: &semio_framework_value::DslValue) -> String {
    use semio_framework_value::DslValue;
    use crate::standards::v1::subsets::any::schema::value::number_text;
    let label = |choices: Option<&[crate::playbook::PlaybookBlockOption]>, value: &str| choices.unwrap_or_default().iter().find(|option| option.value == value).map_or_else(|| value.to_string(), |option| option.label.clone());
    let options = question.options.as_deref();
    match correct {
        DslValue::Bool(flag) => flag.to_string(),
        DslValue::Number(_) => number_text(correct).unwrap_or_default(),
        DslValue::String(text) if question.kind == "single" => label(options, text),
        DslValue::String(text) => text.clone(),
        DslValue::Array(items) => items.iter().map(|item| item.as_str().map_or_else(|| number_text(item).unwrap_or_default(), |value| label(options, value))).collect::<Vec<_>>().join("; "),
        DslValue::Object(entries) => entries.iter().map(|(row, value)| format!("{}={}", label(question.rows.as_deref(), row), label(options, value.as_str().unwrap_or_default()))).collect::<Vec<_>>().join("; "),
        _ => String::new(),
    }
}

/// 💯️ Most points one question may be worth.
pub const FORMS_MAX_POINTS: u32 = 1000;

#[path = "🧮️formula/🦀️.rs"]
pub mod formula;
#[path = "🔗️references/🦀️.rs"]
pub mod references;

/// 📏️ Why a rule record contradicts itself or holds a pattern outside the owned subset.
pub fn rules_refusal(rules: &PlaybookBlockRules) -> Option<&'static str> {
    if rules.min_length.zip(rules.max_length).is_some_and(|(minimum, maximum)| minimum > maximum) { return Some("minimum length exceeds maximum length"); }
    if rules.min_selected.zip(rules.max_selected).is_some_and(|(minimum, maximum)| minimum > maximum) { return Some("minimum selection exceeds maximum selection"); }
    let ordered = |kind: &str| rules.earliest.as_deref().zip(rules.latest.as_deref()).is_some_and(|(earliest, latest)| is_temporal(kind, earliest) && is_temporal(kind, latest) && earliest > latest);
    if ["date", "time", "dateTime"].into_iter().any(ordered) { return Some("earliest is after latest"); }
    rules.pattern.as_deref().filter(|pattern| !pattern.is_empty() && compile_pattern(pattern).is_none()).map(|_| "pattern is outside the supported subset")
}
