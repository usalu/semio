//! 🛍️ Raster play app panel — the layer-kind catalogue.

use crate::terminology::RasterPlayLabels;
use crate::ui_label;
use semio_plugin::tree_item_desc;
use semio_plugin::BuiltNode;
use semio_ui_locale::LabelText;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

//#region 🔖️Constants
pub const RASTER_PLAY_BODY_CATALOGUE: &str = "raster.play.catalogue";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_CATALOGUE_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
        group: PanelGroup::Workbench,
        body_key: Some(RASTER_PLAY_BODY_CATALOGUE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🛍️ The fixed layer-kind roster, windowed like any other section so the host owns its open state and
/// the panel never truncates. Deliberately bound to NO interaction domain: a catalogue row is an
/// offer, not a document target.
pub fn render(labels: &RasterPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let rows: [(&str, LabelText); 13] = [("raster-catalogue.pixel", labels.catalogue_pixel), ("raster-catalogue.group", labels.catalogue_group), ("raster-catalogue.adjustment", labels.catalogue_adjustment), ("raster-catalogue.levels", labels.catalogue_levels), ("raster-catalogue.curves", labels.catalogue_curves), ("raster-catalogue.hueSaturation", labels.catalogue_hue_saturation), ("raster-catalogue.colorBalance", labels.catalogue_color_balance), ("raster-catalogue.threshold", labels.catalogue_threshold), ("raster-catalogue.posterize", labels.catalogue_posterize), ("raster-catalogue.noise", labels.catalogue_noise), ("raster-catalogue.exposure", labels.catalogue_exposure), ("raster-catalogue.vibrance", labels.catalogue_vibrance), ("raster-catalogue.lut", labels.catalogue_lut)];
    PanelTreeBuilder::new("raster-catalogue")?.window_section(windows, "raster-catalogue.layer-kinds", Some(ui_label(labels.layer_kinds.as_str())?), true, &rows, |row| tree_item_desc(row.0, ui_label(row.1.as_str())?, None))?.build()
}
//#endregion 🔖️Render
