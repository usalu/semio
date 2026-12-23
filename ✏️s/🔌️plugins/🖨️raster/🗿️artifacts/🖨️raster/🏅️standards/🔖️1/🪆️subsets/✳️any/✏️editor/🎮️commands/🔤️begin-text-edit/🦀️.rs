//! 🔤️ Open the on-canvas text editor on `new:<x>,<y>` or `layer:<id>`.

use crate::config::{RasterConfig, RasterConfigMutation, RasterPaintTools};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// 🔤️ The `begin-text-edit` payload.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "begin-text-edit")]
pub struct BeginTextEdit {
    pub id: String,
}

/// 🔤️ Stores the open editor in the session config.
pub fn handle(payload: &BeginTextEdit, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let tools = RasterPaintTools { text_edit: payload.id.clone(), ..cfg.snapshot.paint_tools.clone() };
    if !tools.valid() {
        return Err(crate::commands::paint_refusal::raster_fault("raster.content.not-editable"));
    }
    Ok(if tools == cfg.snapshot.paint_tools { Emit::default() } else { Emit::config(vec![RasterConfigMutation::SetPaintTools(tools)]) })
}
