//! 🔄️ Part 5 of the ISO 16757 snapshot: the exchange process, part number rule, external media and the script limits, result and error. See [`super`].

use super::catalogue_core::IdMap;

/// 🔄️ Exchange process stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum ExchangeProcess {
    #[dsl(key = "createFromDictionary")]
    CreateFromDictionary,
    #[dsl(key = "provideCatalogue")]
    ProvideCatalogue,
    #[dsl(key = "determineProduct")]
    DetermineProduct,
    #[dsl(key = "integrateIntoSystem")]
    IntegrateIntoSystem,
    #[dsl(key = "exchangeSystemModel")]
    ExchangeSystemModel,
}

impl ExchangeProcess {
    /// 🗣️ The English and German words of the process, as the editor labels it.
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::CreateFromDictionary => ("Create from dictionary", "Aus Merkmalsverzeichnis erstellen"),
            Self::ProvideCatalogue => ("Provide catalogue", "Katalog bereitstellen"),
            Self::DetermineProduct => ("Determine product", "Produkt bestimmen"),
            Self::IntegrateIntoSystem => ("Integrate into system", "In System einbinden"),
            Self::ExchangeSystemModel => ("Exchange system model", "Systemmodell austauschen"),
        }
    }
}

/// 🔢️ Part number rule.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase"))]
#[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum PartNumberRule {
    Literal { value: String },
    Table { rows: Vec<IdMap<String>>, output_column: String },
    Script { function_id: String, source: String },
}



/// 📄️ External media reference.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct ExternalMedia {
    pub id: String,
    pub uri: String,
    pub media_type: String,
    pub checksum: Option<String>,
    pub language: Option<String>,
}

/// 🧮️ Script execution limits.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct ScriptLimits {
    pub max_steps: u32,
    pub max_recursion: u32,
    pub timeout_ms: u64,
}

impl Default for ScriptLimits {
    fn default() -> Self {
        Self { max_steps: 10_000, max_recursion: 64, timeout_ms: 50 }
    }
}

/// 📤️ Script execution result.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct ScriptResult {
    pub value: f64,
    pub diagnostics: Vec<String>,
}

/// ⚠️ Script execution error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScriptError {
    Timeout(u64),
    RecursionLimit(u32),
    StepLimit(u32),
    TooLong(usize),
    ForbiddenConstruct,
    DivisionByZero,
    InvalidExpression(String),
    MissingInput(String),
}

impl ScriptError {
    /// 🗣️ The cause in English and German, as a part of a sentence.
    pub fn words(&self) -> (String, String) {
        match self {
            Self::Timeout(milliseconds) => (format!("not finished after {milliseconds} ms"), format!("nach {milliseconds} ms nicht fertig")),
            Self::RecursionLimit(limit) => (format!("nested deeper than the limit of {limit}"), format!("tiefer verschachtelt als die Grenze von {limit}")),
            Self::StepLimit(limit) => (format!("more steps than the limit of {limit}"), format!("mehr Schritte als die Grenze von {limit}")),
            Self::TooLong(bytes) => (format!("longer than {bytes} bytes"), format!("länger als {bytes} Byte")),
            Self::ForbiddenConstruct => ("a file, network or import call".into(), "ein Datei-, Netz- oder Importaufruf".into()),
            Self::DivisionByZero => ("division by zero".into(), "Division durch null".into()),
            Self::InvalidExpression(expression) => (format!("'{expression}' is neither a number, an input nor a calculation"), format!("'{expression}' ist weder Zahl noch Eingabe noch Rechnung")),
            Self::MissingInput(input) => (format!("the input '{input}' is missing"), format!("die Eingabe '{input}' fehlt")),
        }
    }
}

impl std::fmt::Display for ScriptError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.words().0)
    }
}

impl std::error::Error for ScriptError {}
