//! 🎫️ `MeshWindowKit` (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.6), from the
//! 🎲️ Puzzle 2d viewer — the Board window: a read-only mesh scene built with the shared
//! same artifact-level `Puzzle2dSnapshot` the editor's own overview/selection/detail panes render —
//! this file itself imports nothing from the sibling editor surface (`policyViewerPurityBreaches`
//! forbids it outright). No selection, no engagement, no brush/fill utility chrome: a viewer emits no
//! mutations by construction (`ViewEmit`). Circle/rectangle nodes flatten onto the world-3d ground
//! plane (`z = 0`) as sphere/box instances — the same 2-in-3 placeholder-geometry compromise the
//! editor's own board host makes for its canvas, not a new simplification introduced here.

use {crate::standards::v1::subsets::any::schema::records::Puzzle2dNode, crate::Puzzle2dSnapshot};
use semio_plugin::mesh_from_kind;
use semio_plugin::world3d_camera_json;
use semio_plugin::world3d_selection_json;
use semio_plugin::MeshView;
use semio_plugin::MeshWindowKit;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowKit;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = MeshWindowKit::KIND_ID;
pub const BODY_KEY: &str = MeshWindowKit::KIND_ID;
/// 👁️ Matches the editor's own circle/rectangle shape vocabulary (`Puzzle2dNode.shape`) mapped onto
/// the mesh-engine's built-in placeholder kinds — duplicated on purpose rather than imported through
/// the sibling editor module, which `policyViewerPurityBreaches` forbids outright.
const PUZZLE2D_VIEW_CIRCLE_MESH_KIND: &str = "sphere";
const PUZZLE2D_VIEW_RECTANGLE_MESH_KIND: &str = "box";
const PUZZLE2D_VIEW_DEFAULT_RADIUS: f64 = 24.0;
const PUZZLE2D_VIEW_DEFAULT_WIDTH: f64 = 48.0;
const PUZZLE2D_VIEW_DEFAULT_HEIGHT: f64 = 48.0;
/// 👁️ A thin but visible extrusion along the flattened axis — the snapshot itself carries no depth.
const PUZZLE2D_VIEW_FLAT_DEPTH: f64 = 4.0;
/// 👁️ Read-only default overhead camera looking straight down the flattened board — a viewer has no
/// persisted per-session camera (`Config = NoConfig`), unlike the editor's `Puzzle2dConfig` runtime.
const PUZZLE2D_VIEW_DEFAULT_CAMERA_POSITION: [f64; 3] = [0.0, 0.0, 800.0];
const PUZZLE2D_VIEW_DEFAULT_CAMERA_TARGET: [f64; 3] = [0.0, 0.0, 0.0];
const PUZZLE2D_VIEW_DEFAULT_CAMERA_FOV: f64 = 45.0;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::puzzle2d::create_puzzle2d_viewer`.
pub fn definition() -> WindowKindDefinition {
    MeshWindowKit::window_kind()
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn is_rectangle(node: &Puzzle2dNode) -> bool {
    node.shape.as_ref().is_some_and(|shape|shape.eq_str("rectangle")) || (node.shape.is_none() && node.width.is_some())
}

/// 👁️ Read-only twin of the editor's own node placement — real per-node position/kind/label, flattened
/// onto `z = 0` (duplicated shape math, not imported, per `policyViewerPurityBreaches`).
pub fn world_instances_json(snapshot: &Puzzle2dSnapshot) -> String {
    let instances: Vec<semio_framework_value::DslValue> = snapshot
        .nodes
        .iter()
        .map(|node| {
            let rectangle = is_rectangle(node);
            let mesh_id = if rectangle { PUZZLE2D_VIEW_RECTANGLE_MESH_KIND } else { PUZZLE2D_VIEW_CIRCLE_MESH_KIND };
            let scale = if rectangle {
                [node.width.unwrap_or(PUZZLE2D_VIEW_DEFAULT_WIDTH), node.height.unwrap_or(PUZZLE2D_VIEW_DEFAULT_HEIGHT), PUZZLE2D_VIEW_FLAT_DEPTH]
            } else {
                let diameter = node.radius.unwrap_or(PUZZLE2D_VIEW_DEFAULT_RADIUS) * 2.0;
                [diameter, diameter, PUZZLE2D_VIEW_FLAT_DEPTH]
            };
            semio_framework_value::DslValue::object([
                ("id".to_string(), semio_framework_value::ToValue::to_value(&node.id)),
                ("meshId".to_string(), semio_framework_value::DslValue::String(mesh_id.to_string())),
                ("position".to_string(), semio_framework_value::ToValue::to_value(&[node.x, node.y, 0.0])),
                ("rotation".to_string(), semio_framework_value::ToValue::to_value(&[0.0, 0.0, 0.0, 1.0])),
                ("scale".to_string(), semio_framework_value::ToValue::to_value(&scale)),
                ("label".to_string(), node.text.as_ref().map(semio_framework_value::ToValue::to_value).unwrap_or_else(||semio_framework_value::DslValue::String(String::new()))),
            ])
        })
        .collect();
    semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(instances))
}

fn world_meshes_json() -> String {
    let meshes = semio_framework_value::DslValue::Array(vec![
        semio_framework_value::DslValue::object([("id".to_string(), semio_framework_value::DslValue::String(PUZZLE2D_VIEW_CIRCLE_MESH_KIND.to_string())), ("data".to_string(), semio_framework_value::ToValue::to_value(&mesh_from_kind(PUZZLE2D_VIEW_CIRCLE_MESH_KIND)))]),
        semio_framework_value::DslValue::object([("id".to_string(), semio_framework_value::DslValue::String(PUZZLE2D_VIEW_RECTANGLE_MESH_KIND.to_string())), ("data".to_string(), semio_framework_value::ToValue::to_value(&mesh_from_kind(PUZZLE2D_VIEW_RECTANGLE_MESH_KIND)))]),
    ]);
    semio_framework_pack_json::to_json_string(&meshes)
}

/// 👁️ Pure `Puzzle2dSnapshot -> UiNode` read: default overhead camera, no selection/utility/engagement
/// overlay, real node positions/shapes read straight off the document.
pub fn render(document: &Puzzle2dSnapshot, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::plugin_app_close_prelude::BuiltNode> {
    let view = MeshView {
        camera_json: world3d_camera_json(PUZZLE2D_VIEW_DEFAULT_CAMERA_POSITION, PUZZLE2D_VIEW_DEFAULT_CAMERA_TARGET, PUZZLE2D_VIEW_DEFAULT_CAMERA_FOV),
        meshes_json: world_meshes_json(),
        instances_json: world_instances_json(document),
        selection_json: world3d_selection_json("rectangle", &[], None),
    };
    MeshWindowKit::render(&view, locale)
}
//#endregion 🔖️Render

/// 🎲️ The read-only flat graph window alongside the existing mesh view.
pub const FLAT_WINDOW_KIND_ID: &str = "puzzle2d-view-flat";
pub const FLAT_BODY_KEY: &str = "puzzle.2d.view.flat";

/// 🧱️ Declares the Puzzle board renderer for the flat viewer.
pub fn flat_definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None, id: FLAT_WINDOW_KIND_ID.into(),
        label: semio_ui_locale::LocalizedLabel::native("Board", "Board"), body_key: FLAT_BODY_KEY.into(),
        surface_kind: semio_plugin::SurfaceKind::Board2d, icon_id: "layout-grid".into(),
        options: semio_plugin::WindowOptions { measures: Vec::new(), engagement: semio_plugin::WindowEngagementSlot::None },
        actions: Vec::new(), utilities: Vec::new(), interactions: Vec::new(), params_schema: None,
        artifact_snapshot_schema: None, input_event_schema: None, output_schema: None, capabilities: Vec::new(),
    }
}

/// 🖼️ Projects the authored graph through the same shared snapshot and catalog rules as the editor.
pub fn flat_scene(document: &Puzzle2dSnapshot) -> semio_plugin::Board2dScene {
    use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::snapshot::board::{puzzle2d_board_snapshot_json,board_kind_catalogs_json_or_inferred};
    let snapshot = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(document));
    let camera = semio_framework_pack_json::json!({"x": document.camera.x, "y": document.camera.y, "zoom": document.camera.zoom}).to_string();
    semio_plugin::Board2dScene {
        snapshot_json: puzzle2d_board_snapshot_json(&snapshot), camera_json: camera,
        glyph_catalogs_json: board_kind_catalogs_json_or_inferred(&snapshot).unwrap_or_else(|| "{}".into()),
        selection_json: "[]".into(), highlighted_ids_json: "[]".into(), interactive: false, browse: true, page_resolution: None, selection_action: None, hovered_id: None, active_utility: None,
        selection_method: "rectangle".into(), grid_visible: true, grid_snap_enabled: false, grid_factor: 1.0,
        selectable_nodes: false, selectable_edges: false, selectable_handles: false, suggestion_offset: 0.0,
        brush_weights_json: "{}".into(), placement_compatibility_json: "[]".into(), lod_mode: "automatic".into(),
        transform_flags: None, area_brush_size: None, domain_id: None, placement_naming: None, suggestion_menu_json: None,
        tool_run_trace: None, lanes: Vec::new(),
    }
}

/// 🚚️ Publishes addressed scene pages or a bounded inline board with a localized refusal.
pub fn publish_flat(scene: semio_plugin::Board2dScene, view: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::plugin_app_close_prelude::BuiltNode> {
    let name = semio_plugin::surface_name(view.locale, "Board", "Board");
    let result = if let Some(requests) = semio_plugin::WindowResourceRequests::scene(view, FLAT_BODY_KEY) {
        semio_plugin::scene_surface_with_resources(FLAT_BODY_KEY, semio_ui_contract::SurfaceKind::Board2d, scene, name, None, &requests).map(Some)
    } else {
        semio_plugin::scene_surface_within_credits(FLAT_BODY_KEY, semio_ui_contract::SurfaceKind::Board2d, &scene, name, None)
    };
    match result {
        Ok(Some(surface)) => Ok(surface),
        _ => semio_plugin::built_text_node(semio_ui_locale::Label::data(semio_plugin::surface_name(view.locale, "Board preview exceeds its available capacity.", "Die Brettvorschau überschreitet die verfügbare Kapazität.").to_owned()))
            .map_err(|_| semio_plugin::PluginAssemblyError::new("puzzle2d.viewer.board-status", "Board status did not fit its UI text budget")),
    }
}

/// 👁️ Renders the flat graph without accepting document mutations.
pub fn render_flat(document: &Puzzle2dSnapshot, view: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::plugin_app_close_prelude::BuiltNode> {
    publish_flat(flat_scene(document), view)
}

//#region 🧪️Tests

//#endregion 🧪️Tests
