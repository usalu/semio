//! ☑️ Layout window action — `set-window-option`: switches one chrome option of the addressed Blueprint window. The window's own router writes its config; the document stays untouched.


use crate::faults::WINDOW_REQUIRED;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use crate::config::{LayoutConfigMutation, LayoutConfig};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

pub const SHOW_GUIDES: &str = "showGuides";
pub const SHOW_MARGINS: &str = "showMargins";
pub const SHOW_INHERITED_FRAMES: &str = "showInheritedFrames";
pub const SHOW_RULERS: &str = "showRulers";
pub const SNAPPING: &str = "snapping";

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-window-option")]
pub struct SetWindowOption {
    pub surface_id: Option<String>,
    pub option: String,
    pub enabled: bool,
}

/// 🪟️ The app reducer has no window whose chrome option it could switch and refuses with [`WINDOW_REQUIRED`].
pub fn handle(_payload: &SetWindowOption, _doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Err(WINDOW_REQUIRED.fault())
}
