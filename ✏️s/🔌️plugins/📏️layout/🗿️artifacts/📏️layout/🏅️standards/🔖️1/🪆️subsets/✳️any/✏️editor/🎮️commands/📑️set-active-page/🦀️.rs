//! 👁️ 👁️ Layout play app commands command — `set-active-page`.


use crate::faults::WINDOW_REQUIRED;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use crate::config::{LayoutConfigMutation, LayoutConfig};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "active-page")]
pub struct SetActivePage {
    pub page_id: String,
}

/// 🪟️ `setActivePage` writes the addressed window's config in its window router; the app reducer has no window to write and refuses with [`WINDOW_REQUIRED`].
pub fn handle(_payload: &SetActivePage, _doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Err(WINDOW_REQUIRED.fault())
}
