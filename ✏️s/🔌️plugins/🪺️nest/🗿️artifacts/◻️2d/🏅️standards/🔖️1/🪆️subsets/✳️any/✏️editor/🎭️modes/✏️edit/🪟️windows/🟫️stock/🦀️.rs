//! 🟫️ The stock table: what may be cut from.

use crate::editor::nest2d::panels::artifact::DOMAIN;
use crate::scene::tables::table;
use crate::Nest2dSnapshot;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest2d-stock";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest2d.stock";

/// 🧱️ The window kind.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW.into(),
        label: LocalizedLabel::native("Stock", "Material"),
        body_key: BODY.into(),
        surface_kind: SurfaceKind::Table,
        icon_id: "square".into(),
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

/// 📇️ One row per stock piece, selecting it.
pub fn rows(document: &Nest2dSnapshot) -> Vec<(String, Vec<String>)> {
    document.stock.iter().map(|stock| {
        let [x0, y0, x1, y1] = crate::scene::bounds(&crate::scene::ring(&crate::inferences::conversion::stock_contour(stock)));
        let used: std::collections::BTreeSet<u32> = document.placements.iter().filter(|placement| placement.stock_id == stock.id).map(|placement| placement.stock_copy).collect();
        (format!("stock:{}", stock.id), vec![stock.label.clone().filter(|label| !label.is_empty()).unwrap_or_else(|| stock.id.clone()), format!("{:.0} × {:.0}", x1 - x0, y1 - y0), format!("{}/{}", used.len(), stock.quantity), stock.cost.to_string(), stock.zones.len().to_string(), stock.material.clone().unwrap_or_default(), stock.thickness.map(|value| value.to_string()).unwrap_or_default()])
    }).collect()
}

/// 🖼️ The stock table.
pub fn render(document: &Nest2dSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    table(WINDOW, locale, ("Stock", "Material"), &[("stock", "Stock", "Material"), ("size", "Size (mm)", "Größe (mm)"), ("used", "Used", "Belegt"), ("cost", "Cost", "Kosten"), ("zones", "Zones", "Zonen"), ("material", "Material", "Werkstoff"), ("thickness", "Thickness (mm)", "Dicke (mm)")], rows(document), Some((DOMAIN, "stock")))
}
