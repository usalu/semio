//! ✅️ Commit what was typed into the on-canvas text editor.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// ✅️ The `commit-text-edit` payload: the overlay id `new:<x>,<y>` or `layer:<id>` and the typed text.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "commit-text-edit")]
#[value(rename_all = "camelCase")]
pub struct CommitTextEdit {
    pub id: String,
    pub value: String,
}

/// 🧵️ Rendering is admitted only through the resumable content work.
pub fn handle(_payload: &CommitTextEdit, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(Fault::from("raster.commit-text-edit-requires-retained-work"))
}
