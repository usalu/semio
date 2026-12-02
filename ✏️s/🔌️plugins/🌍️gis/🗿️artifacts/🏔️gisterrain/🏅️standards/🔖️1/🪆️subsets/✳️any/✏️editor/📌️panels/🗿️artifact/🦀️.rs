//! 🗿️ Terrain artifact tree — the overlay features (positions, routes, regions) of the current document.

use crate::GisTerrainSnapshot;
use semio_framework_value::DslValue;
use semio_plugin::{tree_item_desc, BuiltNode, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, TreeWindows, UiAssemblyResult, UiText, ViewModel, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL};
use semio_ui_locale::LocalizedLabel;

pub const BODY_ARTIFACT: &str = "gis3d.terrain.artifact";
pub const INTERACTION_DOMAIN: &str = "features";
pub const INTERACTION_GRANULARITY: &str = "pin";
const TREE_ID: &str = "gis3d-terrain-artifact";

/// 🧭️ Registers the artifact tab, first in the workbench group.
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}

fn pick_row(id: &str, name: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let mut node = tree_item_desc(id, name.unwrap_or(id), name.map(|_| id.to_owned()))?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.granularity = UiText::try_from_str(INTERACTION_GRANULARITY);
    }
    Ok(node)
}

fn features(records: &[DslValue]) -> Vec<(&str, Option<&str>)> {
    records.iter().filter_map(|record| {
        let id = record.get("id")?.as_str()?;
        let name = record.get("name").or_else(|| record.get("label")).and_then(DslValue::as_str).filter(|name| *name != id);
        Some((id, name))
    }).collect()
}

/// 🌳️ Renders every overlay feature as a selectable row of the `features` interaction domain.
pub fn render(document: &GisTerrainSnapshot, view: &ViewModel) -> UiAssemblyResult<BuiltNode> {
    let localize = |en, de| LocalizedLabel::native(en, de).resolve(view.terminology, view.locale).to_owned();
    let label = |text: String| semio_ui_contract::Label::try_from(text).map_err(|_| semio_plugin::ui_assembly_error(BODY_ARTIFACT));
    let windows = TreeWindows::for_body(view, BODY_ARTIFACT);
    let groups = document.imported_map.as_ref().map(|map| [
        ("positions", localize("Positions", "Positionen"), features(&map.positions)),
        ("routes", localize("Routes", "Routen"), features(&map.routes)),
        ("regions", localize("Regions", "Regionen"), features(&map.regions)),
    ]).into_iter().flatten().filter(|group| !group.2.is_empty()).collect::<Vec<_>>();
    let mut tree = PanelTreeBuilder::new(TREE_ID)?;
    if groups.is_empty() {
        tree = tree.window_section_or_placeholder(&windows, &format!("{TREE_ID}.features"), Some(label(localize("Features", "Objekte"))?), true, &[] as &[(&str, Option<&str>)], |_| unreachable!(), localize("No features", "Keine Objekte"))?;
    }
    for (id, heading, entries) in &groups {
        tree = tree.window_section(&windows, &format!("{TREE_ID}.{id}"), Some(label(heading.clone())?), true, entries, |(id, name)| pick_row(id, *name))?;
    }
    tree.interaction_domain(crate::editor::gis3d::GIS3D_PLAY_APP_ID, INTERACTION_DOMAIN)?.build()
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
