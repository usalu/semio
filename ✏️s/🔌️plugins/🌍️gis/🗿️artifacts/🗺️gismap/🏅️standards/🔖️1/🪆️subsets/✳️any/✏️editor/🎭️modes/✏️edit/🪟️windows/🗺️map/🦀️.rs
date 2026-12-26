//! 🗺️ GIS 2D play app — the map window (edit mode): the tiled-map canvas and its chrome measures.

use crate::editor::gis2d::modes::edit::windows::map::config::MapWindowConfig;
use crate::editor::gis2d::terminology::Gis2dPlayLabels;
use crate::editor::gis2d::constants_and_io::{Gis2dInteractionSnapshot, GIS_MAP_LAYER_IDS};
use crate::tile_coordinates::gis_policy::gis_map_editing_descriptor_json;
use crate::GisMapSnapshot;
use semio_plugin::plugin_app_close_prelude::SurfaceKind as ContractSurfaceKind;
use semio_plugin::scene_surface;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::TiledMapScene;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowMeasure;
use semio_plugin::WindowOptions;
use semio_framework_surface::tiled_map::clamp_map_layer_weight;
use std::collections::HashMap;

//#region 🔖️Constants
pub use crate::editor::gis2d::modes::edit::windows::map::config::GIS2D_PLAY_WINDOW_MAIN;
pub const GIS2D_PLAY_BODY_COMPOSITE: &str = "gis2d.play.composite";
const GIS2D_PLAY_SURFACE: &str = "gis2d.play.composite";
/// ⌨️ Each map tool's id, English and German names, icon and shortcut; the first one is initial.
pub const UTILITIES: [(&str, &str, &str, &str, &str); 7] = [
    ("select", "Select", "Auswählen", "mouse-pointer", "v"),
    ("selectLasso", "Lasso Select", "Lassoauswahl", "lasso", "a"),
    ("drawPoint", "Draw Point", "Punkt zeichnen", "map-pin", "o"),
    ("drawLine", "Draw Line", "Linie zeichnen", "waypoints", "l"),
    ("drawPolygon", "Draw Polygon", "Polygon zeichnen", "hexagon", "g"),
    ("editVertices", "Edit Vertices", "Stützpunkte bearbeiten", "move", "e"),
    ("measure", "Measure", "Messen", "ruler", "m"),
];
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: Some(UTILITIES[0].0.into()),
        id: GIS2D_PLAY_WINDOW_MAIN.into(),
        label: LocalizedLabel::native("Map", "Karte"),
        body_key: GIS2D_PLAY_BODY_COMPOSITE.into(),
        surface_kind: SurfaceKind::TiledMap,
        icon_id: "globe".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🎚️ Collects this window's chrome from its own `🎚️options/*` nodes rather than re-listing them —
/// measures are config-derived per frame by `ArtifactEditor::window_measures`, never frozen into the
/// manifest.
pub fn window_measures(document: &GisMapSnapshot, cfg: &MapWindowConfig, view_state: &semio_plugin::ViewModel) -> Vec<WindowMeasure> {
    let labels = crate::editor::gis2d::terminology::gis2d_labels(view_state);
    use crate::editor::gis2d::modes::edit::windows::map::options;
    vec![
        options::render_mode::measure(cfg, labels),
        options::vector_style::measure(cfg, labels),
        options::lod_mode::measure(document, cfg, view_state),
        options::layers::measure(cfg, labels),
        options::layer_weights::measure(cfg, labels),
        options::snapping::measure(cfg, labels),
    ]
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn default_layer_visibility() -> HashMap<String, bool> {
    GIS_MAP_LAYER_IDS.iter().map(|(id, _, _)| ((*id).into(), true)).collect()
}

fn layer_visibility_json(cfg: &MapWindowConfig) -> String {
    let mut map = default_layer_visibility();
    for (id, visible) in cfg.layer_visibility.iter() {
        map.insert(id.clone(), *visible);
    }
    serde_json::to_string(&map).unwrap_or_else(|_| "{}".into())
}

fn layer_stroke_scale_json(cfg: &MapWindowConfig) -> String {
    let mut map: HashMap<String, f64> = GIS_MAP_LAYER_IDS.iter().map(|(id, _, _)| ((*id).into(), 1.0)).collect();
    for (id, weight) in cfg.layer_stroke_scale.iter() {
        map.insert(id.clone(), clamp_map_layer_weight(*weight));
    }
    serde_json::to_string(&map).unwrap_or_else(|_| "{}".into())
}

/// 🌐️ Rewrites the tile templates to absolute URLs when the host publishes an asset base (the
/// `/osm` + `/vt` tile-proxy routes this plugin declares in its Cargo metadata).
fn apply_gis_map_tile_base_url(scene: &mut TiledMapScene) {
    let Ok(base) = std::env::var("SEMIO_ASSET_BASE_URL") else {
        return;
    };
    let base = base.trim_end_matches('/');
    scene.tile_url_template = format!("{base}/osm/{{z}}/{{x}}/{{y}}.png");
    scene.vector_tile_url_template = format!("{base}/vt/{{z}}/{{x}}/{{y}}.pbf");
}

/// 🪛️ The scene's `(editing tool, selection method)` for the window's active utility: `selectLasso` is the `select`
/// tool drawing a lasso, and anything this window does not declare is the initial `select` with a rectangle.
pub fn map_tool(active_utility_id: Option<&str>) -> (&'static str, &'static str) {
    match active_utility_id.and_then(|id| UTILITIES.iter().find(|utility| utility.0 == id)).map_or(UTILITIES[0].0, |utility| utility.0) {
        "selectLasso" => (UTILITIES[0].0, "lasso"),
        tool => (tool, "rectangle"),
    }
}

/// 🕹️ `interaction` is the live `"features"` domain, resolved by
/// `ArtifactEditor::render_with_request_context` and projected onto the scene's `selection_json`/
/// `hover_json` — the lane `TiledMapHost` feeds straight into the wasm session's `syncInteraction`
/// (highlight) and its hover popup. A `TiledMapHost` feature pick therefore round-trips:
/// `interactionSelect` → framework interaction store → this render → highlighted feature.
pub fn render(document: &GisMapSnapshot, cfg: &MapWindowConfig, interaction: &Gis2dInteractionSnapshot, view: &semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode> {
    let (tool, selection_method) = map_tool(view.active_utility_id.as_deref());
    let mut scene = TiledMapScene::base(gis_map_editing_descriptor_json(document, tool, &cfg.layer_order, !cfg.free_placement), cfg.camera_json.clone());
    scene.render_mode = cfg.render_mode.clone();
    scene.vector_style = cfg.vector_style.clone();
    scene.lod_mode = cfg.lod_mode.clone();
    scene.layer_visibility_json = layer_visibility_json(cfg);
    scene.layer_stroke_scale_json = layer_stroke_scale_json(cfg);
    scene.selection_json = interaction.feature_selection_json(document);
    scene.hover_json = interaction.feature_hover_json(document);
    scene.selection_method = selection_method.into();
    apply_gis_map_tile_base_url(&mut scene);
    scene_surface(GIS2D_PLAY_SURFACE, ContractSurfaceKind::TiledMap, &scene, semio_plugin::surface_name(view.locale, "Map", "Karte"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
