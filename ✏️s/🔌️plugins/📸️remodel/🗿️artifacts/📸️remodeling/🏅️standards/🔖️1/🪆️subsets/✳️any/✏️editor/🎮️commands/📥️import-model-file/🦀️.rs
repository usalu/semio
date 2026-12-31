//! 📥️ Remodeling play app commands — `import-model-file` (also reached by a drop): a whole document is loaded, a mesh
//! or point set replaces the document's result through mutations. The formats live in `🚪️io/🔀️exchange`.

use crate::editor::remodeling::commands::import_frame_payload::stored_asset_mutations;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::{payload_from_data_url, reset_document_effect};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::remodeling_labels;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::append_content::{append_content, AppendContent, REMODELING_CONTENT_LEAVES_PER_OP};
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_dense::replace_dense;
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_mesh_result::replace_mesh_result;
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_sparse::replace_sparse;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::exchange::{import_file, model_size, ExchangeError, Imported, ImportedKind, REMODELING_MODEL_FILE_MAXIMUM_BYTES, REMODELING_MODEL_MAXIMUM_ELEMENTS};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_asset, remodeling_mesh_content_handle_parts, RemodelingContentKind};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation, ViewModel};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-model-file")]
pub struct ImportModelFile {
    pub payload: String,
    pub name: String,
}

/// 📣️ One notice for the person who asked.
pub fn notify(message: impl Into<String>) -> Effect {
    Effect::Notify { message: message.into() }
}

/// 🩹️ The exchange's fault, worded in the language of the view that asked.
pub fn exchange_fault(error: &ExchangeError, name: &str, view: Option<&ViewModel>) -> Fault {
    let code = match error {
        ExchangeError::Format(_) => "remodeling.exchange.format",
        ExchangeError::Empty(_) => "remodeling.exchange.empty",
        ExchangeError::Codec(_) => "remodeling.exchange.codec",
        ExchangeError::NoGeometry => "remodeling.exchange.no-geometry",
        ExchangeError::TooLarge => "remodeling.exchange.too-large",
        ExchangeError::TooMany => "remodeling.exchange.too-many",
    };
    let message = match view.map(remodeling_labels) {
        Some(labels) => match error {
            ExchangeError::Format(_) => labels.exchange_unsupported.fill(&[("name", name)]).into_string(),
            ExchangeError::Empty(reason) => labels.exchange_empty.fill(&[("reason", reason)]).into_string(),
            ExchangeError::Codec(reason) => labels.exchange_unreadable.fill(&[("name", name), ("reason", reason)]).into_string(),
            ExchangeError::NoGeometry => labels.model_empty.fill(&[("name", name)]).into_string(),
            ExchangeError::TooLarge => labels.model_too_large.fill(&[("name", name), ("limit", &(REMODELING_MODEL_FILE_MAXIMUM_BYTES >> 20).to_string())]).into_string(),
            ExchangeError::TooMany => labels.model_too_many.fill(&[("name", name), ("limit", &REMODELING_MODEL_MAXIMUM_ELEMENTS.to_string())]).into_string(),
        },
        None => error.to_string(),
    };
    Fault::new(FaultOrigin::App, FaultCode::new(code), message)
}

/// 🧱️ The mutations that make `imported`'s surface or points the document's result: the content leaves first, then the
/// texture, then the result that names them.
pub fn import_mutations(scene: &RemodelingSnapshot, imported: &Imported) -> Vec<RemodelingMutation> {
    let next = imported.scene.as_ref();
    if imported.kind == ImportedKind::Points {
        let mut mutations = vec![replace_sparse(next.results.sparse.clone())];
        if scene.results.dense.is_some() {
            mutations.push(replace_dense(None));
        }
        return mutations;
    }
    let mut mutations = Vec::new();
    if let Some((content_id, _)) = remodeling_mesh_content_handle_parts(&next.results.mesh.mesh) {
        if let Some(artifact) = next.durable_artifacts.get(content_id).filter(|_| scene.durable_artifacts.get(content_id).is_none()) {
            mutations.extend(artifact.chunks.chunks(REMODELING_CONTENT_LEAVES_PER_OP).enumerate().map(|(group, leaves)| append_content::<RemodelingMutation>(AppendContent { content_id: content_id.to_string(), kind: RemodelingContentKind::Mesh, mime: None, width: 0, height: 0, first: (group * REMODELING_CONTENT_LEAVES_PER_OP) as u64, chunks: leaves.to_vec() })));
        }
    }
    if let Some((id, asset)) = next.results.mesh.texture_asset_id.as_deref().and_then(|id| Some((id, remodeling_asset(next, id)?))) {
        mutations.extend(stored_asset_mutations(scene, id, &asset));
    }
    mutations.push(replace_mesh_result(Box::new(next.results.mesh.clone())));
    mutations
}

/// 📥️ One picked or dropped file: a whole document is loaded, a surface or point set replaces the result in one edit.
pub fn handle_viewed(payload: &ImportModelFile, doc: &ArtifactView<'_, RemodelingSnapshot>, view: Option<&ViewModel>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let bytes = payload_from_data_url(&payload.payload).map_or_else(|| payload.payload.clone().into_bytes(), |(_, bytes)| bytes);
    let imported = import_file(&payload.name, &bytes).map_err(|error| exchange_fault(&error, &payload.name, view))?;
    let mut emit = match imported.kind {
        ImportedKind::Document => Emit { effects: vec![reset_document_effect(&imported.scene)], ..Default::default() },
        ImportedKind::Surface | ImportedKind::Points => Emit::mutations(import_mutations(doc.snapshot, &imported)),
    };
    if let Some(labels) = view.map(remodeling_labels) {
        let label = match imported.kind {
            ImportedKind::Document => labels.import_document_done,
            ImportedKind::Surface => labels.import_mesh_done,
            ImportedKind::Points => labels.import_points_done,
        };
        emit.effects.push(notify(label.fill(&[("name", &payload.name)]).into_string()));
        if imported.kind == ImportedKind::Surface {
            let size = model_size(&imported.scene);
            let notice = match imported.unit {
                Some(unit) => if unit.stated { labels.model_unit_stated } else { labels.model_unit_assumed }.fill(&[("name", &payload.name), ("size", &size), ("unit", unit.symbol)]),
                None => labels.model_size_notice.fill(&[("name", &payload.name), ("size", &size)]),
            };
            emit.effects.push(notify(notice.into_string()));
        }
        if !imported.skipped.is_empty() {
            let entities = imported.skipped.iter().map(|(kind, count)| format!("{count} {kind}")).collect::<Vec<_>>().join(", ");
            emit.effects.push(notify(labels.import_skipped_entities.fill(&[("name", &payload.name), ("entities", &entities)]).into_string()));
        }
    }
    Ok(emit)
}

/// 📥️ `importModelFile` without a presentation context.
pub fn handle(payload: &ImportModelFile, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    handle_viewed(payload, doc, None)
}
