//! 🧩️ The parts table: what must be packed and how much of it is placed.

use crate::editor::nest3d::panels::artifact::DOMAIN;
use crate::scene::tables::{part_rows_with_children, table, PART_COLUMNS};
use crate::Nest3dSnapshot;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest3d-parts";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest3d.parts";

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

/// 🖼️ The table.
pub fn render(document: &Nest3dSnapshot, rows: &[crate::schema::snapshot::Placement3d], locale: Locale, children: Option<&crate::scene::ViewerChildMeshes>) -> UiAssemblyResult<BuiltNode> {
    table(WINDOW, locale, ("Parts", "Teile"), &PART_COLUMNS, part_rows_with_children(document, rows, locale, children), Some((DOMAIN, "part")))
}
