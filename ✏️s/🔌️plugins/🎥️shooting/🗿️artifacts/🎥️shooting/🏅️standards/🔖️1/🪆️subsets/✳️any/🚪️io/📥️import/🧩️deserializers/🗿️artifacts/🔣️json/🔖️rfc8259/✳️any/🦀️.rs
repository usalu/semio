//! 🧾️ shooting <- json
//!
//! 🩹️ w5b-close fix (stdio_gap/foreign-lag, not svg/dwg-pattern scope — see w5b-close-report.md):
//! see the paired export leaf's doc comment. Mirrors it going through stdio's own
//! `JsonSnapshot::to_serde_value` bridge and stdio's own real `parse_json_text`.
use crate::ShootingSnapshot;
use crate::SHOOTING_DOCUMENT_SCHEMA;
use semio_s_artifact_stdio_json::schema::snapshot::{JsonSnapshot};
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::{parse_json_text};

pub fn deserialize(from: &JsonSnapshot) -> Result<ShootingSnapshot, semio_framework_diagnostic::TextError> {
    let _ = SHOOTING_DOCUMENT_SCHEMA;
    let dsl_value: semio_framework_value::DslValue = from.to_serde_value().into();
    let mut out: ShootingSnapshot = semio_framework_value::FromValue::from_value(dsl_value).map_err(|e| semio_framework_diagnostic::TextError::new(e.kind, format!("shooting<-json: {e}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    if out.schema.is_empty() {
        out.schema = SHOOTING_DOCUMENT_SCHEMA.into();
    }
    Ok(out)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<ShootingSnapshot, semio_framework_diagnostic::TextError> {
    let text = std::str::from_utf8(bytes).map_err(|e| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, e.to_string(), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    let value = parse_json_text(text)?;
    deserialize(&JsonSnapshot::from_value(value))
}

pub struct JsonIntoShooting;

impl semio_os_kernel::io::io_mechanism::Deserializer<ShootingSnapshot> for JsonIntoShooting {
    const FROM: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.json", standard: semio_framework_artifact_reference::StandardId("rfc8259"), subset: semio_framework_artifact_reference::SubsetId::ANY };
    const FIDELITY: semio_framework::io_schema::IoFidelity = semio_framework::io_schema::IoFidelity::Exact;
    async fn deserialize(payload: &semio_framework::io_schema::IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<ShootingSnapshot> {
        let invalid = |message: String| semio_framework::io_schema::IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message));
        let semio_framework::io_schema::IoPayload::Binary(bytes) = payload else { return Err(invalid("shooting import expects a binary json snapshot".into())) };
        let wire = <JsonSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| invalid(format!("shooting<-json: {error}")))?;
        deserialize(&wire).map(semio_framework::io_schema::IoOutcome::clean).map_err(|error| semio_framework::io_schema::IoError::from_value_error(semio_framework_value::ValueError::new(error.kind, error.message)))
    }
}
