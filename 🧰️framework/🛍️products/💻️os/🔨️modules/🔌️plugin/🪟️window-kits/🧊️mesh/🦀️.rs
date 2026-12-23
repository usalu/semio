//! 🧊️ The mesh window kit.
use semio_framework::{ActionDefinition, ActionKind, WindowKindDefinition};
use semio_ui_contract::BuiltNode;
/// 🧬️ SEMANTIC-UI-CONTRACT-AND-RENDERER-FAMILY (`sdk-flip`, 26/08/20): the choke point. Every
/// UI-bearing plugin in the fleet imports its UI vocabulary through THIS block, so flipping it
/// here redirects all 33 at once — `ui_wgpu` leaves the guest dependency graph entirely
/// (registrar-request: drop it from this crate's `Cargo.toml`, add `semio-ui-contract`
/// and `semio-ui-runtime` in its place). `Ui*Node`/`UiPresence`/`UiControlNode`/
/// `ActionDescriptor` have no drop-in replacement of the same name — see
/// `📓️recipe-plugin.md` in this ticket's folder for the variant-by-variant mechanical
/// translation (`UiNode::Text{..}` → `ui::text(..)`, `ActionDescriptor` → `ActionBinding`, …).
/// `ui::*` is the contract crate's own builder DSL (`ui::stack()`, `ui::button()`, …); the bare
/// glob brings every contract type (`Component`, `UiPatch`, `Label`, `ActionId`, …) into scope
/// too, since this module already used every one of the old wgpu-target types unqualified.
use semio_ui_contract::*;
use semio_ui_locale::{Locale, LocalizedLabel};
use crate::WindowKit;
use semio_plugin_interaction::UiAssemblyResult;
use semio_plugin_window_transient::{scene_surface, surface_name};
use semio_plugin_window_transient::window_kind_definition;



/// 🧊️ Reuses the existing `world3d_host::World3dScene` wire shape (camera/meshes/instances/
/// selection JSON blobs) rather than a bespoke mesh payload — see `#region world3d_host`.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshView {
    pub camera_json: String,
    pub meshes_json: String,
    pub instances_json: String,
    pub selection_json: String,
}

pub struct MeshWindowKit;

impl WindowKit for MeshWindowKit {
    const KIND_ID: &'static str = "framework.window.mesh";

    fn window_kind() -> WindowKindDefinition {
        window_kind_definition(Self::KIND_ID, "Mesh", "Netz", SurfaceKind::World3d, "box", Vec::new())
    }

    fn editable_window_kind() -> WindowKindDefinition {
        window_kind_definition(Self::KIND_ID, "Mesh", "Netz", SurfaceKind::World3d, "box", vec![ActionDefinition::bounded_catalog("set-vertex", LocalizedLabel::native("Set Vertex", "Vertex setzen"), ActionKind::Mutation).describe(LocalizedLabel::native("Moves one addressed vertex of the mesh to the given position in three-dimensional space.", "Verschiebt einen adressierten Eckpunkt des Netzes an die angegebene Position im dreidimensionalen Raum."))])
    }
}

impl MeshWindowKit {
    pub fn render(view: &MeshView, locale: Locale) -> UiAssemblyResult<BuiltNode> {
        let sun_config = crate::world3d_sun::WorldSunConfig::default();
        let scene = crate::world3d_sun::world3d_scene(view.camera_json.clone(), view.meshes_json.clone(), view.instances_json.clone(), view.selection_json.clone(), &sun_config);
        scene_surface(Self::KIND_ID, SurfaceKind::World3d, &scene, surface_name(locale, "3D view", "3D-Ansicht"), None)
    }
}
