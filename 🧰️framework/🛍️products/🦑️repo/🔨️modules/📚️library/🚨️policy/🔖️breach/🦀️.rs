//! 🚨️ One policy finding with its English and German summary; `priority` is `high`, `medium` or `low`.
//! @see 🚨️policy/🔖️breach/🟦️.ts

/// 🚫️ A policy breach.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Breach {
    pub id: String,
    pub kind: &'static str,
    pub scope: String,
    pub priority: &'static str,
    pub summary_en: String,
    pub summary_de: String,
}

impl Breach {
    pub fn new(id: String, kind: &'static str, scope: &str, priority: &'static str, summary_en: String, summary_de: String) -> Self {
        Self { id, kind, scope: scope.to_owned(), priority, summary_en, summary_de }
    }

    /// 🗣️ The summary in the chosen language.
    pub fn summary(&self, language: &str) -> &str { if language == "de" { &self.summary_de } else { &self.summary_en } }
}
