//! 📤️ Generation3d viewer command — `export-document`. Read-only by construction: the emitted
//! `ViewEmit` carries ONE `Effect::DownloadMediaExport` and no mutation of any lane.
//!
//! 🐛️ Until ticket 26/09/09/PROCEDURAL-3D-END-TO-END's io-surface lane this viewer had eight
//! commands, all view-only, and named none of the artifact's nine `🚪️io` leaves — a reader could
//! look at a generation but could not take it away with them
//! (`📓️audit-user-journey-gaps-2026-09-13.md` §6, P0 #1).
//!
//! 🔒️ Export is the ONE io direction a viewer may have: it reads the document and hands the shell a
//! file. Import replaces the document, so it stays on the editor — `no_viewer_tool_publishes_on_the_
//! artifact_lane` is the law that keeps the distinction honest.
//!
//! @see ../../../🚪️io/🦀️.rs — `document_io::export_document`, shared verbatim with the editor.
//! @see ../../../✏️editor/🎮️commands/📤️export-document/🦀️.rs — the editor's binding of the same verb.

use semio_s_artifact_procedural_3d_io::document_io;
use semio_s_artifact_procedural_3d_viewer_config::Generation3dViewConfig;
use semio_s_artifact_procedural_3d_viewer_config::Generation3dViewConfigMutation;
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Effect, Fault, FaultCode, FaultOrigin, ViewEmit};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-document")]
#[value(rename_all = "camelCase")]
pub struct ExportDocument {
    pub format: String,
}

/// 👁️ Reads the existing retained evaluation's prepared surfaces without reducing authored channels.
///
/// 🧵️ Geometry remains owned by the supplied retained evaluation.
pub fn retained_meshes(doc: &ArtifactView<'_, Generation3dSnapshot>, _cfg: &ConfigView<'_, Generation3dViewConfig>, session: &semio_os_flow::FlowEvalSession) -> Result<Option<Vec<semio_plugin::MeshData>>, Fault> {
    semio_s_artifact_procedural_3d_preview_eval::export_meshes_from_evaluation(&doc.snapshot.host_snapshot, session, None)
        .map(Some)
        .map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new(semio_s_artifact_procedural_3d_model::GENERATION3D_IO_EXPORT), error.to_string()))
}

/// 📤️ Encodes the viewed document in the picked format and hands the shell one download.
pub fn handle(payload: &ExportDocument, doc: &ArtifactView<'_, Generation3dSnapshot>, _cfg: &ConfigView<'_, Generation3dViewConfig>) -> Result<ViewEmit<Generation3dViewConfigMutation>, Fault> {
    emit(payload, doc, None)
}

/// 📤️ The session-aware entry point the retained route takes.
pub fn emit(payload: &ExportDocument, doc: &ArtifactView<'_, Generation3dSnapshot>, meshes: Option<&[semio_plugin::MeshData]>) -> Result<ViewEmit<Generation3dViewConfigMutation>, Fault> {
    let export = (if document_io::is_document_format(&payload.format) {
        document_io::export_document(doc.snapshot, &payload.format)
    } else {
        meshes.ok_or_else(|| semio_s_artifact_procedural_3d_mesh_bridge::io_error("generation3d geometry export requires prepared geometry from the retained evaluation"))
            .and_then(|meshes| document_io::export_prepared_geometry(meshes, &payload.format))
    }).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new(semio_s_artifact_procedural_3d_model::GENERATION3D_IO_EXPORT), error.to_string()))?;
    Ok(ViewEmit::effect(Effect::DownloadMediaExport { filename: export.filename, mime_type: export.mime_type, data: export.data, encoding: export.encoding }))
}
