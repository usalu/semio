//! 📊️ The read-only report table.

use crate::Nest3dSnapshot;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest3d-view-report";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest3d.view.report";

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

/// 🖼️ The figures and broken rules.
pub fn render(document: &Nest3dSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    render_with_children(document, locale, None)
}

pub(crate) fn render_with_children(document: &Nest3dSnapshot, locale: Locale, children: Option<&crate::scene::ViewerChildMeshes>) -> UiAssemblyResult<BuiltNode> {
    use crate::scene::tables::{report_rows_with_children, table, REPORT_COLUMNS};
    table(WINDOW, locale, ("Nesting report", "Verschachtelungsbericht"), &REPORT_COLUMNS, report_rows_with_children(document, locale, children), None)
}
