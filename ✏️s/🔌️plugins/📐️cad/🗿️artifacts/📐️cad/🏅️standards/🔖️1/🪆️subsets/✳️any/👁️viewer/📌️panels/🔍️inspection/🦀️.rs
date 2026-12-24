//! 🔍️ CAD viewer panel: the read-only properties of what is selected in the view, with names and counts.

use crate::modes::view::windows::shape::object_label;
use semio_plugin::tree_item;
use semio_plugin::BuiltNode;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedList;
use semio_plugin::UiLabel;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
use semio_s_artifact_cad_cad_model::{geometry::CadObject, snapshot::CadPaneId, snapshot::CadSnapshot};
use semio_ui_locale::{Locale, LocalizedLabel};

pub const BODY_KEY: &str = "cad.view.properties";
/// 📏️ How many selected objects the panel describes one by one; the count line names the rest.
const DESCRIBED_OBJECTS: usize = 4;

/// 🧱️ Stitched into the viewer manifest by `crate::create_cad_viewer`.
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()), label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"), group: PanelGroup::Details, body_key: Some(BODY_KEY.into()), children: Vec::new() }
}

/// 🧾️ The rows as `(id, text)`: the object count, then either a hint or each selected object's properties.
pub fn rows(objects: &[CadObject], selected: &[String], locale: Locale) -> Vec<(String, String)> {
    let text = |english: &'static str, german: &'static str| if locale == Locale::De { german } else { english };
    let number = |value: f64| {
        let written = format!("{value:.3}");
        if locale == Locale::De { written.replace('.', ",") } else { written }
    };
    let triple = |values: [f64; 3]| values.map(number).join(if locale == Locale::De { "; " } else { ", " });
    let picked: Vec<&CadObject> = selected.iter().filter_map(|id| objects.iter().find(|object| &object.id == id)).collect();
    let mut rows = vec![("count".to_string(), format!("{}: {} · {}: {}", text("Objects", "Objekte"), objects.len(), text("selected", "ausgewählt"), picked.len()))];
    if picked.is_empty() {
        rows.push(("empty".to_string(), text("Select an object to see its properties", "Ein Objekt auswählen, um seine Eigenschaften zu sehen").to_string()));
    }
    for (index, object) in picked.into_iter().take(DESCRIBED_OBJECTS).enumerate() {
        rows.push((format!("{index}.name"), format!("{}: {}", text("Name", "Name"), object_label(object, locale))));
        rows.push((format!("{index}.typology"), format!("{}: {}", text("Type", "Typ"), object.typology)));
        rows.push((format!("{index}.position"), format!("{}: {}", text("Position", "Position"), triple(object.origin))));
        if let Some(extent) = object.extent {
            rows.push((format!("{index}.size"), format!("{}: {}", text("Size", "Größe"), triple(extent))));
        }
        if object.locked {
            rows.push((format!("{index}.locked"), text("Locked", "Gesperrt").to_string()));
        }
    }
    rows
}

pub fn render(document: &CadSnapshot, children: &semio_plugin::ChildContentView, selected: &[String], locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let admission = || PluginAssemblyError::new("ui.fixed-capacity", "cad viewer property row admission failed");
    let objects: Vec<CadObject> = CadPaneId::all().into_iter().flat_map(|pane| semio_s_artifact_cad_cad_play::CadComposedPane::compose_cached(document, children, pane).objects.clone()).collect();
    let mut fields: UiFixedList<BuiltNode> = UiFixedList::default();
    for (id, line) in rows(&objects, selected, locale) {
        fields.try_push(tree_item(format!("cad-view-inspector.{id}"), line.as_str())?).map_err(|_| admission())?;
    }
    let title = UiLabel::try_from(if locale == Locale::De { "Eigenschaften" } else { "Properties" }).map_err(|_| admission())?;
    PanelTreeBuilder::new("cad-view-inspector")?.section("cad-view-inspector.properties", Some(title), true, fields)?.build()
}
