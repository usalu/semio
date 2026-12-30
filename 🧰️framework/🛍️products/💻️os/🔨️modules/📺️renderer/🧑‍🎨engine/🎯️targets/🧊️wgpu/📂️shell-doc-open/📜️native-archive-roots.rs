//! 📜️ Validates the exact archive asset roster returned by the owning guest.

use semio_framework_replication_mutation::ByteReference;
use semio_framework::{AppDefinition, manifest::ArgSchema};
use super::{CancelToken, ProgramBridgeEntry, protocol};

use semio_renderer_wgpu_native_archive::archive_roster::{decode_archive_roots, has_fields};
pub(crate) use semio_renderer_wgpu_native_archive::archive_roster::MAX_ARCHIVE_CONTENT_BYTES;
const INVALID: &str = "archive-byte-files.invalid-receipt";

pub(crate) fn archive_app_declares_byte_files(app: &AppDefinition) -> bool {
    app.commands.iter().chain(app.modes.iter().flat_map(|mode| &mode.commands)).any(|command| {
        command.args.iter().find(|arg| arg.id == "fileReferenceAbove")
            .is_some_and(|arg| matches!(&arg.schema, ArgSchema::Number { max: Some(_), .. }))
            || super::native_catalog_picker::native_catalog_schema(&command.args).is_some()
    })
}

/// 🪪️ Queries archive roots only while the same guest, document identity and revision remain current.
pub(crate) async fn read_archive_roots(
    program: &ProgramBridgeEntry, app: &str, owner: &protocol::AppDocumentIdentity, archive: &protocol::DocumentArchivePack,
    cancel: &CancelToken,
) -> Result<Vec<ByteReference>, String> {
    let document = owner.parent_document_id.as_deref().ok_or("archive-file.no-document-identity")?;
    let instance = owner.app_instance_id;
    if cancel.is_cancelled_now() || program.read_app_document_identity(instance).await.map_err(|error| error.to_string())? != *owner {
        return Err("archive-file.owner-changed".into());
    }
    let definition = program.manifest.apps.iter().find(|definition| definition.id == app)
        .ok_or("archive-file.lost-declared-editor")?;
    if !archive_app_declares_byte_files(definition) { return Ok(vec![]); }
    let part = if archive.members.is_empty() { "archive-byte-references-v1" } else { "archive-byte-references-v2" };
    let command = serde_json::json!({"kind":"readDecodedState","query":{"part":part}});
    let cancelled = cancel.clone();
    let frame = program.gateway_call(instance, document, &command, move || cancelled.is_cancelled_now())
        .await.map_err(|(code, _)| code.to_string())?;
    if cancel.is_cancelled_now() || program.read_app_document_identity(instance).await.map_err(|error| error.to_string())? != *owner {
        return Err("archive-file.owner-changed".into());
    }
    if !has_fields(&frame, &["version", "kind", "state"]) || frame["version"].as_u64() != Some(1)
        || frame["kind"].as_str() != Some("state") { return Err(INVALID.into()); }
    decode_archive_roots(&frame["state"], archive).map_err(str::to_string)
}

