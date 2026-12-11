//! 🌱️ A page-addressed Drawing creation command.
use crate::config::{LayoutConfig, LayoutConfigMutation};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "create-page-drawing")]
pub struct CreatePageDrawing { pub page_id: String }

/// 🧵️ Creation requires the original retained Store and child ownership lane.
pub fn handle(_: &CreatePageDrawing, _: &ArtifactView<'_, LayoutSnapshot>, _: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Err(Fault::from("layout-page-drawing-requires-retained-command"))
}
