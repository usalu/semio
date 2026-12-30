//! 🛍️ Shooting play app panel — the create catalogue: shot presets and the GLB asset preset.

use crate::editor::shooting::terminology::ShootingLabels;
use semio_ui_locale::LabelText;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

//#region 🔖️Constants
pub const SHOOTING_PLAY_BODY_CATALOGUE: &str = "shooting.play.catalogue";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_CATALOGUE_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
        group: PanelGroup::Workbench,
        body_key: Some(SHOOTING_PLAY_BODY_CATALOGUE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🛍️ One catalogue preset row: the shot format/shape pair a click adds to the document.
struct ShotPreset {
    id: &'static str,
    label: LabelText,
    format: &'static str,
    shape: &'static str,
    sheet: Option<&'static str>,
}

fn catalog_shot_item(preset: &ShotPreset) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let text = crate::editor::shooting::ui_helpers_and_io::ui_value_text;
    let entries = [("format", text(preset.format)?), ("shape", text(preset.shape)?)];
    let sheet = preset.sheet.map(|sheet| text(sheet).map(|sheet| ("sheet", sheet))).transpose()?;
    let args = crate::editor::shooting::ui_helpers_and_io::ui_value_map(entries.into_iter().chain(sheet))?;
    crate::editor::shooting::ui_helpers_and_io::tree_item_with_icon(format!("shooting-play-catalogue.{}", preset.id), preset.label, "camera", crate::editor::shooting::ui_helpers_and_io::shooting_action("addShot", Some(args)))
}

pub fn render(labels: &ShootingLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let presets = [
        ShotPreset { id: "svg-rect", label: labels.svg_rectangle, format: "svg", shape: "rectangle", sheet: None },
        ShotPreset { id: "png-rect", label: labels.png_rectangle, format: "png", shape: "rectangle", sheet: None },
        ShotPreset { id: "svg-ellipse", label: labels.svg_ellipse, format: "svg", shape: "ellipse", sheet: None },
        ShotPreset { id: "png-ellipse", label: labels.png_ellipse, format: "png", shape: "ellipse", sheet: None },
        ShotPreset { id: "svg-a4", label: labels.a4_drawing, format: "svg", shape: "rectangle", sheet: Some("a4-landscape") },
    ];
    let assets = [labels.model_asset];
    PanelTreeBuilder::new("shooting-play-catalogue")?
        .window_section(windows, "shooting-play-catalogue.shots", Some(crate::editor::shooting::ui_helpers_and_io::ui_label(labels.add_shot.as_str())?), true, &presets, catalog_shot_item)?
        .window_section(windows, "shooting-play-catalogue.assets", Some(crate::editor::shooting::ui_helpers_and_io::ui_label(labels.add_asset.as_str())?), true, &assets, |label| {
            crate::editor::shooting::ui_helpers_and_io::tree_item_with_icon("shooting-play-catalogue.asset.glb", *label, "box", crate::editor::shooting::ui_helpers_and_io::shooting_action("importAssetRequest", None))
        })?
        .build()
}

//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
