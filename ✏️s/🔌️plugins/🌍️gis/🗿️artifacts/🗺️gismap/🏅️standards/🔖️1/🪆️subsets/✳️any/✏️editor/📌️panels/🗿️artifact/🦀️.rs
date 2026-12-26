//! 📄️ GIS 2D play app panel — the document tree: the map's layer stack, selectable.
//!
//! 🪟️ The layer section is virtualised the framework way: it publishes its FULL extent through
//! `TreeWindow { total, offset }` and materialises only the slice the host asked for
//! (`ViewModel::tree_windows`, read once per render as [`TreeWindows`]). There is no page cursor and
//! no `+N` continuation row, and the same law holds when the roster stops being a compile-time array.
//!
//! 🎯️ Rows carry a `granularity` and no binding of their own: the tree root owns the single
//! `interactionSelect` binding [`PanelTreeBuilder::interaction_domain`] stamps, and every row is
//! keyed by its RAW layer id, which is what the framework matches selection presence against.

use crate::editor::gis2d::modes::edit::windows::map::config::{layer_visible, MapWindowConfig};
use crate::editor::gis2d::terminology::{gis2d_layer_label, Gis2dPlayLabels};
use crate::editor::gis2d::{ui_label, ui_value_map, ui_value_text, GIS2D_FEATURE_GRANULARITY, GIS2D_INTERACTION_DOMAIN, GIS2D_LAYER_GRANULARITY, GIS2D_PLAY_APP_ID, GIS_MAP_LAYER_IDS};
use crate::{GisMapSnapshot, MapFeature};
use semio_plugin::plugin_app_close_prelude::RowActionPlacement;
use semio_plugin::row_action;
use semio_plugin::{Buildable, HasBase};
use semio_plugin::row_target;
use semio_plugin::tree_window_item;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;

//#region 🔖️Constants
pub const GIS2D_PLAY_BODY_ARTIFACT: &str = "gis2d.play.artifact";
pub const GIS2D_PLAY_DOCUMENT_ROOT: &str = "gis2d-play-document";
pub const GIS2D_PLAY_DOCUMENT_LAYERS: &str = "gis2d-play-document.layers";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(GIS2D_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🌳️ One feature row, keyed by its RAW feature id: a pick target of the `features` domain at `feature` granularity.
fn feature_item(feature: &MapFeature) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let admission = || semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "gis feature row admission failed");
    let name = feature.data.get("label").and_then(|value| value.as_str()).filter(|name| !name.trim().is_empty() && *name != feature.id && semio_plugin::UiText::try_from_str(name).is_some());
    let mut node = semio_plugin::tree_item_desc(&feature.id, ui_label(name.unwrap_or(&feature.id))?, name.map(|_| feature.id.clone()))?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.icon = Some(semio_plugin::UiText::try_from_str("crosshair").ok_or_else(admission)?);
        props.granularity = Some(semio_plugin::UiText::try_from_str(GIS2D_FEATURE_GRANULARITY).ok_or_else(admission)?);
    }
    Ok(node)
}

/// 🌳️ One layer row, keyed by its RAW layer id: the pick is the tree's domain selection; the one row verb is its
/// visibility, named against the row's own target so a stale view sets a value and never flips one.
fn layer_item(windows: &TreeWindows<'_>, id: &str, icon: &str, cfg: &MapWindowConfig, labels: &Gis2dPlayLabels, features: &[MapFeature]) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let admission = || semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "gis layer row admission failed");
    let visible = layer_visible(cfg, id);
    let args = ui_value_map([("layerId", ui_value_text(id)?)])?;
    let item = semio_ui_contract::tree_item(ui_label(gis2d_layer_label(id, labels))?)
        .try_id(id)
        .map_err(|_| admission())?
        .icon(semio_plugin::UiText::try_from_str(icon).ok_or_else(admission)?)
        .granularity(semio_plugin::UiText::try_from_str(GIS2D_LAYER_GRANULARITY).ok_or_else(admission)?)
        .dimmed(!visible)
        .target(row_target(GIS2D_PLAY_APP_ID, Some(args), None)?)
        .try_row_action(row_action(if visible { "eye-off" } else { "eye" }, if visible { labels.hide.as_str() } else { labels.show.as_str() }, "toggleLayerVisibility", RowActionPlacement::Row)?)
        .map_err(|(_, _)| admission())?;
    if features.is_empty() {
        return item.try_build().map_err(|_| admission());
    }
    tree_window_item(windows, item, id, false, features, feature_item)
}

pub fn render(snapshot: &GisMapSnapshot, cfg: &MapWindowConfig, labels: &Gis2dPlayLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    PanelTreeBuilder::new(GIS2D_PLAY_DOCUMENT_ROOT)?
        .window_section(windows, GIS2D_PLAY_DOCUMENT_LAYERS, Some(ui_label(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL)?), true, GIS_MAP_LAYER_IDS, |(id, _, icon)| {
            let features: &[MapFeature] = match *id {
                "positions" => &snapshot.positions,
                "routes" => &snapshot.routes,
                "regions" => &snapshot.regions,
                _ => &[],
            };
            layer_item(windows, id, icon, cfg, labels, features)
        })?
        .interaction_domain(GIS2D_PLAY_APP_ID, GIS2D_INTERACTION_DOMAIN)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
