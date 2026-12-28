//! 📥️ Opens the `.cube` picker for the filter draft, or for the lookup table adjustment layers it names.
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, RequestId};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// 📏️ The largest picked file: the store holds one text field of this size, a table up to about 5³.
pub const MAX_CUBE_BYTES: u32 = semio_s_artifact_raster_raster_model::RASTER_OWNED_FIELD_BYTES as u32;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-cube")]
pub struct ImportCube {
    pub layer_ids: Vec<String>,
}

pub fn handle(payload: &ImportCube, _: &ArtifactView<'_, RasterSnapshot>, _: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let layers = DslValue::Array(payload.layer_ids.iter().cloned().map(DslValue::String).collect());
    Ok(Emit::effect(Effect::RequestFileOpen { req: RequestId(0x5253_4355), accept: ".cube".into(), read_as: Some("text".into()), import_action: "importCubeFile".into(), args: Some(DslValue::Object(vec![("layerIds".into(), layers)])), multiple: false, max_file_bytes: Some(MAX_CUBE_BYTES) }))
}

#[path = "📄️file/🦀️.rs"]
pub mod file;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
