//! 🎒️ Serializes a Block3D document to paired Semio and JSON members in one ZIP archive.

use crate::serializers::artifacts::json::v_rfc8259::any::json_text;
use crate::serializers::artifacts::txt::v_utf_8::any::dsl_text;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip;
use semio_s_artifact_stdio_zip::schema::snapshot::ZipEntry;
use semio_s_artifact_stdio_zip::ZipSnapshot;

/// 🎯️ The foreign dialect this leaf writes.
pub const ZIP_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.zip", standard: StandardId("2.0"), subset: SubsetId::ANY };

/// 📄️ The container member carrying the authoritative `.semio` DSL snapshot text.
pub const ZIP_DSL_ENTRY: &str = "snapshot.block3d.semio";
/// 📄️ The container member carrying the rfc8259 rendition.
pub const ZIP_JSON_ENTRY: &str = "snapshot.json";

/// 📏️ Budget of the two expanded document renditions a standalone Block3D archive may carry.
pub const ZIP_EXPANDED_BYTES: usize = 2 * semio_s_plugin_block_exchange::IMPORT_FILE_BYTES;

/// 🎒️ Builds the container this leaf writes — shared with the sibling `📥️import` leaf's tests.
pub fn archive_of(from: &Block3dSnapshot) -> ZipSnapshot {
    ZipSnapshot {
        entries: vec![
            ZipEntry { name: ZIP_DSL_ENTRY.to_string(), data: dsl_text(from).into_bytes(), ..Default::default() },
            ZipEntry { name: ZIP_JSON_ENTRY.to_string(), data: json_text(from).into_bytes(), ..Default::default() },
        ],
        ..ZipSnapshot::default()
    }
}

/// 📦️ Publishes a portable archive within the limits of the Block3D file picker and ZIP reader.
pub fn zip_bytes(from: &Block3dSnapshot) -> Result<Vec<u8>, IoError> {
    let fail = |message| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message));
    let url_bytes = from.representations.iter().try_fold(0usize, |total, row| {
        total.checked_add(row.mesh_url.as_ref().map_or(0, String::len))
    });
    if url_bytes.is_none_or(|bytes| bytes > ZIP_EXPANDED_BYTES / 2) {
        return Err(fail("Block3D ZIP exceeds its expanded byte limit".to_owned()));
    }
    let archive = archive_of(from);
    let expanded = archive.entries.iter().try_fold(0usize, |total, member| total.checked_add(member.data.len()));
    if expanded.is_none_or(|bytes| bytes > ZIP_EXPANDED_BYTES) {
        return Err(fail("Block3D ZIP exceeds its expanded byte limit".to_owned()));
    }
    let bytes = encode_zip(&archive).map_err(|error| fail(format!("block3d→zip: {error}")))?;
    if bytes.len() > semio_s_plugin_block_exchange::IMPORT_FILE_BYTES {
        return Err(fail("Block3D ZIP exceeds the file picker byte limit".to_owned()));
    }
    Ok(bytes)
}

/// 🧵️ `s.block.block3d@1/*` → `s.stdio.zip@2.0/*`.
pub struct Block3dIntoZip;

impl Serializer<Block3dSnapshot> for Block3dIntoZip {
    const INTO: Dialect = ZIP_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &Block3dSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let bytes = zip_bytes(from)?;
        Ok(IoOutcome::clean(IoPayload::Binary(bytes)))
    }
}
