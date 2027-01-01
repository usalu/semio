//! 🔭️ projection (part origins/orientations/scale, mesh urls), built with the frozen
//! 🧊️ Puzzle 5D viewer — the World3d window: a read-only render of the unified 5d document's 3D
//! `MeshWindowKit` (contract §2.6) directly on the artifact-level `Puzzle5dSnapshot` — this file
//! imports nothing from the sibling editor module (`policyViewerPurityBreaches` forbids it
//! outright). No selection, no gumball, no engagement overlay, no brush/fill preview: a viewer has
//! no utilities that edit and emits no mutations by construction (`ViewEmit`). Board/2D projection is
//! a follow-up, not a purity or completeness requirement — the contract only asks for one real window.

use crate::{Puzzle5dSnapshot};
use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dPart;

use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale;
use semio_plugin::app::MeshView;
use semio_plugin::app::MeshWindowKit;
use semio_plugin::app::WindowKit;
use semio_plugin::world3d_mesh_id_from_url;
use semio_plugin::world3d_meshes_json_from_kinds_and_urls;
use semio_plugin::world3d_selection_json;
use semio_plugin::WindowKindDefinition;

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::puzzle5d::create_puzzle5d_viewer`. Uses
/// the kit's own generic `window_kind()` verbatim — the frozen kind id `MeshWindowKit::KIND_ID`
/// (`"framework.window.mesh"`) doubles as this window's body key (see `render`'s dispatch).
pub fn definition() -> WindowKindDefinition {
    MeshWindowKit::window_kind()
}

pub const WINDOW_KIND_ID: &str = MeshWindowKit::KIND_ID;
pub const BODY_KEY: &str = MeshWindowKit::KIND_ID;
//#endregion 🔖️Definition

//#region 🔖️Render
/// 👁️ Default identity-ish camera — a viewer has no persisted per-session camera (`Config =
/// NoConfig`), so this is a fixed, documented simplification, not a bug.
fn default_camera_json() -> String {
    semio_framework_pack_json::json!({ "position": [8.0, 8.0, 8.0], "target": [0.0, 0.0, 0.0], "zoom": 1.0, "fov": 45.0 }).to_string()
}

/// ✂️ Same wire shape as `Puzzle5dScale`'s own `ToValue` impl (bare number = uniform, `[x,y,z]` =
/// per-axis) — duplicated as a plain default rather than reaching for the enum's `ToValue` through
/// a re-import, since the artifact-level type already round-trips through `dsl::ToValue::to_value`
/// directly.
///
/// 🩹️ Ticket 26/09/01/RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS: routes through
/// `dsl::ToValue`/`dsl::DslValue` instead of `serde_json::to_value` — `Puzzle5dScale` only derives
/// `Serialize` under `#[cfg(test)]` now.
fn scale_json(scale: Option<Puzzle5dScale>) -> semio_framework_pack_json::Value {
    semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&scale.unwrap_or(Puzzle5dScale::Uniform(1.0))))
}

const FALLBACK_MESH_ID: &str = "box";

fn mesh_id_for(document: &Puzzle5dSnapshot, part: &Puzzle5dPart) -> String {
    document.part_mesh_url(part).map_or_else(|| FALLBACK_MESH_ID.into(), world3d_mesh_id_from_url)
}

fn meshes_json(document: &Puzzle5dSnapshot) -> String {
    let mut urls = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut fallback = false;
    for part in document.parts.iter() {
        match document.part_mesh_url(part) {
            Some(url) if seen.insert(url) => urls.push(url.to_string()),
            Some(_) => {},
            None => fallback = true,
        }
    }
    let kinds = if fallback { vec![FALLBACK_MESH_ID.to_string()] } else { Vec::new() };
    world3d_meshes_json_from_kinds_and_urls(&kinds, &urls)
}

pub fn instances_json(document: &Puzzle5dSnapshot) -> String {
    let instances: Vec<semio_framework_pack_json::Value> = document
        .parts
        .iter()
        .map(|part| {
            semio_framework_pack_json::json!({
                "id": part.id,
                "meshId": mesh_id_for(document, part),
                "position": part.part_3d.origin,
                "rotation": part.part_3d.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]),
                "scale": scale_json(part.part_3d.scale),
                "label": part.part_3d.label.clone().unwrap_or_default(),
            })
        })
        .collect();
    semio_framework_pack_json::to_json_string(&instances)
}

/// 👁️ Pure `Puzzle5dSnapshot -> UiNode` read: default camera, no selection, no gumball, no
/// engagement/brush-preview overlay. Grip/fastener overlays are a follow-up, not required for a
/// first real read-only look at the document's placed parts.
pub fn render(document: &Puzzle5dSnapshot, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::plugin_app_close_prelude::BuiltNode> {
    let view = MeshView { camera_json: default_camera_json(), meshes_json: meshes_json(document), instances_json: instances_json(document), selection_json: world3d_selection_json("pick", &[], None) };
    MeshWindowKit::render(&view, locale)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
