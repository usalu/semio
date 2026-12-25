//! 📊️ The report table: fill, mass and balance per container and every broken rule.

use crate::scene::tables::{report_rows, table, REPORT_COLUMNS};
use crate::Nest3dSnapshot;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest3d-report";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest3d.report";

/// 🧱️ The window kind.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW.into(),
        label: LocalizedLabel::native("Report", "Bericht"),
        body_key: BODY.into(),
        surface_kind: SurfaceKind::Table,
        icon_id: "table".into(),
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

/// 🖼️ The table.
pub fn render(document: &Nest3dSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    table(WINDOW, locale, ("Packing report", "Packbericht"), &REPORT_COLUMNS, report_rows(document, locale), None)
}
