//! 📖️ The bilingual texts and typed refusals of the commit workflow, read from the shared schema-first catalog.

use serde_json::Value;
use std::sync::LazyLock;

static CATALOG: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("commit text catalog"));

/// 🚨️ Why a commit command stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    Refused { code: &'static str, key: String, values: Vec<(String, String)> },
    Plain(String),
    Cancelled,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Refused { key, values, .. } => write!(f, "commit.{key} {values:?}"),
            Failure::Plain(text) => f.write_str(text),
            Failure::Cancelled => f.write_str("cancelled"),
        }
    }
}

/// 🧰️ The result type of every commit operation.
pub type Outcome<T> = Result<T, Failure>;

/// 🚫️ Builds a typed refusal of one catalog message.
pub fn refuse(code: &'static str, key: &str, values: &[(&str, String)]) -> Failure {
    Failure::Refused { code, key: key.to_owned(), values: values.iter().map(|(name, value)| ((*name).to_owned(), value.clone())).collect() }
}

/// 🧱️ Builds a refusal that carries an authored line instead of a catalog message.
pub fn plain(text: impl Into<String>) -> Failure {
    Failure::Plain(text.into())
}

fn template(text: &str, values: &[(String, String)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(index) = rest.find(['{', '}']) {
        out.push_str(&rest[..index]);
        let tail = &rest[index..];
        if tail.starts_with("{{") {
            out.push('{');
            rest = &tail[2..];
        } else if tail.starts_with("}}") {
            out.push('}');
            rest = &tail[2..];
        } else if let (true, Some(close)) = (tail.starts_with('{'), tail.find('}')) {
            let name = &tail[1..close];
            out.push_str(values.iter().find(|(key, _)| key == name).map_or("", |(_, value)| value.as_str()));
            rest = &tail[close + 1..];
        } else {
            out.push_str(&tail[..1]);
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    out
}

/// 🖨️ Renders one message of the catalog in a language.
pub fn text(key: &str, language: &str, values: &[(&str, String)]) -> String {
    let owned: Vec<(String, String)> = values.iter().map(|(name, value)| ((*name).to_owned(), value.clone())).collect();
    CATALOG["messages"][key][language].as_str().map_or_else(|| format!("commit.{key}"), |raw| template(raw, &owned))
}

/// 🖨️ Renders a failure in a language.
pub fn render(failure: &Failure, language: &str) -> String {
    match failure {
        Failure::Refused { key, values, .. } => {
            let borrowed: Vec<(&str, String)> = values.iter().map(|(name, value)| (name.as_str(), value.clone())).collect();
            text(key, language, &borrowed)
        }
        Failure::Plain(line) => line.clone(),
        Failure::Cancelled => text("run.cancelled", language, &[]),
    }
}

/// 🔑️ Every message key of the catalog.
pub fn keys() -> Vec<String> {
    CATALOG["messages"].as_object().map(|members| members.keys().cloned().collect()).unwrap_or_default()
}
