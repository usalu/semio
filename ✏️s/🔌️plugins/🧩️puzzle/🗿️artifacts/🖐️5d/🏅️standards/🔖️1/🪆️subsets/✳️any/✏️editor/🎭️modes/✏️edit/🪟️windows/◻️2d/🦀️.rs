//! 👪️ Owns the board scene payload (nodes/🐙️handles/edges plus the glyph catalogs and placement
//! ◻️ Puzzle 5d play app — the `Board2d` window kind: the flat projection of the unified 5d document.
//! compatibility the board host reads), binds the pointer utilities (`🪛️utilities/*`) and scopes the
//! board-event/2D-camera actions (`🎬️actions`). Its only genuinely 2D-specific chrome measure is the
//! LOD select in `☑️options/🔭️lod`; the brush Utility Options it shares with the 3D window come from the
//! mode's own `☑️options/*`, and fill's from the mode-level tool `🛠️tools/🪣️fill`.

use crate::editor::puzzle5d::config::Puzzle5dCamera2d;

use crate::editor::puzzle5d::config::Puzzle5dRuntime;
use crate::editor::puzzle5d::modes::edit;
use crate::editor::puzzle5d::modes::edit::options as mode_options;
use crate::editor::puzzle5d::modes::edit::windows::board2d::options;
use crate::editor::puzzle5d::modes::edit::windows::board2d::utilities;
use crate::editor::puzzle5d::modes::edit::windows::world3d;
use crate::editor::puzzle5d::precompute::PUZZLE5D_PLANNER_TRACE_TWIN_BIT;
use crate::editor::puzzle5d::terminology::{puzzle5d_localized, Puzzle5dLabels};
use crate::editor::puzzle5d::entities::{part_catalog_rows, puzzle5d_grip_full_id, target_volume_flat_rect, Puzzle5dDocument, Puzzle5dPart, PUZZLE5D_BOARD_SNAPSHOT_SCHEMA, PUZZLE5D_DEFAULT_PART_RADIUS};
use crate::editor::puzzle5d::view::{puzzle5d_scene_mode, Puzzle5dScene};
use semio_plugin::{Board2dScene, SurfaceKind, WindowEngagement, WindowEngagementSlot, WindowKindDefinition, WindowMeasure, WindowOptions};
use semio_ui_contract::BuiltNode;
use semio_framework_pack_json::json;
use semio_framework_pack_json::Value;
use semio_os_infinite::BoardPlacementNaming;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = crate::editor::puzzle5d::entities::PUZZLE5D_BOARD_WINDOW_KIND_ID;
pub const BODY_KEY: &str = "puzzle.5d.play.2d";
pub const SURFACE_ID: &str = "puzzle.5d.play.2d";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Declares localized metadata; resolved chrome is supplied by the actual host view.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: puzzle5d_localized(|l| l.window_2d),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Board2d,
        icon_id: "layout-grid".into(),
        options: WindowOptions { measures: Vec::new(), engagement: WindowEngagementSlot::None },
        actions: Vec::new(),
        utilities: vec![utilities::select::UTILITY_ID.into(), utilities::brush::UTILITY_ID.into()],
        interactions: vec![semio_plugin::InteractionRef::new(crate::editor::puzzle5d::entities::PUZZLE5D_INTERACTION_DOMAIN)],
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🎚️ The live chrome measures for this window: its own LOD select, grid group and selection group
/// plus the mode-level brush Utility Options group it shares with the 3D window. Fill is a mode-level
/// TOOL, so its count and distribution measures are the tool options rail's (`🛠️tools/🪣️fill`), never
/// this window's.
pub fn window_measures(envelope: &Puzzle5dScene, labels: &Puzzle5dLabels) -> Vec<WindowMeasure> {
    vec![
        options::lod::measure(&envelope.runtime, labels),
        options::grid::measure(&envelope.runtime, labels),
        options::select::measure(&envelope.runtime, labels),
        mode_options::brush::measure(envelope, labels),
    ]
}

pub fn engagement(envelope: &Puzzle5dScene, labels: &Puzzle5dLabels) -> WindowEngagement {
    edit::puzzle5d_engagement(envelope, WINDOW_KIND_ID, labels, None)
}
//#endregion 🔖️Definition

//#region 🔖️BoardJson
pub fn board_camera_value(camera: &Puzzle5dCamera2d) -> Value {
    json!({ "x": camera.x, "y": camera.y, "zoom": camera.zoom })
}

fn board_node_value(part: &Puzzle5dPart) -> Value {
    let shape = part.part_2d.shape.as_deref().filter(|shape| !shape.is_empty()).unwrap_or("circle");
    let handles: Vec<Value> = part
        .grips
        .iter()
        .map(|grip| {
            json!({
                "id": puzzle5d_grip_full_id(&part.id, &grip.id),
                "handleKind": grip.grip_kind.as_deref().filter(|kind| !kind.is_empty()).or(grip.grip_2d.grip_kind.as_deref()).unwrap_or_default(),
                "angle": grip.grip_2d.angle,
                "radius": grip.grip_2d.radius.filter(|radius| *radius > 0.0).unwrap_or(3.0),
            })
        })
        .collect();
    let mut node = json!({
        "id": part.id,
        "nodeKind": part.part_kind.as_deref().unwrap_or_default(),
        "shape": shape,
        "x": part.part_2d.x,
        "y": part.part_2d.y,
        "text": part.part_2d.text.as_deref().unwrap_or_default(),
        "handles": handles,
    });
    if let Some(object) = node.as_object_mut() {
        if shape == "rectangle" {
            object.insert("width", json!(part.part_2d.width.filter(|value| value.is_finite() && *value > 0.0).unwrap_or(48.0)));
            object.insert("height", json!(part.part_2d.height.filter(|value| value.is_finite() && *value > 0.0).unwrap_or(48.0)));
        } else {
            object.insert("radius", json!(part.part_2d.radius.filter(|radius| *radius > 0.0).unwrap_or(PUZZLE5D_DEFAULT_PART_RADIUS)));
        }
        if let Some(icon) = part.part_2d.icon_kind.as_ref() {
            object.insert("iconKind", json!(icon));
        }
        if let Some(hidden) = part.part_2d.hidden {
            object.insert("hidden", json!(hidden));
        }
        if let Some(locked) = part.part_2d.locked {
            object.insert("locked", json!(locked));
        }
    }
    node
}

/// 🗂️ Projects the unified 5d kind bundle (`parts/grips/fasteners/ropes`) to the board's `nodes/🐙️handles/edges/wires` naming.
pub fn board_kind_catalogs_value(document: &Puzzle5dDocument) -> Value {
    let catalogs = document.kind_catalogs.clone().unwrap_or(json!({}));
    json!({
        "nodes": catalogs.get("parts").cloned().unwrap_or(json!([])),
        "handles": catalogs.get("grips").cloned().unwrap_or(json!([])),
        "edges": catalogs.get("fasteners").cloned().unwrap_or(json!([])),
        "wires": catalogs.get("ropes").cloned().unwrap_or(json!([])),
    })
}

/// 🎨️ Publishes glyph kinds and planner footprints without duplicating representation assets.
pub(in crate::editor::puzzle5d) fn board_glyph_catalogs_value(document: &Puzzle5dDocument) -> Value {
    let source = document.kind_catalogs.as_ref();
    let mut node_kinds = vec![json!({"shape": "circle", "radius": PUZZLE5D_DEFAULT_PART_RADIUS})];
    for row in part_catalog_rows(source) {
        let planar = row.get("presentation2d");
        let text = |key| planar.and_then(|value| value.get(key)).and_then(Value::as_str);
        let extent = |key: &str, fallback: f64| planar.and_then(|value| value.get(key)).and_then(Value::as_f64).filter(|value| value.is_finite() && *value > 0.0).unwrap_or(fallback);
        node_kinds.push(json!({
            "id": row.get("id"), "name": row.get("name"), "label": row.get("label"),
            "shape": text("shape").unwrap_or("circle"), "iconKind": text("iconKind"), "color": text("color"),
            "width": extent("width", 48.0), "height": extent("height", 48.0),
            "radius": extent("radius", PUZZLE5D_DEFAULT_PART_RADIUS),
        }));
    }
    let kind_rows = |key| source.and_then(|catalogs| catalogs.get(key)).cloned().unwrap_or(json!([]));
    json!({
        "nodeKinds": node_kinds, "handleKinds": kind_rows("grips"),
        "edgeKinds": kind_rows("fasteners"), "wireKinds": kind_rows("ropes"),
    })
}

/// 📐️ The flat rectangles the board paints for the document's target volumes — the projection of the
/// 3d-pose boxes through the ONE board↔world map (`target_volume_flat_rect`), under the same
/// `targetRegions` key the board engine reads in the 2d artifact. A hidden volume is dropped here
/// rather than painted transparent, so the board never hit-tests a constraint the operator hid.
fn board_target_regions_value(document: &Puzzle5dDocument) -> Value {
    let regions: Vec<Value> = document
        .target_volumes
        .iter()
        .filter(|volume| !volume.hidden)
        .map(|volume| {
            let [x, y, width, height] = target_volume_flat_rect(volume);
            json!({ "id": volume.id, "x": x, "y": y, "width": width, "height": height, "hidden": volume.hidden, "locked": volume.locked })
        })
        .collect();
    Value::Array(regions)
}

fn board_snapshot_value(document: &Puzzle5dDocument, camera2d: &Puzzle5dCamera2d) -> Value {
    let nodes: Vec<Value> = document.parts.iter().map(board_node_value).collect();
    let edges: Vec<Value> = document
        .fasteners
        .iter()
        .map(|fastener| {
            json!({
                "id": fastener.id,
                "edgeKind": fastener.fastener_kind.clone().unwrap_or_else(|| "link".into()),
                "source": fastener.source,
                "target": fastener.target,
            })
        })
        .collect();
    json!({
        "schema": PUZZLE5D_BOARD_SNAPSHOT_SCHEMA,
        "camera": board_camera_value(camera2d),
        "nodes": nodes,
        "edges": edges,
        "wires": [],
        "targetRegions": board_target_regions_value(document),
        "meta": {
            "kindCatalogs": board_kind_catalogs_value(document),
            "kindCompatibility": document.kind_compatibility.clone().unwrap_or(json!([])),
        },
    })
}

fn board_brush_weights_json(runtime: &Puzzle5dRuntime) -> String {
    json!({ "nodeWeights": runtime.object_kind_weights, "handleWeights": runtime.vortex_kind_weights }).to_string()
}

/// 🪧️ The ids a 5d board's brush placements are minted under, owned by this plugin: 5d parts placed on the board have
/// always carried the puzzle board's `puzzle2d.brush.<serial>` / `puzzle2d.brush.edge.<serial>` ids, kept byte-identical.
pub fn puzzle5d_board_placement_naming() -> BoardPlacementNaming {
    BoardPlacementNaming { brush_node_prefix: "puzzle2d.brush.".into(), brush_edge_prefix: "puzzle2d.brush.edge.".into() }
}

/// 🎬️ The board host's whole scene payload for one render — `pub` so the cross-pane interaction law
/// can assert the board and world projections of ONE snapshot against each other.
pub fn puzzle5d_board_scene(envelope: &Puzzle5dScene) -> Board2dScene {
    Board2dScene {
        snapshot_json: board_snapshot_value(&envelope.document, &envelope.runtime.camera2d).to_string(),
        camera_json: board_camera_value(&envelope.runtime.camera2d).to_string(),
        glyph_catalogs_json: board_glyph_catalogs_value(&envelope.document).to_string(),
        selection_json: envelope.interaction.selection_json(),
        highlighted_ids_json: envelope.interaction.referenced_json(),
        interactive: true,
        browse: false, page_resolution: None, selection_action: None,
        hovered_id: envelope.interaction.hovered_id().map(str::to_string),
        active_utility: Some(puzzle5d_scene_mode(&envelope.active_utility).to_string()),
        selection_method: "rectangle".into(),
        grid_visible: envelope.runtime.grid_visible,
        grid_snap_enabled: envelope.runtime.grid_snap_enabled,
        grid_factor: envelope.runtime.grid_factor,
        selectable_nodes: envelope.runtime.selectable_kinds.parts,
        selectable_edges: envelope.runtime.selectable_kinds.fasteners,
        selectable_handles: envelope.runtime.selectable_kinds.grips,
        suggestion_offset: envelope.runtime.suggestion_offset,
        brush_weights_json: board_brush_weights_json(&envelope.runtime),
        placement_compatibility_json: envelope.document.kind_compatibility.clone().unwrap_or(json!([])).to_string(),
        lod_mode: envelope.runtime.lod_mode.clone(),
        transform_flags: Some(json!({ "move": envelope.runtime.transform_move, "rotate": envelope.runtime.transform_rotate }).to_string()),
        area_brush_size: None,
        domain_id: Some(crate::editor::puzzle5d::entities::PUZZLE5D_INTERACTION_DOMAIN.into()),
        placement_naming: Some(puzzle5d_board_placement_naming().to_json()),
        suggestion_menu_json: None,
        tool_run_trace: None,
        lanes: Vec::new(),
    }
}
//#endregion 🔖️BoardJson

/// 🎣️ The open grip suggestion menu in the board host's `Board2dSuggestionMenu` shape — the SAME menu the world
/// pane lists (one guest menu per document instance), each candidate keyed by its BOARD twin in the brush run's
/// trace (`PUZZLE5D_PLANNER_TRACE_TWIN_BIT`), so hovering its row focuses exactly that placement on the board. The
/// twin key sets bit 62, beyond what a JSON number survives in a JavaScript double, so it travels as its decimal text.
pub fn board_suggestion_menu_json(envelope: &Puzzle5dScene, labels: &Puzzle5dLabels, suggestions: Option<&semio_s_artifact_puzzle_3d_precompute_brush::BrushSuggestionsFound>) -> Option<String> {
    let menu = envelope.runtime.suggestion_menu.as_ref()?;
    let (rows, pending) = world3d::suggestion_rows(envelope, labels, suggestions)?;
    let candidates: Vec<Value> = rows.iter().map(|row| json!({ "index": row.index, "key": (row.key | PUZZLE5D_PLANNER_TRACE_TWIN_BIT).to_string(), "nodeLabel": row.part_label, "handleLabel": row.grip_label, "icon": row.icon, "color": row.color })).collect();
    Some(
        json!({
            "open": true,
            "x": menu.x,
            "y": menu.y,
            "windowId": menu.window_id,
            "handleId": menu.vortex_full_id,
            "hoveredIndex": envelope.runtime.brush_candidate_index,
            "submenu": menu.submenu,
            "pending": pending,
            "candidates": candidates,
        })
        .to_string(),
    )
}

//#region 🔖️Render
pub fn render(envelope: &Puzzle5dScene, labels: &Puzzle5dLabels, suggestions: Option<&semio_s_artifact_puzzle_3d_precompute_brush::BrushSuggestionsFound>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let mut scene = puzzle5d_board_scene(envelope);
    scene.suggestion_menu_json = board_suggestion_menu_json(envelope, labels, suggestions);
    semio_plugin::scene_surface(SURFACE_ID, semio_ui_contract::SurfaceKind::Board2d, &scene, labels.window_2d.as_str(), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
