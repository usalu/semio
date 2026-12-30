//! 🩺️ Diagnostics and edition profile of the VDI 3805 snapshot: the diagnostic record with its severity and the edition profile choice. See [`super`].

use semio_s_plugin_norm_compliance::LocalizedCopy;

/// 🩺️ Validation diagnostic with a message in English and German and its severity.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct Diagnostic {
    pub field: String,
    pub message: LocalizedCopy,
    pub severity: Severity,
}

/// ⚠️ Diagnostic severity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum Severity {
    Info,
    Warning,
    Error,
}

impl Diagnostic {
    pub fn info(field: impl Into<String>, message: LocalizedCopy) -> Self {
        Self { field: field.into(), message, severity: Severity::Info }
    }

    pub fn warning(field: impl Into<String>, message: LocalizedCopy) -> Self {
        Self { field: field.into(), message, severity: Severity::Warning }
    }

    pub fn error(field: impl Into<String>, message: LocalizedCopy) -> Self {
        Self { field: field.into(), message, severity: Severity::Error }
    }
}

/// 📅️ Edition profile selection for multi-profile sheets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum EditionProfileChoice {
    Legacy,
    Current,
}
