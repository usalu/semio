//! 🏢️ CAD viewer — the Building window: a read-only world-3d render of that pane.

use crate::modes::view::windows::shape::{self, Marks};
use semio_plugin::{BuiltNode, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_cad_cad_model::{snapshot::CadPaneId, snapshot::CadSnapshot};
use semio_ui_locale::LocalizedLabel;

pub const WINDOW_KIND_ID: &str = "cad-view-building";
pub const BODY_KEY: &str = "cad.view.building";
pub const SURFACE_ID: &str = "cad.view.scene3d/building";
pub const PANE: CadPaneId = CadPaneId::Building;

/// 🧱️ Stitched into the viewer manifest by `crate::create_cad_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition { id: WINDOW_KIND_ID.into(), label: LocalizedLabel::native("Building", "Gebäude"), body_key: BODY_KEY.into(), icon_id: "landmark".into(), ..shape::definition() }
}

/// 👁️ Renders this pane's composed child, marking what is selected and hovered.
pub fn render(document: &CadSnapshot, children: &semio_plugin::ChildContentView, locale: semio_plugin::Locale, marks: &Marks) -> UiAssemblyResult<BuiltNode> {
    shape::render_pane(PANE, SURFACE_ID, document, children, locale, marks)
}
