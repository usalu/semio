//! 📋️ Lowpoly viewer — the object list: one read-only row per object with its face count.

use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_plugin::app::{TreeNodeView, TreeView, TreeWindowKit, WindowKit};
use semio_plugin::{TreeWindows, WindowKindDefinition};
use semio_ui_locale::LocalizedLabel;

pub const WINDOW_KIND_ID: &str = TreeWindowKit::KIND_ID;
pub const BODY_KEY: &str = TreeWindowKit::KIND_ID;

/// 🧱️ Stitched into the viewer manifest by `create_lowpoly_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition { label: LocalizedLabel::native("Objects", "Objekte"), icon_id: "shapes".into(), ..TreeWindowKit::window_kind() }
}

/// 🌳️ The rows of the list.
pub fn rows(document: &LowpolySnapshot, locale: semio_plugin::Locale) -> Vec<TreeNodeView> {
    let faces = if matches!(locale, semio_plugin::Locale::De) { "Flächen" } else { "faces" };
    document
        .objects
        .iter()
        .map(|object| TreeNodeView { id: format!("object:{}", object.id), label: format!("{} — {} {faces}", object.name, object.mesh_state.as_ref().map_or(0, |state| state.faces.len())), children: Vec::new() })
        .collect()
}

pub fn render(document: &LowpolySnapshot, locale: semio_plugin::Locale, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    TreeWindowKit::render_windowed(&TreeView { roots: rows(document, locale) }, windows)
}
