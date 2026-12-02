//! 📄️ Shooting play app panel — the document tree: shots and assets of the current snapshot.

use crate::editor::shooting::terminology::ShootingLabels;
use crate::editor::shooting::ui_helpers_and_io::{ui_label, ui_value_list, ui_value_map, ui_value_text, SHOOTING_INTERACTION_DOMAIN, SHOOTING_PLAY_CONTROLLER_ID};
use crate::ShootingSnapshot;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::row_target;
use semio_plugin::{Buildable, HasBase};
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;

//#region 🔖️Constants
pub const SHOOTING_PLAY_BODY_ARTIFACT: &str = "shooting.play.artifact";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(SHOOTING_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🌳️ One shot row. The `assets` domain does not cover shots, so the row only names its entity and selects it through
/// the one `setShotSelection` activation — a view-only verb that never mutates the document.
fn shot_item(shot: &crate::ShootingShot) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let admission = || semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "shooting shot row admission failed");
    let ids = ui_value_list([ui_value_text(&shot.id)?])?;
    let args = ui_value_map([("shotIds", ids)])?;
    semio_ui_contract::tree_item(ui_label(&shot.label)?)
        .try_id(format!("shooting-shot:{}", shot.id))
        .map_err(|_| admission())?
        .icon(semio_plugin::UiText::try_from_str("camera").ok_or_else(admission)?)
        .target(row_target(SHOOTING_PLAY_CONTROLLER_ID, Some(args), Some("setShotSelection"))?)
        .try_build()
        .map_err(|_| admission())
}

/// 🌳️ One asset row, keyed by its RAW id and granularity `asset`: the tree-level `assets` domain binding makes it a pick
/// target, so the row authors no argument map of its own.
fn asset_item(asset: &crate::ShootingAsset) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let admission = || semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "shooting asset row admission failed");
    semio_ui_contract::tree_item(ui_label(&asset.name)?)
        .try_id(&asset.id)
        .map_err(|_| admission())?
        .icon(semio_plugin::UiText::try_from_str("box").ok_or_else(admission)?)
        .granularity(semio_plugin::UiText::try_from_str("asset").ok_or_else(admission)?)
        .try_build()
        .map_err(|_| admission())
}

pub fn render(snapshot: &ShootingSnapshot, labels: &ShootingLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    PanelTreeBuilder::new("shooting-play-document")?
        .window_section(windows, "shooting-play-document.shots", Some(ui_label(labels.shots.as_str())?), true, &snapshot.shots, shot_item)?
        .window_section(windows, "shooting-play-document.assets", Some(ui_label(labels.assets.as_str())?), true, &snapshot.assets, asset_item)?
        .interaction_domain(SHOOTING_PLAY_CONTROLLER_ID, SHOOTING_INTERACTION_DOMAIN)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
