//! 📣️ Notices: an operation gave a result and says what it adjusted. Wire schema `🧬️schema/🔣️.json`.

use crate::{FaultCode, FaultParams};
use semio_framework_value::{DslValue, FromValue, ToValue};

/// 🗝️ The reserved key of an operator output that holds its notices; never a channel.
pub const NOTICES_KEY: &str = "$notices";
const SCHEMA_KEY: &str = "$schema";
const NOTICES: &str = "notices";
const LIST: &str = "list";

/// 🌐️ One sentence in every supported language.
#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue)]
pub struct NoticeText {
    pub en: String,
    pub de: String,
}

impl NoticeText {
    /// 🔎️ The sentence in `locale`; `None` for a language without words.
    pub fn in_locale(&self, locale: &str) -> Option<&str> {
        match locale {
            "en" => Some(&self.en),
            "de" => Some(&self.de),
            _ => None,
        }
    }
}

/// 📣️ One adjustment: a stable code, its named values and the finished sentences.
#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue)]
pub struct Notice {
    pub code: FaultCode,
    pub params: FaultParams,
    pub text: NoticeText,
}

impl Notice {
    /// 🏗️ `params` names follow [`crate::is_fault_param_name`].
    pub fn new(code: &str, params: &[(&str, String)], en: impl Into<String>, de: impl Into<String>) -> Self {
        Self { code: FaultCode::new(code), params: FaultParams(params.iter().map(|(name, value)| (name.to_string(), value.clone())).collect()), text: NoticeText { en: en.into(), de: de.into() } }
    }
}

/// 🎁️ A result together with what was adjusted to give it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Noticed<T> {
    pub value: T,
    pub notices: Vec<Notice>,
}

impl<T> Noticed<T> {
    /// 🫙️ A result that needed no adjustment.
    pub fn plain(value: T) -> Self {
        Self { value, notices: Vec::new() }
    }
    /// ➕️ The same result with one more notice.
    pub fn with(mut self, notice: Notice) -> Self {
        self.notices.push(notice);
        self
    }
    /// 🔁️ Converts the result and keeps the notices.
    pub fn map<U>(self, convert: impl FnOnce(T) -> U) -> Noticed<U> {
        Noticed { value: convert(self.value), notices: self.notices }
    }
}

/// 📍️ One notice and the item of a mapped run it belongs to, outermost list first; empty for a single run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemNotice {
    pub item: Vec<usize>,
    pub notice: Notice,
}

/// 📤️ The value an output holds under [`NOTICES_KEY`].
pub fn notices_value(notices: &[Notice]) -> DslValue {
    let entries = notices.iter().enumerate().map(|(index, notice)| (index.to_string(), notice.to_value()));
    DslValue::Object(std::iter::once((SCHEMA_KEY.to_string(), DslValue::String(NOTICES.to_string()))).chain(entries).collect())
}

/// 📥️ Every notice of the value under [`NOTICES_KEY`], in item order.
pub fn read_notices(value: &DslValue) -> Vec<ItemNotice> {
    let mut found = Vec::new();
    collect(value, &mut Vec::new(), &mut found);
    found
}

fn collect(value: &DslValue, item: &mut Vec<usize>, found: &mut Vec<ItemNotice>) {
    let DslValue::Object(entries) = value else { return };
    let Some((_, DslValue::String(schema))) = entries.iter().find(|(key, _)| key == SCHEMA_KEY) else { return };
    let mut numbered: Vec<(usize, &DslValue)> = entries.iter().filter_map(|(key, value)| Some((key.parse().ok()?, value))).collect();
    numbered.sort_by_key(|(index, _)| *index);
    for (index, value) in numbered {
        match schema.as_str() {
            NOTICES => found.extend(Notice::from_value(value.clone()).ok().map(|notice| ItemNotice { item: item.clone(), notice })),
            LIST => {
                item.push(index);
                collect(value, item, found);
                item.pop();
            }
            _ => {}
        }
    }
}

/// 🔤️ All notices as one line in `locale`, items as `[2]`; `None` without notices or words.
pub fn notice_line(notices: &[ItemNotice], locale: &str) -> Option<String> {
    let lines: Vec<String> = notices
        .iter()
        .filter_map(|found| {
            let text = found.notice.text.in_locale(locale)?;
            let item: String = found.item.iter().map(|index| format!("[{index}]")).collect();
            Some(if item.is_empty() { text.to_string() } else { format!("{item} {text}") })
        })
        .collect();
    (!lines.is_empty()).then(|| lines.join(" · "))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
