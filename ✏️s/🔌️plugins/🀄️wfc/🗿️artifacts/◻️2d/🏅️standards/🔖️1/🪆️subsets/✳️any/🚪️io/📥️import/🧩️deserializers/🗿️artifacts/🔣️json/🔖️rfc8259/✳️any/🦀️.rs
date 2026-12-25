//! 🔣️ wfc2d ← `s.stdio.json@rfc8259` — the same admission a picked file passes, so this hop is `IoFidelity::Exact`.

use crate::standards::v1::subsets::any::io::exchange::{import_file, refusal, refusal_data};
use crate::Wfc2dSnapshot;
use semio_framework_diagnostic::notice::Notice;
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_stdio_json::JsonSnapshot;

pub const JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId::ANY };

/// 🚫️ A reason as data with its code and both texts.
fn refused(reason: Notice) -> IoError {
    let message = refusal_data(&reason);
    IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message))
}

/// 🚫️ The shared board refusal for JSON, with the parser's finding as its technical detail.
fn unreadable(detail: String) -> IoError {
    refused(refusal("wfc2d.import.json", &[("detail", detail)]))
}

/// 🔣️ The json route.
pub struct JsonIntoWfc2d;

impl Deserializer<Wfc2dSnapshot> for JsonIntoWfc2d {
    const FROM: Dialect = JSON_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, _control: &mut IoRunControl<'_, '_>) -> IoResult<Wfc2dSnapshot> {
        let IoPayload::Binary(bytes) = payload else { return Err(unreadable("not binary".to_string())) };
        let json = <JsonSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| unreadable(error.to_string()))?;
        let text = semio_framework_pack_json::to_json_string(&semio_framework_pack_json::to_dsl_value(&json.to_pack_value()));
        import_file("board.json", text.as_bytes()).map(IoOutcome::clean).map_err(refused)
    }
}
