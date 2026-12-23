//! 🧊️ shooting ← txt — the body of a `s.stdio.txt` carrier parsed as this artifact's own DSL, the inverse
//! of the sibling export leaf (`IoFidelity::Exact`).
use crate::ShootingSnapshot;

pub fn deserialize_bytes(bytes: &[u8]) -> Result<ShootingSnapshot, semio_framework_diagnostic::TextError> {
    let text = std::str::from_utf8(bytes).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("shooting←txt: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    <ShootingSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)
}

pub struct TxtIntoShooting;

impl semio_os_kernel::io::io_mechanism::Deserializer<ShootingSnapshot> for TxtIntoShooting {
    const FROM: semio_framework_artifact_reference::Dialect = semio_framework::io_schema::CARRIER_TEXT;
    const FIDELITY: semio_framework::io_schema::IoFidelity = semio_framework::io_schema::IoFidelity::Exact;
    async fn deserialize(payload: &semio_framework::io_schema::IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<ShootingSnapshot> {
        semio_os_kernel::io::io_mechanism::deserialize_dsl_txt(payload)
    }
}
