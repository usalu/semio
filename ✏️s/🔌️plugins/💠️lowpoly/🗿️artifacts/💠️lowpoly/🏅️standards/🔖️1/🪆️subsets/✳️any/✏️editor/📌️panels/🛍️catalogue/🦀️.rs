//! 🛍️ Lowpoly play app panel — the primitive catalogue (every parametric primitive of the mesh kernel).

use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::terminology::primitive_catalog_label, editor::lowpoly::terminology::LowpolyLabels};
use semio_s_artifact_lowpoly_lowpoly_kit::{lowpoly_action, ui_label, ui_value_map, ui_value_text};
use semio_plugin::tree_item_with_action;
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
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

//#region 🔖️Constants
pub const LOWPOLY_PLAY_BODY_CATALOGUE: &str = "lowpoly.play.catalogue";

const PRIMITIVE_CATALOG: &[(&str, &str, &str)] = &[("box", "Cube", "box"), ("plane", "Plane", "square"), ("cylinder", "Cylinder", "cylinder"), ("cone", "Cone", "triangle"), ("ico_sphere", "Ico Sphere", "globe"), ("sphere", "UV Sphere", "globe"), ("torus", "Torus", "circle"), ("pyramid", "Pyramid", "triangle"), ("wedge", "Wedge", "triangle"), ("stairs", "Stairs", "square"), ("tube", "Tube", "cylinder")];
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_CATALOGUE_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
        group: PanelGroup::Workbench,
        body_key: Some(LOWPOLY_PLAY_BODY_CATALOGUE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🛍️ One primitive row: it keeps its own `addPrimitive` binding — a catalogue row creates geometry,
/// it never picks any, so this tree binds no interaction domain and stamps no granularity.
fn primitive_row(entry: &(&'static str, &'static str, &'static str), labels: &LowpolyLabels) -> UiAssemblyResult<BuiltNode> {
    let (kind, label, icon) = *entry;
    let args = ui_value_map([("kind", ui_value_text(kind)?)])?;
    let mut node = tree_item_with_action(format!("lowpoly-play-catalogue.{kind}"), primitive_catalog_label(kind, label, labels).into_string(), Some(kind.to_string()), lowpoly_action("addPrimitive", Some(args))?)?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.icon = Some(UiText::try_from_str(icon).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "lowpoly primitive icon admission failed"))?);
    }
    Ok(node)
}

pub fn render(labels: &LowpolyLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    PanelTreeBuilder::new("lowpoly-play-catalogue")?
        .window_section(windows, "lowpoly-play-catalogue.primitives", Some(ui_label(labels.primitives.as_str())?), true, PRIMITIVE_CATALOG, |entry| primitive_row(entry, labels))?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
