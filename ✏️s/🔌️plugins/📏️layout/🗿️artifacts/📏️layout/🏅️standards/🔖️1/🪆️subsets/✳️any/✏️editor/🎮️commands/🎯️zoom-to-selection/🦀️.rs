//! 🔭️ Layout window action — `zoom-to-selection`: fits the selected frames into the addressed window. The window's own router writes the camera; the document stays untouched.


use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use crate::config::{LayoutConfigMutation, LayoutConfig};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "zoom-to-selection")]
pub struct ZoomToSelection {
    pub surface_id: Option<String>,
}

pub fn handle(_payload: &ZoomToSelection, _doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Ok(Emit::default())
}
