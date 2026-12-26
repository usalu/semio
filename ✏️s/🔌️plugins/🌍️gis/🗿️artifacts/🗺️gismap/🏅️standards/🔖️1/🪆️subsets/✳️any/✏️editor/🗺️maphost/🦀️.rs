//! 🗺️ GIS 2D play app — the shared `MapHost` projection.
//!
//! 🧭️ App level (not the `gismap` artifact engine) on purpose: it needs BOTH the document and the
//! app-only view state (`MapWindowConfig`), and an artifact must never depend on an app. Every
//! `🎮️commands/*` node that has to hit-test, frame or query the live map goes through here.

use crate::editor::gis2d::modes::edit::windows::map::config::MapWindowConfig;
use crate::tile_coordinates::gis_policy::{gis_map_camera_box, gis_map_extension, gis_map_overlays_value, GIS_MAP_FRAMED_ZOOM_MAX};
use crate::GisMapSnapshot;
use semio_framework_surface::tiled_map::projection::WORLD_HALF;
use semio_framework_surface::tiled_map::MapHost;
use serde_json::Value;

//#region 🔖️MapHost
/// 🗺️ Builds a `MapHost` rendering by the GIS map policy from the document content (its GIS
/// overlays) plus the config's camera/render/style/LOD/selection view state.
pub fn map_host_from(document: &GisMapSnapshot, cfg: &MapWindowConfig) -> MapHost {
    let mut host = MapHost::with_extension(gis_map_extension());
    let _ = host.sync_map_json(&semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::object([("overlays".into(), gis_map_overlays_value(document))])));
    if let Ok(camera) = serde_json::from_str::<Value>(&cfg.camera_json) {
        let x = camera.get("x").and_then(|value| value.as_f64()).unwrap_or(0.0);
        let y = camera.get("y").and_then(|value| value.as_f64()).unwrap_or(0.0);
        let zoom = camera.get("zoom").and_then(|value| value.as_f64()).unwrap_or(1.0);
        host.set_camera(x, y, zoom);
    }
    host.set_render_mode(&cfg.render_mode);
    host.set_vector_style(&cfg.vector_style);
    host.set_lod_mode(&cfg.lod_mode);
    host
}

/// 🖼️ The framing camera of the box `span` around `[x, y]` (camera space). Only the window knows its size, so this names the
/// centre, the `span` to show and the closest zoom; the map host resolves it
/// (`semio_framework_surface::tiled_map::framing_camera`) and writes the plain camera back.
fn framing([x, y]: [f64; 2], span: [f64; 2], keep: bool, focus: bool) -> String {
    serde_json::json!({ "x": x, "y": y, "zoom": GIS_MAP_FRAMED_ZOOM_MAX, "span": span, "keep": keep, "focus": focus }).to_string()
}

/// 🖼️ The camera framing every `[lon, lat]` of `points`, `None` without points; with `keep` a window already showing them
/// usefully stays where it is.
pub fn framed_camera(points: &[[f64; 2]], keep: bool) -> Option<String> {
    gis_map_camera_box(points).map(|(centre, span)| framing(centre, span, keep, false))
}

/// 🔍️ The camera focusing every `[lon, lat]` of `points`: it frames them, but a window already closer that shows them all is
/// only centred on them.
pub fn focused_camera(points: &[[f64; 2]]) -> Option<String> {
    gis_map_camera_box(points).map(|(centre, span)| framing(centre, span, false, true))
}

/// 🌍️ The camera framing the whole world.
pub fn world_camera() -> String {
    framing([0.0; 2], [2.0 * WORLD_HALF; 2], false, false)
}
//#endregion 🔖️MapHost

//#region 🧪️Tests

//#endregion 🧪️Tests
