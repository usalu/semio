//! 🗂️ Lowpoly play app panel — the active object's paint layer stack.

use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::{active_object, LowpolyView};
use semio_s_artifact_lowpoly_lowpoly_kit::{lowpoly_controller_id, ui_label, ui_value_map, ui_value_number};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyPaintLayer;
use semio_plugin::{Buildable, HasBase};
use semio_plugin::row_target;
use semio_ui_contract as ui;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;

//#region 🔖️Constants
pub const LOWPOLY_PLAY_BODY_LAYERS: &str = "lowpoly.play.layers";
const LOWPOLY_PANEL_TAB_LAYERS_ID: &str = "framework.panel.layers";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(LOWPOLY_PANEL_TAB_LAYERS_ID.into()), label: LocalizedLabel::native("Layers", "Ebenen"), group: PanelGroup::Workbench, body_key: Some(LOWPOLY_PLAY_BODY_LAYERS.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🗂️ One paint-layer row: its stack index is the row target's argument and `setActivePaintLayer` the verb a click on the row fires. The layers panel
/// binds no interaction domain — a paint layer is not a mesh pick target — so the row selects through its own target.
fn layer_row(index: usize, layer: &LowpolyPaintLayer) -> UiAssemblyResult<BuiltNode> {
    let full = || PluginAssemblyError::new("ui.fixed-capacity", "lowpoly layer row admission failed");
    let target = row_target(lowpoly_controller_id(), Some(ui_value_map([("layerIndex", ui_value_number(index as f64))])?), Some("setActivePaintLayer"))?;
    ui::tree_item(ui_label(&layer.name)?)
        .try_id(format!("lowpoly-layer:{index}"))
        .map_err(|_| full())?
        .description(UiText::try_from_string(format!("{} · {}", layer.opacity, layer.blend_mode)).map_err(|_| full())?)
        .icon(UiText::try_from_str("layers").ok_or_else(full)?)
        .target(target)
        .try_build()
        .map_err(|_| full())
}

pub fn render(view: LowpolyView<'_>, labels: &LowpolyLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let object = active_object(view);
    let layers = object.map_or(&[][..], |entry| entry.paint_layers.as_slice());
    let active_layer = view.config.active_paint_layer;
    let entries: Vec<_> = layers.iter().enumerate().collect();
    PanelTreeBuilder::new("lowpoly-play-layers")?
        .window_section(windows, "lowpoly-play-layers.paint", Some(ui_label(labels.paint_layers.as_str())?), true, &entries, |(index, layer)| layer_row(*index, layer))?
        .selected([format!("lowpoly-layer:{active_layer}")])?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
