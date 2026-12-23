//! 📥️ fem3d ← xlsx: the model [`import_file`](crate::standards::v1::subsets::any::io::exchange::import_file) makes of an empty model, with its notices as warnings.

use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework::io_schema::Confidence, semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};

/// 🎯️ The foreign dialect this leaf reads.
pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

/// 🧩️ `s.stdio.xlsx@ecma-376/*` → `s.fem.fem3d@1/*`.
pub struct XlsxIntoFem3d;

impl Deserializer<Fem3dSnapshot> for XlsxIntoFem3d {
    const FROM: Dialect = XLSX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn sniff(payload: &IoPayload) -> Confidence {
        match payload {
            IoPayload::Binary(bytes) if bytes.starts_with(b"PK") => Confidence::Low,
            _ => Confidence::None,
        }
    }
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<Fem3dSnapshot> {
        let bytes = match payload {
            IoPayload::Text(text) => text.as_bytes(),
            IoPayload::Binary(bytes) => bytes,
        };
        let empty = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::empty_fem3d_snapshot();
        let file = "model.xlsx";
        let imported = crate::standards::v1::subsets::any::io::exchange::import_file(&empty, file, bytes);
        <Fem3dSnapshot as semio_framework_value::FromValue>::retire_decoded(empty);
        let (value, notices) = imported.map_err(|notice| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("xlsx→fem3d: {}", notice.text.en))))?;
        let diagnostics = notices.into_iter().map(|notice| semio_framework_diagnostic::Diagnostic::warning(notice.code.0, semio_framework_diagnostic::TextSpan::at(1, 1), notice.text.en)).collect();
        Ok(IoOutcome { value, diagnostics })
    }
}
