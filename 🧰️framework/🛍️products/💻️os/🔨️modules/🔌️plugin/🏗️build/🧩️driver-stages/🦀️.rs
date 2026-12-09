//! 🏗️ The pure planning of the component build driver stages: the closed describe facet and its stage graph, the component pass plan over the discovered Cargo workspaces, its admission, the snapshot, closure, describe and iterate selections and the trait boundary a later stage implements to run one Cargo pass.
//! @see 🧬️schema/🔣️.json (closed facet) and 📸️plan/🗺️pass-plan/🧬️schema/🔣️collation.json (recorded ICU collation)
//! @see 🧪️tests/🧫️fixtures/🔣️.json and 🔣️real.json (vectors recorded from the TypeScript driver stages)

#[path = "📋️contract/🦀️.rs"]
pub mod contract;
#[path = "📸️plan/🦀️.rs"]
pub mod plan;

pub use semio_plugin_describe_emitter::{Json, Text};

/// 🚫️ A refusal in both languages. `wire` is the text the TypeScript driver throws: the English message of a plain error, or `<code> <catalog>.<key> <values>` of a catalog refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal { pub wire: String, pub text: Text }

impl Refusal {
    pub fn plain(en: impl Into<String>, de: impl Into<String>) -> Self {
        let text = Text::new(en, de);
        Self { wire: text.en.clone(), text }
    }

    pub fn catalog(code: &str, key: &str, values: &Json, en: String, de: String) -> Self {
        Self { wire: format!("{code} {key} {}", values.compact()), text: Text::new(en, de) }
    }
}

/// 🛑️ Why a long step ended early: the caller cancelled it, or it was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop { Cancelled, Refused(Refusal) }

impl From<Refusal> for Stop {
    fn from(value: Refusal) -> Self { Stop::Refused(value) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
