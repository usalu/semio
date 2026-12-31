//! 🧩️ The parts table: what must be cut and how much of it is placed.

use crate::panels::artifact::DOMAIN;
use crate::scene::tables::{draggable_table, text};
use crate::schema::snapshot::{contour_area, Nest2dInstanceKey, Nest2dPlacement, Nest2dSnapshot};
use super::inventory::{self, Inventory};
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest2d-parts";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest2d.parts";

/// 🧱️ The window kind.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW.into(),
        label: LocalizedLabel::native("Parts", "Teile"),
        body_key: BODY.into(),
        surface_kind: SurfaceKind::Table,
        icon_id: "puzzle".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}

/// 📇️ One row per part, selecting the part.
#[cfg(test)]
pub fn rows(document: &Nest2dSnapshot, locale: Locale) -> Vec<(String, Vec<String>)> {
    live_rows(document, &[], locale)
}

#[cfg(test)]
pub(super) fn live_rows(document: &Nest2dSnapshot, preview: &[Nest2dPlacement], locale: Locale) -> Vec<(String, Vec<String>)> {
    inventory_rows(document, &inventory::project(document, preview), locale)
}

fn inventory_rows(document: &Nest2dSnapshot, inventory: &Inventory<'_>, locale: Locale) -> Vec<(String, Vec<String>)> {
    document.parts.iter().map(|part| {
        let placed = inventory.placed.get(part.id.as_str()).copied().unwrap_or_default();
        let outline = contour_area(&part.outline).abs();
        let holes: f64 = part.holes.iter().map(|hole| contour_area(hole).abs()).sum();
        let yes = |value: bool| semio_plugin::surface_name(locale, if value { "yes" } else { "no" }, if value { "ja" } else { "nein" }).to_string();
        (format!("part:{}", part.id), vec![part.label.clone().unwrap_or_else(|| part.id.clone()), part.quantity.to_string(), format!("{placed}/{}", part.quantity), format!("{:.0}", outline - holes), crate::scene::words::orientation(&part.orientation, locale), yes(part.mirrorable), part.material.clone().unwrap_or_default(), part.thickness.map(|value| value.to_string()).unwrap_or_default()])
    }).collect()
}

#[cfg(test)]
pub fn drag_payload(document: &Nest2dSnapshot, row: &str) -> Option<semio_framework_pack_json::Value> {
    manual_payload(&inventory::project(document, &[]), row, None)
}

pub(super) fn manual_payload(inventory: &Inventory<'_>, row: &str, exact: Option<&Nest2dInstanceKey>) -> Option<semio_framework_pack_json::Value> {
    let id = row.strip_prefix("part:")?;
    let exact = exact.filter(|key| key.part_id == id);
    (exact.is_some() || inventory.manual.contains(id)).then(|| {
        let copy = exact.map(|key| ("copy".into(), text((u64::from(key.copy) + 1).to_string())));
        semio_framework_pack_json::object(std::iter::once(("partId".into(), text(id))).chain(copy))
    })
}

pub(super) fn selected_waiting(document: &Nest2dSnapshot, inventory: &Inventory<'_>, selection: &[String]) -> Option<Nest2dInstanceKey> {
    match selection {
        [id] => crate::operations::parse_instance(id).filter(|key| {
            document.parts.iter().any(|part| part.id == key.part_id && key.copy < part.quantity) &&
                !inventory.occupied.contains(&(key.part_id.as_str(), key.copy))
        }),
        _ => None,
    }
}

/// 🖼️ The parts table.
pub fn render(document: &Nest2dSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    render_live(document, &[], &[], locale)
}

/// 📈️ Renders the visible proposal and offers only copies absent from it for manual placement.
pub fn render_live(document: &Nest2dSnapshot, preview: &[Nest2dPlacement], selection: &[String], locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let inventory = inventory::project(document, preview);
    let exact = selected_waiting(document, &inventory, selection);
    draggable_table(WINDOW, locale, ("Parts", "Teile"), &[("part", "Part", "Teil"), ("quantity", "Quantity", "Anzahl"), ("placed", "Placed", "Platziert"), ("area", "Area (mm²)", "Fläche (mm²)"), ("orientation", "Orientation", "Ausrichtung"), ("mirrorable", "Mirrorable", "Spiegelbar"), ("material", "Material", "Material"), ("thickness", "Thickness (mm)", "Dicke (mm)")], inventory_rows(document, &inventory, locale), Some((DOMAIN, "part")), |row| manual_payload(&inventory, row, exact.as_ref()))
}
