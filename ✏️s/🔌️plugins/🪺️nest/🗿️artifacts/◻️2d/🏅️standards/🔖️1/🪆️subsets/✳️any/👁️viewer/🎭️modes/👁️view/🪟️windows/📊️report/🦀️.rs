//! 📊️ The read-only report table.

use crate::Nest2dSnapshot;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest2d-view-report";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest2d.view.report";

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
pub fn render(document: &Nest2dSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    use crate::scene::tables::{report_rows, table, REPORT_COLUMNS};
    let rows = if document.rules.linear.is_some() { linear_rows(document, locale) } else { report_rows(document, locale) };
    table(WINDOW, locale, ("Nesting report", "Verschachtelungsbericht"), &REPORT_COLUMNS, rows, None)
}

pub(crate) fn linear_rows(document: &Nest2dSnapshot, locale: Locale) -> Vec<(String, Vec<String>)> {
    let Some(plan) = document.rules.linear.as_ref() else { return Vec::new() };
    let result = super::super::super::linear_result(document);
    crate::scene::tables::linear_report_rows(plan, result.as_deref(), locale)
}
