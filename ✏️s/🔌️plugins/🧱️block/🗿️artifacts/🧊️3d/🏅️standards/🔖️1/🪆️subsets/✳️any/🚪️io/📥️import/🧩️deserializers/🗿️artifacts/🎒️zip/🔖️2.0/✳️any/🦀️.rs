//! 🎒️ Reads the Block3D document carried by a bounded ZIP archive.

use semio_s_artifact_block_3d_io_write::serializers::artifacts::zip::v2_0::any::{ZIP_DSL_ENTRY, ZIP_EXPANDED_BYTES, ZIP_JSON_ENTRY};
use crate::deserializers::artifacts::json::v_rfc8259::any::{from_json_text, from_json_text_checked, from_json_value};
use crate::deserializers::artifacts::txt::v_utf_8::any::{from_dsl_text, from_dsl_text_checked};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework::io_schema::Confidence,semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{decode_zip_selected_checked, expand_zip_selected};

/// 🎯️ The foreign dialect this leaf reads.
pub const ZIP_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.zip", standard: StandardId("2.0"), subset: SubsetId::ANY };

/// 🎒️ Local-file-header magic every zip 2.0 archive opens with (APPNOTE §4.3.7).
pub const ZIP_MAGIC: &[u8] = b"PK\x03\x04";

fn invalid_archive(message: impl Into<String>) -> IoError {
    IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message.into()))
}

/// 🎒️ Rebuilds a snapshot while requiring both document members to agree when both are present.
pub fn from_zip_bytes(bytes: &[u8]) -> Result<Block3dSnapshot, IoError> {
    let archive = decode_zip_selected_checked(bytes, 1024, ZIP_EXPANDED_BYTES, &is_block_document, &mut |_| true)
        .map_err(|error| invalid_archive(format!("zip→block3d: {error}")))?;
    block_from_archive(&archive)
}

/// 🧺️ Selects the two exact native document members of a Block archive.
pub fn is_block_document(name: &str) -> bool {
    matches!(name, ZIP_DSL_ENTRY | ZIP_JSON_ENTRY)
}

/// 📦️ Interprets an already decoded and verified Block ZIP snapshot.
pub fn block_from_archive(archive: &semio_s_artifact_stdio_zip::ZipSnapshot) -> Result<Block3dSnapshot, IoError> {
    block_from_archive_with(archive, |member, data| {
        let text = member.text(data)?;
        match member {
            DocumentMember::Dsl => from_dsl_text(text),
            DocumentMember::Json => from_json_text(text),
        }
    })
}

/// 📄️ Borrows only the selected JSON member from an already verified ZIP.
pub fn archive_json_document(archive: &semio_s_artifact_stdio_zip::ZipSnapshot) -> Option<&[u8]> {
    archive.entries.iter().find(|entry| entry.name == ZIP_JSON_ENTRY).map(|entry| entry.data.as_slice())
}

/// 🧬️ Checks the parsed JSON member against any authored DSL member before publication.
pub fn block_from_archive_json(
    archive: &semio_s_artifact_stdio_zip::ZipSnapshot, value: semio_framework_value::DslValue,
) -> Result<Block3dSnapshot, IoError> {
    if archive_json_document(archive).is_none() {
        return Err(invalid_archive("ZIP does not contain its parsed JSON document"));
    }
    let mut value = Some(value);
    block_from_archive_with(archive, |member, data| match member {
        DocumentMember::Dsl => from_dsl_text(member.text(data)?),
        DocumentMember::Json => from_json_value(value.take().ok_or_else(|| invalid_archive("duplicate parsed JSON document"))?),
    })
}

#[derive(Clone, Copy)]
enum DocumentMember { Dsl, Json }

impl DocumentMember {
    fn text(self, data: &[u8]) -> Result<&str, IoError> {
        let name = match self { Self::Dsl => ZIP_DSL_ENTRY, Self::Json => ZIP_JSON_ENTRY };
        std::str::from_utf8(data)
            .map_err(|error| invalid_archive(format!("zip→block3d: `{name}` is not UTF-8: {error}")))
    }
}

fn block_from_archive_with(
    archive: &semio_s_artifact_stdio_zip::ZipSnapshot,
    mut read: impl FnMut(DocumentMember, &[u8]) -> Result<Block3dSnapshot, IoError>,
) -> Result<Block3dSnapshot, IoError> {
    let mut dsl = None;
    let mut json = None;
    for entry in &archive.entries {
        let (slot, member) = match entry.name.as_str() {
            ZIP_DSL_ENTRY => (&mut dsl, DocumentMember::Dsl),
            ZIP_JSON_ENTRY => (&mut json, DocumentMember::Json),
            _ => continue,
        };
        if slot.is_some() {
            return Err(invalid_archive(format!("zip→block3d: duplicate document member `{}`", entry.name)));
        }
        *slot = Some(read(member, &entry.data)?);
    }
    if let (Some(dsl), Some(json)) = (&dsl, &json) {
        if !dsl.same_document(json) {
            return Err(invalid_archive("zip→block3d: the Semio and JSON document members describe different Blocks"));
        }
    }
    dsl.or(json).ok_or_else(|| invalid_archive(format!("zip→block3d: expected `{ZIP_DSL_ENTRY}` or `{ZIP_JSON_ENTRY}`")))
}

/// 🧩️ `s.stdio.zip@2.0/*` → `s.block.block3d@1/*`.
pub struct ZipIntoBlock3d;

impl Deserializer<Block3dSnapshot> for ZipIntoBlock3d {
    const FROM: Dialect = ZIP_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn sniff(payload: &IoPayload) -> Confidence {
        match payload {
            IoPayload::Binary(bytes) if bytes.starts_with(ZIP_MAGIC) => Confidence::Low,
            _ => Confidence::None,
        }
    }
    async fn deserialize(payload: &IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<Block3dSnapshot> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "zip→block3d: expected a binary zip payload".to_string())));
        };
        let mut stopped = None;
        let archive = expand_zip_selected(bytes, 1024, ZIP_EXPANDED_BYTES, &is_block_document, &mut |_| match control.checkpoint() {
            Ok(()) => true,
            Err(error) => { stopped = Some(error); false }
        });
        if let Some(error) = stopped { return Err(IoError::from_value_error(error)); }
        let archive = archive.map_err(|error| invalid_archive(format!("zip→block3d: {error}")))?;
        control.checkpoint().map_err(IoError::from_value_error)?;
        let snapshot = block_from_archive_with(&archive, |member, data| {
            let text = member.text(data)?;
            match member {
                DocumentMember::Dsl => from_dsl_text_checked(text, control),
                DocumentMember::Json => from_json_text_checked(text, control),
            }
        })?;
        control.checkpoint().map_err(IoError::from_value_error)?;
        Ok(IoOutcome::clean(snapshot))
    }
}
