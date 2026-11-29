//! 🗿️ Space index app panel — the artifact tree: the artifacts the space's directory read model indexes.

use crate::editor::space_index::config::SpaceIndexConfig;
use crate::editor::space_index::{pick_item, SPACE_INDEX_INTERACTION_ARTIFACTS, SPACE_INDEX_CONTROLLER_ID};
use crate::standards::v1::subsets::any::schema::snapshot::SpaceIndexTableLabels;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract::Label;
use semio_ui_locale::LocalizedLabel;

//#region 🔖️Constants
pub const SPACE_INDEX_BODY_ARTIFACT: &str = "s.space.artifact";
pub const SPACE_INDEX_ARTIFACT_PANEL: &str = "s-space-artifact";
pub const SPACE_INDEX_ARTIFACT_SECTION: &str = "s-space-artifact.artifacts";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Artefakt"),
        group: PanelGroup::Workbench,
        body_key: Some(SPACE_INDEX_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🕹️ Item ids are the raw artifact ids `SpaceIndexEditor::interaction_topology` registers for the `artifacts` domain, so the
/// framework stamps selection/hover presence and prunes stale ids from that topology; rows carry no binding of their own.
///
/// 🪟️ The single section is windowed: a space indexes an unbounded number of artifacts, the host's `TreeWindows` decide the slice
/// and the section stamps its full `total`.
pub fn render(config: &SpaceIndexConfig, labels: &SpaceIndexTableLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let heading = Label::try_from(labels.table_name.as_str()).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "artifact heading admission failed"))?;
    PanelTreeBuilder::new(SPACE_INDEX_ARTIFACT_PANEL)?
        .window_section_or_placeholder(
            windows,
            SPACE_INDEX_ARTIFACT_SECTION,
            Some(heading),
            true,
            &config.indexed_artifacts,
            |row| pick_item(row.id.as_str(), if row.name.is_empty() { row.id.clone() } else { row.name.clone() }, Some(row.kind_id.clone()), "artifact"),
            labels.none_placeholder.as_str(),
        )?
        .interaction_domain(SPACE_INDEX_CONTROLLER_ID, SPACE_INDEX_INTERACTION_ARTIFACTS)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
