//! 🚪️ block3d ← json — foreign `Deserializer<Block3dSnapshot>` on the framework's `io_mechanism`
//! channel, the exact inverse of the sibling `📤️export` leaf: `IoFidelity::Exact`.

use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use {semio_framework::io_schema::Confidence,semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_framework_pack_json::{JsonError, JsonMemberPolicy, parse_dsl_value_reporting};
use semio_framework_value::{DslValue, FromValue};

/// 🎯️ The foreign dialect this leaf reads.
pub const JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId::ANY };

/// 🔣️ Parses rfc8259 text into this subset's snapshot — also used by the `🎒️zip` container leaf.
/// 📸️ Present schema strings, including the empty string, are retained exactly.
pub fn from_json_text(text: &str) -> Result<Block3dSnapshot, IoError> {
    let raw = parse_dsl_value_reporting(text, JsonMemberPolicy::Reject, usize::MAX, &mut |_| Ok(())).map_err(parse_error)?;
    from_json_value(raw)
}

/// 🧬️ Admits a snapshot from its validated JSON syntax tree.
pub fn from_json_value(mut raw: DslValue) -> Result<Block3dSnapshot, IoError> {
    semio_s_artifact_block_3d_model::json_transport::convert(&mut raw, true).map_err(IoError::from_value_error)?;
    Block3dSnapshot::from_value(raw).map_err(IoError::from_value_error)
}

fn parse_error(error: JsonError) -> IoError { IoError::from_value_error(error.into_value_error()) }

/// ⏱️ Reports validated JSON input and runs typed construction under the caller’s original decoder.
pub fn from_json_text_checked(text: &str, control: &mut IoRunControl<'_, '_>) -> Result<Block3dSnapshot, IoError> {
    let native = control.decode().map_err(IoError::from_value_error)?;
    let mut raw = native.scoped_stage(|native| {
        native.begin_stage(text.len()).map_err(IoError::from_value_error)?;
        let mut previous = 0;
        parse_dsl_value_reporting(text, JsonMemberPolicy::Reject, native.maximum_bytes(), &mut |offset| {
            let advance = offset - previous;
            previous = offset;
            if advance == 0 { native.checkpoint() } else { native.advance(advance) }
        }).map_err(parse_error)
    })?.guard_decoded();
    semio_s_artifact_block_3d_model::json_transport::convert_checked(raw.get_mut(), true, &mut || native.checkpoint())?;
    native.scoped_stage(|native| {
        native.begin_stage(0)?;
        let output = Block3dSnapshot::from_value_controlled(raw.get(), native)?.guard_decoded();
        native.checkpoint()?;
        Ok(output.take())
    }).map_err(IoError::from_value_error)
}

/// 🧩️ `s.stdio.json@rfc8259/*` → `s.block.block3d@1/*`.
pub struct JsonIntoBlock3d;

impl Deserializer<Block3dSnapshot> for JsonIntoBlock3d {
    const FROM: Dialect = JSON_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn sniff(payload: &IoPayload) -> Confidence {
        match payload {
            IoPayload::Text(text) if text.trim_start().starts_with('{') => Confidence::Low,
            _ => Confidence::None,
        }
    }
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<Block3dSnapshot> {
        let IoPayload::Text(text) = payload else {
            return Err(IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "json→block3d: expected a text json payload".to_string())));
        };
        Ok(IoOutcome::clean(from_json_text_checked(text, control)?))
    }
}
