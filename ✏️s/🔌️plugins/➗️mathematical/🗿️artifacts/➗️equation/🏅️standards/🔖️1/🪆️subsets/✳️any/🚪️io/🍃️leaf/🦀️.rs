//! 🍃️ What every foreign hop of the equation shares: the file behind a leaf, its losses as diagnostics and its refusal.

use crate::exchange::{self, Format, Held, Loss};
use semio_framework::io_schema::{IoError, IoOutcome, IoPayload};
use semio_s_artifact_mathematical_equation_snapshot::{equation_carrier_snapshot, equation_snapshot_from_host_snapshot, EquationSnapshot};

/// ⛔️ A leaf's refusal.
pub(crate) fn refusal(leaf: &str, error: impl std::fmt::Display) -> IoError {
    IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("{leaf}: {error}")))
}

/// 🩺️ Every loss as a warning.
pub(crate) fn diagnostics(losses: &[Loss]) -> Vec<semio_framework_diagnostic::Diagnostic> {
    use semio_framework_diagnostic::{Diagnostic, FaultCode, Severity, TextSpan};
    losses.iter().map(|loss| Diagnostic { code: FaultCode::new(loss.code.clone()), severity: Severity::Warning, span: TextSpan::at(1, 1), message: loss.english.clone(), expected: None, scope: Default::default() }).collect()
}

/// 📤️ `from` as the bytes of `format`, mapped into the foreign payload by `payload`.
pub(crate) fn written(leaf: &str, from: &EquationSnapshot, format: Format, payload: impl FnOnce(Vec<u8>) -> Result<IoPayload, String>) -> Result<IoOutcome<IoPayload>, IoError> {
    let file = exchange::export_file(&equation_carrier_snapshot(from), format).map_err(|error| refusal(leaf, error))?;
    Ok(IoOutcome { value: payload(file.bytes).map_err(|error| refusal(leaf, error))?, diagnostics: diagnostics(&file.losses) })
}

/// 📥️ The snapshot an import stands for.
pub(crate) fn imported(held: Held) -> IoOutcome<EquationSnapshot> {
    let diagnostics = diagnostics(&held.losses);
    IoOutcome { value: equation_snapshot_from_host_snapshot(exchange::carrier(held)), diagnostics }
}

/// 📥️ The bytes of `format` as a snapshot.
pub(crate) fn read(leaf: &str, format: Format, bytes: &[u8]) -> Result<IoOutcome<EquationSnapshot>, IoError> {
    exchange::read(format, bytes).map(imported).map_err(|error| refusal(leaf, error))
}

/// 📦️ The binary payload a leaf consumes.
pub(crate) fn binary<'payload>(leaf: &str, payload: &'payload IoPayload) -> Result<&'payload [u8], IoError> {
    match payload {
        IoPayload::Binary(bytes) => Ok(bytes),
        IoPayload::Text(_) => Err(refusal(leaf, "expected a binary payload")),
    }
}
