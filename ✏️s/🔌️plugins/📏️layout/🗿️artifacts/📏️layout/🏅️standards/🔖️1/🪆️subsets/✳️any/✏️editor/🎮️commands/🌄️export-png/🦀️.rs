//! 🐚️ 🐚️ Layout play app commands command — `export-png`.


use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use crate::config::{LayoutConfigMutation, LayoutConfig};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-png")]
pub struct ExportPng {
    pub page_id: Option<String>,
    pub pages: Option<String>,
    pub scale: Option<f64>,
    pub dpi: Option<u32>,
}

pub fn handle(_payload: &ExportPng, _doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Err(Fault::from("layout-export-job-only"))
}
