//! 🧩️ The bundled form templates, each written once with English and German texts; the Rust twin of the sibling `🟦️.ts`.

use crate::schema::definition::FormsDefinition;
use semio_framework_pack_json::{JsonMemberPolicy, Object, Value};
use semio_ui_locale::Locale;
use std::sync::OnceLock;

/// 🗂️ Every template id with its bilingual source, in the order they are offered.
pub const TEMPLATE_SOURCES: [(&str, &str); 8] = [
    ("contact", include_str!("📇️contact/🔣️.json")),
    ("event-registration", include_str!("🎟️event-registration/🔣️.json")),
    ("customer-feedback", include_str!("⭐️customer-feedback/🔣️.json")),
    ("job-application", include_str!("💼️job-application/🔣️.json")),
    ("quiz", include_str!("❓️quiz/🔣️.json")),
    ("consent", include_str!("✍️consent/🔣️.json")),
    ("custom-box", include_str!("📦️custom-box/🔣️.json")),
    ("workshop", include_str!("🎓️workshop/🔣️.json")),
];

/// 🧩️ One template in one language: the form title and its design.
#[derive(Clone, Debug, PartialEq)]
pub struct FormsTemplate {
    pub id: &'static str,
    pub title: String,
    pub definition: FormsDefinition,
}

/// 🌐️ Replaces every `{ en, de }` text by the requested language.
pub fn localize_template(value: &Value, locale: Locale) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.iter().map(|item| localize_template(item, locale)).collect()),
        Value::Object(object) => match (object.iter().count(), object.get("en"), object.get("de")) {
            (2, Some(english), Some(german)) => match locale {
                Locale::En => english.clone(),
                Locale::De => german.clone(),
            },
            _ => Value::Object(object.iter().map(|(key, item)| (key.to_string(), localize_template(item, locale))).collect::<Object>()),
        },
        other => other.clone(),
    }
}

fn load(id: &'static str, source: &str, locale: Locale) -> FormsTemplate {
    let parsed = semio_framework_pack_json::parse(source, JsonMemberPolicy::Reject).expect("bundled Forms template is JSON");
    let localized = localize_template(&parsed, locale);
    let title = localized.get("title").and_then(Value::as_str).expect("bundled Forms template has a title").to_string();
    let definition = localized.get("definition").expect("bundled Forms template has a definition").to_string();
    FormsTemplate { id, title, definition: semio_framework_pack_json::from_json_str(&definition, JsonMemberPolicy::Reject).expect("bundled Forms template matches the form model") }
}

/// 📄️ The template `id` in the language of `locale`, decoded once.
pub fn forms_template(id: &str, locale: Locale) -> Option<&'static FormsTemplate> {
    static LOADED: [[OnceLock<FormsTemplate>; 2]; 8] = [const { [OnceLock::new(), OnceLock::new()] }; 8];
    let index = TEMPLATE_SOURCES.iter().position(|(candidate, _)| *candidate == id)?;
    let (id, source) = TEMPLATE_SOURCES[index];
    let language = match locale {
        Locale::En => 0,
        Locale::De => 1,
    };
    Some(LOADED[index][language].get_or_init(|| load(id, source, locale)))
}
