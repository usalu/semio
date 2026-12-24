//! 🛍️ CAD play app panel — the typology catalogue: one clickable row per creatable object typology.

use semio_s_artifact_cad_cad_kit::{editor::cad::terminology::typology_label, editor::cad::terminology::CadLabels};
use semio_s_artifact_cad_cad_kit::{cad_action, cad_tree_item, cad_typology_tool, ui_label, ui_value_map, ui_value_text, TYPOLOGY_CATALOG};
use semio_s_artifact_cad_cad_model::snapshot::CadPaneId;
use semio_plugin::BuiltNode;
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
pub const CAD_PLAY_BODY_CATALOGUE: &str = "cad.play.catalogue";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_CATALOGUE_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
        group: PanelGroup::Workbench,
        body_key: Some(CAD_PLAY_BODY_CATALOGUE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🛍️ A catalogue row starts the tool that draws its typology, so the object is placed with a preview, in the first of
/// `views` (the focused one leads) that offers such a tool; without one the row adds the object directly. The section is
/// windowed like any other list so the host owns its open/scroll state.
pub fn build_catalogue_tree(labels: &CadLabels, windows: &TreeWindows<'_>, views: &[(CadPaneId, &str)]) -> UiAssemblyResult<BuiltNode> {
    PanelTreeBuilder::new("cad-play-catalogue")?
        .window_section(windows, "cad-play-catalogue.typologies", Some(ui_label(labels.typologies.as_str())?), true, TYPOLOGY_CATALOG, |entry| {
            let action = match views.iter().find_map(|(pane, window)| cad_typology_tool(*pane, entry.typology).map(|tool| (tool, *window))) {
                Some((tool, window)) => cad_action("engagementPossibleSelect", Some(ui_value_map([("possibleId", ui_value_text(&tool.id)?), ("windowId", ui_value_text(window)?)])?))?,
                None => cad_action("addObject", Some(ui_value_map([("modelDefinitionId", ui_value_text(entry.model_definition_id)?), ("typology", ui_value_text(entry.typology)?)])?))?,
            };
            cad_tree_item(format!("cad-play-catalogue.{}", entry.typology), typology_label(entry.typology, labels), Some(entry.icon), action)
        })?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
