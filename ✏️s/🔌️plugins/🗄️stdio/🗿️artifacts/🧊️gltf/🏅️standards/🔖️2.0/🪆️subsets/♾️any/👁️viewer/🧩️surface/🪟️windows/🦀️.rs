//! 🪟️ The window kinds and the selection domain the glTF editor and viewer declare.

use super::{DOMAIN, GRANULARITY};
use semio_plugin::app::TreeWindowKit;
use semio_plugin::{MeshWindowKit, WindowKit, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, InteractionRef, MergeMode, SelectionMethod, SelectionMode, SelectionSpec, SurfaceKind, UtilityRef, WindowKindDefinition};
use semio_ui_locale::LocalizedLabel;

pub const VIEWPORT_KIND_ID: &str = "gltf-viewport";
pub const VIEWPORT_BODY_KEY: &str = "gltf.viewport";
pub const SURFACE_ID: &str = "gltf.viewport.scene";
pub const OUTLINER_KIND_ID: &str = "gltf-outliner";
pub const OUTLINER_BODY_KEY: &str = "gltf.outliner";
pub const FINDINGS_KIND_ID: &str = "gltf-findings";
pub const FINDINGS_BODY_KEY: &str = "gltf.findings";
pub const INSPECTOR_KIND_ID: &str = "gltf-inspector";
pub const INSPECTOR_BODY_KEY: &str = "gltf.inspector";

fn window(id: &'static str, body_key: &str, en: &'static str, de: &'static str, surface_kind: SurfaceKind, icon: &'static str) -> WindowKindDefinition {
    let mut definition = if surface_kind == SurfaceKind::World3d { MeshWindowKit::window_kind() } else { TreeWindowKit::window_kind() };
    definition.id = id.into();
    definition.label = LocalizedLabel::native(en, de);
    definition.icon_id = icon.into();
    definition.actions = Vec::new();
    definition.body_key = body_key.into();
    definition.interactions = vec![InteractionRef::new(DOMAIN)];
    definition
}

/// 🧊️ The 3D viewport; `utilities` are the gizmos of the editor.
pub fn viewport(utilities: &[&str]) -> WindowKindDefinition {
    let mut definition = window(VIEWPORT_KIND_ID, VIEWPORT_BODY_KEY, "3D View", "3D-Ansicht", SurfaceKind::World3d, "box");
    definition.utilities = utilities.iter().map(|id| UtilityRef::from(*id)).collect();
    definition
}

pub fn outliner() -> WindowKindDefinition {
    window(OUTLINER_KIND_ID, OUTLINER_BODY_KEY, "Outliner", "Gliederung", SurfaceKind::BlockList, "list-tree")
}

pub fn findings() -> WindowKindDefinition {
    window(FINDINGS_KIND_ID, FINDINGS_BODY_KEY, "Findings", "Befunde", SurfaceKind::BlockList, "circle-alert")
}

pub fn inspector() -> WindowKindDefinition {
    window(INSPECTOR_KIND_ID, INSPECTOR_BODY_KEY, "Inspector", "Eigenschaften", SurfaceKind::BlockList, "sliders-horizontal")
}

/// 🕹️ Picking, box and multi selection and hover over glTF entities.
pub fn interaction() -> InteractionDefinition {
    InteractionDefinition {
        id: DOMAIN.into(),
        label: LocalizedLabel::native("glTF entity", "glTF-Element"),
        granularities: vec![GranularityDefinition { id: GRANULARITY.into(), label: LocalizedLabel::native("Entity", "Element"), icon_id: "box".into() }],
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle], merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive], transitive: false, broadcast: true },
    }
}
