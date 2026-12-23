//! 📦️ shooting → txt — `s.stdio.txt` is a carrier: its body is this artifact's own canonical DSL text,
//! verbatim, so the hop is `IoFidelity::Exact`.
use crate::ShootingSnapshot;

pub fn serialize_bytes(from: &ShootingSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(<ShootingSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(from).into_bytes())
}

pub struct ShootingIntoTxt;

impl semio_os_kernel::io::io_mechanism::Serializer<ShootingSnapshot> for ShootingIntoTxt {
    const INTO: semio_framework_artifact_reference::Dialect = semio_framework::io_schema::CARRIER_TEXT;
    const FIDELITY: semio_framework::io_schema::IoFidelity = semio_framework::io_schema::IoFidelity::Exact;
    async fn serialize(from: &ShootingSnapshot, _: &semio_os_kernel::io::io_mechanism::ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
        semio_os_kernel::io::io_mechanism::serialize_dsl_txt(from)
    }
}
