//! 🔣️ grid2d ← `s.stdio.json@rfc8259` — every field round-trips untouched, so this hop is
//! `IoFidelity::Exact`.

use crate::Grid2dSnapshot;
use crate::standards::v1::subsets::any::io::exchange::{refusal, refusal_data};
use semio_framework_value::FromValue;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_json::JsonSnapshot;

pub const JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId::ANY };

/// 📖️ Typed decode of a `JsonSnapshot`'s free-form `value` into `Grid2dSnapshot`'s own field shape.
pub fn deserialize(from: &JsonSnapshot) -> Result<Grid2dSnapshot, semio_framework_diagnostic::TextError> {
    Grid2dSnapshot::from_value(semio_framework_pack_json::to_dsl_value(&from.to_pack_value())).map_err(|error| semio_framework_diagnostic::TextError::new(error.kind, format!("grid2d<-json: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}

pub struct JsonIntoGrid2d;

impl Deserializer<Grid2dSnapshot> for JsonIntoGrid2d {
    const FROM: Dialect = JSON_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<Grid2dSnapshot> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(refused("not binary".to_string()));
        };
        let json = <JsonSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refused(error.to_string()))?;
        let snapshot = deserialize(&json).map_err(|error| refused(error.message))?;
        Ok(IoOutcome::clean(snapshot))
    }
}

/// 🚫️ The shared grid refusal for JSON, with the parser's finding as its technical detail.
fn refused(detail: String) -> IoError {
    let reason = refusal("wfc.grid2d.import.json", &[("detail", detail)]);
    IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, refusal_data(&reason)))
}
