//! 📄️ Shooting play app panel — the document tree: shots and assets of the current snapshot.

use crate::editor::shooting::terminology::ShootingLabels;
use crate::editor::shooting::ui_helpers_and_io::{shooting_action, SHOT_ROW_PREFIX, ui_label, ui_value_list, ui_value_map, ui_value_text, SHOOTING_INTERACTION_DOMAIN, SHOOTING_PLAY_CONTROLLER_ID};
use crate::ShootingSnapshot;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::{row_action, row_target, ui_node_list, RowActionPlacement};
use semio_plugin::{Buildable, HasBase};
use semio_plugin::PanelTreeBuilder;
use semio_ui_contract::{UiFixedMap, UiText, TREE_ROW_REORDER_MIME};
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
/// 🧲️ The payload a dragged shot row hands to `dropShots`, which also marks the row as a drop place.
fn reorder_data(shot_id: &str) -> semio_plugin::UiAssemblyResult<UiFixedMap<UiText>> {
    let admission = || semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "shooting shot drag data admission failed");
    let payload = semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("shotIds".into(), semio_framework_pack_json::Value::Array(vec![semio_framework_pack_json::Value::String(shot_id.into())]))]));
    let mut data = UiFixedMap::default();
    data.try_push(UiText::try_from_str(TREE_ROW_REORDER_MIME).ok_or_else(admission)?, UiText::try_from_str(&payload).ok_or_else(admission)?).map_err(|_| admission())?;
    Ok(data)
}

/// 🌳️ One shot row. The `assets` domain does not cover shots, so the row only names its entity: activating it selects the
/// shot active. Its verbs, kept in the context menu so that the name stays readable, add it to or
/// remove it from the selection, or delete it.
fn shot_item(shot: &crate::ShootingShot, active: bool, selected: &[String], labels: &ShootingLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let admission = || semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "shooting shot row admission failed");
    let ids = ui_value_list([ui_value_text(&shot.id)?])?;
    let args = ui_value_map([("shotIds", ids), ("shotId", ui_value_text(&shot.id)?)])?;
    let chosen = selected.contains(&shot.id);
    let mut toggle = row_action(if chosen { "square-check" } else { "square" }, labels.select_shot.as_str(), "toggleShotSelection", RowActionPlacement::Menu)?;
    toggle.pressed = Some(chosen);
    let mut item = semio_ui_contract::tree_item(ui_label(&shot.label)?)
        .try_id(format!("{SHOT_ROW_PREFIX}{}", shot.id))
        .map_err(|_| admission())?
        .icon(semio_plugin::UiText::try_from_str("camera").ok_or_else(admission)?)
        .selected(chosen || (selected.is_empty() && active))
        .draggable(true)
        .drag_data(reorder_data(&shot.id)?)
        .target(row_target(SHOOTING_PLAY_CONTROLLER_ID, Some(args), Some("setActiveShot"))?);
    if active {
        item = item.description(semio_plugin::UiText::try_from_str(labels.active_row.as_str()).ok_or_else(admission)?);
    }
    for action in [toggle, row_action("trash-2", labels.delete_shot.as_str(), "deleteShots", RowActionPlacement::Menu)?] {
        item = item.try_row_action(action).map_err(|_| admission())?;
    }
    item.try_build().map_err(|_| admission())
}

/// 🌳️ One verb over the selected shots (else the active one); its activation carries no shot ids.
fn selection_item(id: &str, icon: &str, label: &str, verb: &str, direction: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let admission = || semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "shooting selection row admission failed");
    let args = direction.map(|direction| ui_value_map([("direction", ui_value_text(direction)?)])).transpose()?;
    semio_ui_contract::tree_item(ui_label(label)?)
        .try_id(format!("shooting-play-document.selection.{id}"))
        .map_err(|_| admission())?
        .icon(semio_plugin::UiText::try_from_str(icon).ok_or_else(admission)?)
        .target(row_target(SHOOTING_PLAY_CONTROLLER_ID, args, Some(verb))?)
        .try_build()
        .map_err(|_| admission())
}

/// 🌳️ One asset row, keyed by its RAW id and granularity `asset`: the tree-level `assets` domain binding makes it a pick
/// target. Its target shows the asset and names it for the context menu verbs: replace the model, delete.
fn asset_item(asset: &crate::ShootingAsset, active: bool, labels: &ShootingLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let admission = || semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "shooting asset row admission failed");
    let args = ui_value_map([("assetId", ui_value_text(&asset.id)?)])?;
    let mut item = semio_ui_contract::tree_item(ui_label(&asset.name)?)
        .try_id(&asset.id)
        .map_err(|_| admission())?
        .icon(semio_plugin::UiText::try_from_str("box").ok_or_else(admission)?)
        .granularity(semio_plugin::UiText::try_from_str("asset").ok_or_else(admission)?)
        .target(row_target(SHOOTING_PLAY_CONTROLLER_ID, Some(args), Some("setActiveAsset"))?);
    if active {
        item = item.description(semio_plugin::UiText::try_from_str(labels.active_row.as_str()).ok_or_else(admission)?);
    }
    for (icon, label, verb) in [("refresh-cw", labels.replace_model.as_str(), "replaceAssetRequest"), ("box", labels.replace_with_brep.as_str(), "openBrepPicker"), ("trash-2", labels.delete_asset.as_str(), "deleteAsset")] {
        item = item.try_row_action(row_action(icon, label, verb, RowActionPlacement::Menu)?).map_err(|_| admission())?;
    }
    item.try_build().map_err(|_| admission())
}

pub fn render(snapshot: &ShootingSnapshot, selected: &[String], labels: &ShootingLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let active_shot = crate::active_shot(snapshot).map(|shot| shot.id.as_str());
    let active_asset = crate::active_asset(snapshot).map(|asset| asset.id.as_str());
    let mut panel = PanelTreeBuilder::new("shooting-play-document")?
        .window_section(windows, "shooting-play-document.shots", Some(ui_label(labels.shots.as_str())?), true, &snapshot.shots, |shot| shot_item(shot, active_shot == Some(shot.id.as_str()), selected, labels))?;
    if !snapshot.shots.is_empty() {
        let actions = ui_node_list([
            selection_item("duplicate", "copy", labels.duplicate_shots.as_str(), "duplicateShots", None),
            selection_item("up", "arrow-up", labels.move_shots_up.as_str(), "moveShots", Some("up")),
            selection_item("down", "arrow-down", labels.move_shots_down.as_str(), "moveShots", Some("down")),
            selection_item("delete", "trash-2", labels.delete_shot.as_str(), "deleteShots", None),
        ])?;
        let count = crate::editor::shooting::ui_helpers_and_io::target_shots(snapshot, &[], selected).len();
        panel = panel.section("shooting-play-document.selection", Some(ui_label(&format!("{}: {count}", labels.selected_shots.as_str()))?), true, actions)?;
    }
    panel
        .window_section(windows, "shooting-play-document.assets", Some(ui_label(labels.assets.as_str())?), true, &snapshot.assets, |asset| asset_item(asset, active_asset == Some(asset.id.as_str()), labels))?
        .interaction_domain(SHOOTING_PLAY_CONTROLLER_ID, SHOOTING_INTERACTION_DOMAIN)?
        .drop_action(shooting_action("dropShots", None)?.0)
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
