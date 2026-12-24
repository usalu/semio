//! 🧿️ What the semio hub edges of an equation share: typed refusals and loss warnings.

use semio_framework::io_schema::IoError;
use semio_framework_value::{ValueError, ValueRefusalKind};

/// 🚫️ An `InvalidValue` io refusal naming the refusing leaf.
pub(crate) fn invalid_payload(leaf: &str, message: &str) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("{leaf}: {message}")))
}

/// 🗜️ The refusal for pack bytes that do not decode.
pub(crate) fn pack_decode_refusal(leaf: &str, error: impl std::fmt::Display) -> IoError {
    invalid_payload(leaf, &format!("cannot decode the pack: {error}"))
}

/// ⚠️ A warning for one kind of information a conversion dropped.
pub(crate) fn io_warning(code: &'static str, message: &str) -> semio_framework_diagnostic::Diagnostic {
    let diagnostic = semio_framework_diagnostic::Diagnostic::error(code, semio_framework_diagnostic::TextSpan::at(1, 1), message);
    semio_framework_diagnostic::Diagnostic { severity: semio_framework_diagnostic::Severity::Warning, ..diagnostic }
}
