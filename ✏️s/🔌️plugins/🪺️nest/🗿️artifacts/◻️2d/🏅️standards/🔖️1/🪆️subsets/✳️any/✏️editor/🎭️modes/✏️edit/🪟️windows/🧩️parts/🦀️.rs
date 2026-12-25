//! 🧩️ The parts table: what must be cut and how much of it is placed.

use crate::editor::nest2d::panels::artifact::DOMAIN;
use crate::scene::tables::{draggable_table, text};
use crate::Nest2dSnapshot;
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
pub fn rows(document: &Nest2dSnapshot, locale: Locale) -> Vec<(String, Vec<String>)> {
    document.parts.iter().map(|part| {
        let placed = document.placements.iter().filter(|placement| placement.part_id == part.id).count();
        let outline = crate::scene::area(&crate::scene::ring(&crate::inferences::conversion::engine_contour(&part.outline)));
        let holes: f64 = part.holes.iter().map(|hole| crate::scene::area(&crate::scene::ring(&crate::inferences::conversion::engine_contour(hole)))).sum();
        let yes = |value: bool| semio_plugin::surface_name(locale, if value { "yes" } else { "no" }, if value { "ja" } else { "nein" }).to_string();
        (format!("part:{}", part.id), vec![part.label.clone().unwrap_or_else(|| part.id.clone()), part.quantity.to_string(), format!("{placed}/{}", part.quantity), format!("{:.0}", outline - holes), crate::scene::words::orientation(&part.orientation, locale), yes(part.mirrorable), part.material.clone().unwrap_or_default(), part.thickness.map(|value| value.to_string()).unwrap_or_default()])
    }).collect()
}

/// 🫳️ A row with unplaced copies drags its part onto the layout.
pub fn drag_payload(document: &Nest2dSnapshot, row: &str) -> Option<semio_framework_pack_json::Value> {
    let id = row.strip_prefix("part:")?;
    crate::scene::unplaced(document).iter().any(|key| key.part_id == id).then(|| semio_framework_pack_json::object([("partId".into(), text(id))]))
}

/// 🖼️ The parts table.
pub fn render(document: &Nest2dSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    draggable_table(WINDOW, locale, ("Parts", "Teile"), &[("part", "Part", "Teil"), ("quantity", "Quantity", "Anzahl"), ("placed", "Placed", "Platziert"), ("area", "Area (mm²)", "Fläche (mm²)"), ("orientation", "Orientation", "Ausrichtung"), ("mirrorable", "Mirrorable", "Spiegelbar"), ("material", "Material", "Material"), ("thickness", "Thickness (mm)", "Dicke (mm)")], rows(document, locale), Some((DOMAIN, "part")), |row| drag_payload(document, row))
}
