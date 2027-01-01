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
pub fn retained_publication(snapshot: &Block5dSnapshot, revision: [u8; 32]) -> Result<Option<semio_s_plugin_block_exchange::Publication>, Fault> {
    let plan = match semio_s_artifact_block_5d_io_write::puzzle_catalog::puzzle5d_geometry_plan(snapshot, revision) {
        Ok(plan) => plan,
        Err("no-catalog-byte-file") => return Ok(None),
        Err(error) => return Err(semio_s_plugin_block_exchange::puzzle_catalog_export_fault(error)),
    };
    semio_s_plugin_block_exchange::retained_catalog_publication(&snapshot.part_kind.name, &plan).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_pack_json::{from_json_str, parse, JsonMemberPolicy};
    use semio_s_plugin_block_exchange::Publication;

    fn glb_of_size(length: usize) -> Vec<u8> {
        let mut bytes = vec![59; length];
        bytes[..4].copy_from_slice(b"glTF");
        bytes[4..8].copy_from_slice(&2u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&(length as u32).to_le_bytes());
        bytes[12..16].copy_from_slice(&4u32.to_le_bytes());
        bytes[16..24].copy_from_slice(b"JSON{}  ");
        bytes[24..28].copy_from_slice(&((length - 32) as u32).to_le_bytes());
        bytes[28..32].copy_from_slice(b"BIN\\0");
        bytes
    }

    #[test]
    fn retained_export_pages_large_mixed_plans_and_keeps_small_plans_inline() {
        let law = parse(include_str!("plan-limit.json"), JsonMemberPolicy::Reject).unwrap();
        let geometry = parse(include_str!("../../../../../../../../../🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), JsonMemberPolicy::Reject).unwrap();
        let mut block: Block5dSnapshot = from_json_str(&geometry["source"].to_string(), JsonMemberPolicy::Reject).unwrap();
        let stored_bytes = law["storedBytes"].as_u64().unwrap();
        let reference = format!("semio-blob:{}:{stored_bytes}b", "a".repeat(64));
        block.representations[0].mesh_url = Some(reference.clone());
        block.representations[1].mesh_url = None;
        let revision = [0x2a; 32];
        let Some(Publication::Inline(effects)) = retained_publication(&block, revision).unwrap() else { panic!("small plan must fit inline"); };
        let [semio_framework::kernel::Effect::DownloadMediaExport { mime_type, encoding, data, .. }] = effects.as_slice() else { panic!("inline retained ZIP effect"); };
        assert_eq!(mime_type, "application/zip");
        assert_eq!(encoding.as_deref(), Some("retained-zip-v1"));
        assert!(data.len() <= law["inlinePlanBytes"].as_u64().unwrap() as usize);

        let raw = glb_of_size(law["largeInlineGlbBytes"].as_u64().unwrap() as usize);
        let b64 = semio_framework_value::base64_standard_encode(&raw);
        block.representations[1].mesh_url = Some(format!("data:model/gltf-binary;base64,{b64}"));
        let Some(Publication::Segmented(download)) = retained_publication(&block, revision).unwrap() else { panic!("large plan must be paged"); };
        assert_eq!(download.mime_type, law["mimeType"].as_str().unwrap());
        assert_eq!(download.encoding.as_deref(), Some("identity"));
        assert!(download.filename.ends_with(".puzzle-catalog.zip"));
        let total = download.chunks.bytes();
        assert!(total > law["inlinePlanBytes"].as_u64().unwrap() as usize);
        assert!(total <= law["pagedPlanBytes"].as_u64().unwrap() as usize);
        let mut bytes = Vec::new();
        while let Some(page) = download.chunks.take_chunk().unwrap() {
            assert!(page.len() <= semio_plugin::app::ArtifactOutputChunks::CHUNK_BYTES);
            bytes.extend_from_slice(&page);
        }
        let plan = parse(std::str::from_utf8(&bytes).unwrap(), JsonMemberPolicy::Reject).unwrap();
        assert_eq!(plan["revision"].as_str().unwrap(), "2a".repeat(32));
        assert_eq!(plan["entries"][1]["reference"].as_str(), Some(reference.as_str()));
        assert_eq!(plan["entries"][2]["base64"].as_str(), Some(b64.as_str()));
        assert_eq!(plan["entries"][2]["path"].as_str(), Some("meshes/1.glb"));
    }
}
