//! 🔀️ The conversion-graph edges between the binary carrier and `s.stdio.idml`.
//!
//! Import is canonical (every member path and byte is kept, ZIP metadata such as times and compression levels is not);
//! export is exact. Coordinates stay as the package's XML states them: points, y down, no conversion.
use crate::{IdmlPackage, IdmlSnapshot, DOCUMENT_SCHEMA, MAX_PACKAGE_BYTES, PACKAGE_MIME};
use pack::snapshot::{ArtifactNativeSnapshot, ArtifactPack, NativeSnapshotEncoding, NativeSnapshotInput};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_value::{DslValue, FromValue, NativeEncodeControl, ToValue, ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use semio_os_kernel::io::io_schema::{Confidence, IoError, IoFidelity, IoOutcome, IoPayload, IoResult, CARRIER_BINARY};
use semio_os_kernel::semio_format::{split_text_preamble, unwrap_binary, wrap_binary, Component, SemioEnvelope};
use std::sync::OnceLock;

/// 🎯️ The IDML dialect layout composes.
pub const IDML_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.idml", standard: StandardId("8.0"), subset: SubsetId("*") };

fn invalid(message: impl Into<String>) -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, message.into())
}

fn refused(message: impl Into<String>) -> IoError {
    IoError::from_value_error(invalid(message))
}

//#region 🔖️Native
impl ArtifactNativeSnapshot for IdmlSnapshot {
    fn decode_native_snapshot(payload: NativeSnapshotInput<'_>, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        match payload {
            NativeSnapshotInput::Text(source) => {
                let body = match split_text_preamble(source) {
                    Ok((identity, body)) if identity.matches_identity(DOCUMENT_SCHEMA, Component::Dsl, 1) => body,
                    Ok(_) => return Err(invalid("stdio.idml.text-identity")),
                    Err(_) => source,
                };
                semio_framework_pack_json::from_json_str_controlled(body, semio_framework_pack_json::JsonMemberPolicy::Reject, control)
            }
            NativeSnapshotInput::Binary(bytes) => {
                let (identity, inner) = unwrap_binary(bytes).map_err(|error| error.into_value_error())?;
                if !identity.matches_identity(DOCUMENT_SCHEMA, Component::Pack, 1) {
                    return Err(invalid("stdio.idml.pack-identity"));
                }
                Self::from_value_controlled(&DslValue::decode_native_snapshot(NativeSnapshotInput::Binary(&inner), control)?, control)
            }
        }
    }
    fn encode_native_snapshot(&self, encoding: NativeSnapshotEncoding, control: &mut NativeEncodeControl<'_>) -> Result<IoPayload, ValueError> {
        self.package()?;
        match encoding {
            NativeSnapshotEncoding::Text => Ok(IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(self))),
            NativeSnapshotEncoding::Binary => match self.to_value_controlled(control)?.encode_native_snapshot(encoding, control)? {
                IoPayload::Binary(body) => Ok(IoPayload::Binary(wrap_binary(&SemioEnvelope::from_envelope_id(DOCUMENT_SCHEMA, Component::Pack, 1).expect("valid authored IDML envelope identity"), &body))),
                IoPayload::Text(_) => Err(invalid("stdio.idml.pack-carrier")),
            },
        }
    }
}
//#endregion 🔖️Native

//#region 🔖️Edges
/// 🔍️ Recognizes a ZIP whose first member is the stored IDML `mimetype`.
pub fn sniff_package(bytes: &[u8]) -> Confidence {
    let field = |at: usize| bytes.get(at..at + 2).map(|pair| usize::from(u16::from_le_bytes([pair[0], pair[1]])));
    if !bytes.starts_with(b"PK\x03\x04") || bytes.get(30..38) != Some(b"mimetype") || field(8) != Some(0) || field(26) != Some(8) {
        return Confidence::None;
    }
    let Some(start) = field(28).map(|extra| 38 + extra) else { return Confidence::None };
    if bytes.get(start..start + PACKAGE_MIME.len()) == Some(PACKAGE_MIME.as_bytes()) {
        Confidence::High
    } else {
        Confidence::None
    }
}

/// 📥️ Binary carrier → `s.stdio.idml`.
pub struct BinaryIntoIdml;

impl Deserializer<IdmlSnapshot> for BinaryIntoIdml {
    const FROM: Dialect = CARRIER_BINARY;
    const FIDELITY: IoFidelity = IoFidelity::Canonical;
    async fn sniff(payload: &IoPayload) -> Confidence {
        match payload {
            IoPayload::Binary(bytes) => sniff_package(bytes),
            IoPayload::Text(_) => Confidence::None,
        }
    }
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<IdmlSnapshot> {
        let IoPayload::Binary(bytes) = payload else { return Err(refused("stdio.idml.binary-carrier-required")) };
        if bytes.len() > MAX_PACKAGE_BYTES {
            return Err(refused("stdio.idml.byte-limit"));
        }
        control.checkpoint().map_err(IoError::from_value_error)?;
        let package = IdmlPackage::decode(bytes).map_err(refused)?;
        control.checkpoint().map_err(IoError::from_value_error)?;
        Ok(IoOutcome::clean(IdmlSnapshot::from_package(package)))
    }
}

/// 📤️ `s.stdio.idml` → binary carrier.
pub struct IdmlIntoBinary;

impl Serializer<IdmlSnapshot> for IdmlIntoBinary {
    const INTO: Dialect = CARRIER_BINARY;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &IdmlSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let package = from.package().map_err(IoError::from_value_error)?;
        control.checkpoint().map_err(IoError::from_value_error)?;
        Ok(IoOutcome::clean(IoPayload::Binary(package.encode().map_err(refused)?)))
    }
}

/// 🚪️ The IDML carrier edges.
pub fn io_entries() -> &'static [IoEntry] {
    static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| vec![deserializer_entry::<IdmlSnapshot, BinaryIntoIdml>(IDML_DIALECT), serializer_entry::<IdmlSnapshot, IdmlIntoBinary>(IDML_DIALECT)]).as_slice()
}
//#endregion 🔖️Edges
