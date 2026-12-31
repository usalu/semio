//! 📁️ Folder and file endpoint persistence for a native actor.

use super::{FolderEventLogStorage, FolderTextStorage};
use semio_os_store_text_io::ArtifactPackFiles;

/// 📁️ A folder/file binding's storage driver, keyed for multi-document sqlite or single See [design notes](README.md).
pub enum FolderEndpoint {
    EventLog { storage: FolderEventLogStorage, document_id: String, schema: String },
    Pack { storage: FolderTextStorage, document_id: String, extension: String, schema: String },
}

impl FolderEndpoint {
    /// 🗃️ Reads one exact versioned recursive-document archive.
    pub async fn read_archive(&self) -> Result<Option<Vec<u8>>, String> {
        match self {
            FolderEndpoint::EventLog { storage, document_id, .. } => storage.read_archive(document_id).await.map_err(|error| error.to_string()),
            FolderEndpoint::Pack { storage, document_id, extension, schema } => {
                if let Some(archive) = storage.read_archive(document_id, extension).await.map_err(|error| error.to_string())? {
                    return Ok(Some(archive));
                }
                let pair = match storage.read_pack(document_id, extension).await.map_err(|error| error.to_string())? {
                    Some(files) => Some((files.pack, files.spr)),
                    None => match storage.read(document_id, extension).await.map_err(|error| error.to_string())? {
                        Some(files) => {
                            let codec = semio_os_store_codec_registry::document_codec(schema).await.map_err(|error| error.to_string())?.ok_or_else(|| format!("no document codec registered for schema {schema:?} — cannot compile the DSL-only source"))?;
                            let (pack, _) = (codec.reference().map_err(|error|error.to_string())?.compile_dsl)(&files.dsl, &files.ops).await.map_err(|error| error.to_string())?;
                            Some((pack.pack, pack.spr))
                        }
                        None => None,
                    },
                };
                pair.map(|(parent_pack, parent_spr)| {
                    semio_os_spr::encode_document_archive_bytes(&semio_os_spr::DocumentArchivePack { parent_pack, parent_spr, members: Vec::new() }).map_err(|error| error.to_string())
                })
                .transpose()
            }
        }
    }

    /// 🗃️ Persists one exact versioned recursive-document archive and its root text mirrors, and answers the archive a later read of this
    /// folder gives: the event log may lay the same history out in other bytes than the ones handed in.
    pub async fn write_archive(&self, archive_bytes: &[u8]) -> Result<Vec<u8>, String> {
        let archive = semio_os_spr::decode_document_archive_bytes(archive_bytes).await.map_err(|error| error.to_string())?;
        match self {
            FolderEndpoint::EventLog { storage, document_id, schema } => storage.append_archive_history(document_id, schema, archive_bytes).await.map_err(|error| error.to_string()),
            FolderEndpoint::Pack { storage, document_id, extension, schema } => {
                let codec = semio_os_store_codec_registry::document_kind_codec(schema).await.map_err(|error| error.to_string())?.ok_or_else(|| format!("no document codec resolves schema {schema:?} — cannot persist synchronized archive mirrors"))?;
                let mirror = codec.print_mirror(&archive.parent_pack, &archive.parent_spr).await.map_err(|error| error.to_string())?;
                let pack_files = ArtifactPackFiles { pack: archive.parent_pack, spr: archive.parent_spr, ops: mirror.ops };
                storage.write_archive(document_id, extension, archive_bytes, &pack_files, &mirror.dsl).await.map_err(|error| error.to_string())?;
                Ok(archive_bytes.to_vec())
            }
        }
    }

}

