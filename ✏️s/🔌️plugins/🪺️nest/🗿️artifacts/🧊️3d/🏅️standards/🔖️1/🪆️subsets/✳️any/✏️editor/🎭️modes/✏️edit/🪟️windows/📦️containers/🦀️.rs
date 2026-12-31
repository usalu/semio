//! 📦️ The containers table: what may be filled.

use crate::editor::nest3d::panels::artifact::DOMAIN;
use crate::scene::tables::{container_rows_with_children, table, CONTAINER_COLUMNS};
use crate::Nest3dSnapshot;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest3d-containers";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest3d.containers";

/// 🧱️ The window kind.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW.into(),
        label: LocalizedLabel::native("Containers", "Behälter"),
        body_key: BODY.into(),
        surface_kind: SurfaceKind::Table,
        icon_id: "box".into(),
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
pub fn render(document: &Nest3dSnapshot, rows: &[crate::schema::snapshot::Placement3d], locale: Locale, children: Option<&crate::scene::ViewerChildMeshes>) -> UiAssemblyResult<BuiltNode> {
    table(WINDOW, locale, ("Containers", "Behälter"), &CONTAINER_COLUMNS, container_rows_with_children(document, rows, locale, children), Some((DOMAIN, "container")))
}
