use semio_framework_schema_validator::{OwnedJsonSchemaValidator, SchemaError, ValidationControl};
use serde_json::Value;

pub(super) enum Error {
    Cancelled,
    Incomplete(usize),
    Invalid,
    IdentityMismatch,
    TooLarge(usize),
    ValidatorUnavailable,
}

pub(super) struct Diagnostic {
    pub code: &'static str,
    pub message: &'static str,
    pub omitted_bytes: Option<usize>,
}

impl Error {
    pub(super) fn diagnostic(self) -> Option<Diagnostic> {
        let (code, message, omitted_bytes) = match self {
            Self::Cancelled => return None,
            Self::Incomplete(bytes) => ("incomplete-output", "The report exceeded the output capture limit. / Der Bericht hat das Ausgabelimit überschritten.", Some(bytes)),
            Self::Invalid => ("invalid-output-contract", "Repo returned a report that does not match its contract. / Repo hat einen Bericht ausgegeben, der nicht seinem Vertrag entspricht.", None),
            Self::IdentityMismatch => ("output-identity-mismatch", "The receipt refers to a different task or action key. / Der Beleg gehört zu einem anderen Task oder Aktionsschlüssel.", None),
            Self::TooLarge(bytes) => ("output-too-large", "The report exceeds the MCP data limit. / Der Bericht überschreitet das MCP-Datenlimit.", Some(bytes)),
            Self::ValidatorUnavailable => ("output-validator-unavailable", "Repo could not load the report contract. / Repo konnte den Berichtsvertrag nicht laden.", None),
        };
        Some(Diagnostic { code, message, omitted_bytes })
    }
}

/// 🧾️ Decodes a complete report under its authored domain contract and inline budget.
pub(super) fn decode(
    validator: &Option<OwnedJsonSchemaValidator>,
    bytes: &[u8], total: usize, limit: usize, cancelled: &dyn Fn() -> bool,
) -> Result<(Value, usize), Error> {
    if cancelled() { return Err(Error::Cancelled); }
    if total != bytes.len() { return Err(Error::Incomplete(total)); }
    let text = std::str::from_utf8(bytes).map_err(|_| Error::Invalid)?;
    let validator = validator.as_ref().ok_or(Error::ValidatorUnavailable)?;
    validator.validate_document_observing(text, &ValidationControl::default(), cancelled).map_err(|error| {
        if matches!(error, SchemaError::Cancelled) { Error::Cancelled } else { Error::Invalid }
    })?;
    let report = serde_json::from_slice(bytes).map_err(|_| Error::Invalid)?;
    let size = super::result_preview::compact_bytes(&report);
    if cancelled() { return Err(Error::Cancelled); }
    if size > limit { return Err(Error::TooLarge(size)); }
    Ok((report, size))
}
