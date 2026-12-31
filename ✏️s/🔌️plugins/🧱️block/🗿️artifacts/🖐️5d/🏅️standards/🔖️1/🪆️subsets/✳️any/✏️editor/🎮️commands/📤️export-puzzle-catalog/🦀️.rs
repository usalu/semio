//! 📤️ The direct Puzzle Catalog download command.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_s_artifact_block_5d_mutations::Block5dMutation;
use crate::config::{Block5dConfig, Block5dConfigMutation};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "exportPuzzleCatalog")]
#[value(rename_all = "camelCase")]
pub struct ExportPuzzleCatalog {
    #[value(default)]
    pub retained_zip_transport: Option<String>,
}

/// 📦️ Invokes the exact catalog writer for a typed direct command.
pub fn handle(
    payload: &ExportPuzzleCatalog, doc: &ArtifactView<'_, Block5dSnapshot>, cfg: &ConfigView<'_, Block5dConfig>,
) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    if payload.retained_zip_transport.is_some() { return Err(Fault::from("retained-catalog-requires-retained-work")); }
    super::export_snapshot::handle(&super::export_snapshot::ExportSnapshot { format: "puzzle-catalog".into(), retained_zip_transport: None }, doc, cfg)
}

/// 📦️ Prepares a revision-bound host-resolved catalog when the exact retained transport is selected.
pub fn retained_effect(snapshot: &Block5dSnapshot, revision: [u8; 32]) -> Result<Option<semio_framework::kernel::Effect>, Fault> {
    let plan = match semio_s_artifact_block_5d_io_write::puzzle_catalog::puzzle5d_geometry_plan(snapshot, revision) {
        Ok(plan) => plan,
        Err("no-catalog-byte-file") => return Ok(None),
        Err(error) => return Err(semio_s_plugin_block_exchange::puzzle_catalog_export_fault(error)),
    };
    semio_framework_pack_json::bounded_json_len(&plan, 255 * 1024).ok_or_else(|| Fault::from("retained-catalog-plan-too-large"))?;
    Ok(Some(semio_framework::kernel::Effect::DownloadMediaExport {
        filename: semio_s_plugin_block_exchange::retained_catalog_filename(&snapshot.part_kind.name),
        mime_type: "application/zip".into(),
        data: plan.to_string(),
        encoding: Some("retained-zip-v1".into()),
    }))
}
