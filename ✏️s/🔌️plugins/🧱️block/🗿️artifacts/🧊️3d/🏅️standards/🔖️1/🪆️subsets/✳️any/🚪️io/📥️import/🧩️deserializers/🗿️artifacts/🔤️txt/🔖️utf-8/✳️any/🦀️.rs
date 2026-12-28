//! 📥️ txt import via framework `io_mechanism::deserialize_dsl_txt` (UTF-8 DSL carrier).

use semio_s_artifact_block_3d_model::Block3dSnapshot;
use pack::snapshot::{ArtifactNativeSnapshot, NativeSnapshotInput};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};

pub const TXT_DIALECT: Dialect = semio_framework::io_schema::CARRIER_TEXT;

pub struct TxtIntoBlock3d;

/// 🏗 Parses UTF-8 DSL text into this subset snapshot — also used by the zip container leaf.
pub fn from_dsl_text(text: &str) -> Result<Block3dSnapshot, IoError> {
    let source = text.strip_prefix('\u{feff}').unwrap_or(text);
    if source.starts_with("semio ") {
        use semio_os_kernel::semio_format::{Component, split_text_preamble};
        let (envelope, _) = split_text_preamble(source)
            .map_err(|error| IoError::from_value_error(error.into_value_error()))?;
        if !envelope.matches_identity(<Block3dSnapshot as pack::snapshot::ArtifactDsl>::envelope_id(), Component::Dsl, 1) {
            return Err(IoError::from_value_error(ValueError::literal(ValueRefusalKind::InvalidValue, "Block3D DSL envelope identity differs")));
        }
    }
    <Block3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(source).map_err(|error| IoError::from_value_error(semio_framework_value::ValueError::new(error.kind, error.to_string())))
}

/// ⏱️ Reads authored Semio DSL with native checkpoints and preserves the bare text carrier.
pub fn from_dsl_text_checked(text: &str, control: &mut IoRunControl<'_, '_>) -> Result<Block3dSnapshot, IoError> {
    let source = text.strip_prefix('\u{feff}').unwrap_or(text);
    control.checkpoint().map_err(IoError::from_value_error)?;
    let document = if source.starts_with("semio ") {
        Block3dSnapshot::decode_native_snapshot(NativeSnapshotInput::Text(source), control.decode().map_err(IoError::from_value_error)?)
            .map_err(IoError::from_value_error)?
    } else {
        from_dsl_text(source)?
    };
    control.checkpoint().map_err(IoError::from_value_error)?;
    Ok(document)
}

impl Deserializer<Block3dSnapshot> for TxtIntoBlock3d {
    const FROM: Dialect = TXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<Block3dSnapshot> {
        let text = match payload {
            IoPayload::Text(text) => text.as_str(),
            IoPayload::Binary(bytes) => std::str::from_utf8(bytes)
                .map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, error.to_string())))?,
        };
        Ok(IoOutcome::clean(from_dsl_text_checked(text, control)?))
    }
}
