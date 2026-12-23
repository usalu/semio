//! 📤️ fem2d → xlsx: the file [`export_file`](crate::standards::v1::subsets::any::io::exchange::export_file) writes, with its notices as warnings.

use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};

/// 🎯️ The foreign dialect this leaf writes.
pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

fn refused(message: String) -> IoError {
    IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("fem2d→xlsx: {message}")))
}

/// 🧵️ `s.fem.fem2d@1/*` → `s.stdio.xlsx@ecma-376/*`.
pub struct Fem2dIntoXlsx;

impl Serializer<Fem2dSnapshot> for Fem2dIntoXlsx {
    const INTO: Dialect = XLSX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Fem2dSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let file = crate::standards::v1::subsets::any::io::exchange::export_file(from, "xlsx").map_err(|notice| refused(notice.text.en))?;
        let diagnostics = file.notices.iter().map(|notice| semio_framework_diagnostic::Diagnostic::warning(notice.code.0.clone(), semio_framework_diagnostic::TextSpan::at(1, 1), notice.text.en.clone())).collect();
        Ok(IoOutcome { value: IoPayload::Binary(file.bytes), diagnostics })
    }
}
