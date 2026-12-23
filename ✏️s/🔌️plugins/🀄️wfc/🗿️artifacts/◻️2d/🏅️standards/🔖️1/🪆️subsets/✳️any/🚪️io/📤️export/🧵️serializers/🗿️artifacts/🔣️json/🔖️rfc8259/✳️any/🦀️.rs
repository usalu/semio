//! 🔣️ wfc2d → `s.stdio.json@rfc8259` — every field is encoded, so this hop is `IoFidelity::Exact`.

use crate::Wfc2dSnapshot;
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_value::ToValue;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_stdio_json::JsonSnapshot;

pub const JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId::ANY };

/// 🖨️ Typed encode of the board into a `JsonSnapshot` value.
pub fn serialize(from: &Wfc2dSnapshot) -> JsonSnapshot {
    JsonSnapshot::from_value(semio_framework_pack_json::from_dsl_value(&from.to_value()))
}

/// 🔣️ The json route.
pub struct Wfc2dIntoJson;

impl Serializer<Wfc2dSnapshot> for Wfc2dIntoJson {
    const INTO: Dialect = JSON_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &Wfc2dSnapshot, _: &ArchiveChildren, _control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let bytes = <JsonSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&serialize(from));
        if bytes.is_empty() {
            return Err(IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Wfc2dIntoJson: empty json pack / leeres JSON-Paket")));
        }
        Ok(IoOutcome::clean(IoPayload::Binary(bytes)))
    }
}
