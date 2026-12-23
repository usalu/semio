//! 📤️ fem3d → png: the file [`export_file`](crate::standards::v1::subsets::any::io::exchange::export_file) writes, with its notices as warnings.

use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};

/// 🎯️ The foreign dialect this leaf writes.
pub const PNG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId::ANY };

fn refused(message: String) -> IoError {
    IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("fem3d→png: {message}")))
}

/// 🧵️ `s.fem.fem3d@1/*` → `s.stdio.png@1.2/*`.
pub struct Fem3dIntoPng;

impl Serializer<Fem3dSnapshot> for Fem3dIntoPng {
    const INTO: Dialect = PNG_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Fem3dSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let file = crate::standards::v1::subsets::any::io::exchange::export_file(from, "png").map_err(|notice| refused(notice.text.en))?;
        let diagnostics = file.notices.iter().map(|notice| semio_framework_diagnostic::Diagnostic::warning(notice.code.0.clone(), semio_framework_diagnostic::TextSpan::at(1, 1), notice.text.en.clone())).collect();
        Ok(IoOutcome { value: IoPayload::Binary(file.bytes), diagnostics })
    }
}
