//! 🗺️ GIS 2D play app — the shared `MapHost` projection.
//!
//! 🧭️ App level (not the `gismap` artifact engine) on purpose: it needs BOTH the document and the
//! app-only view state (`MapWindowConfig`), and an artifact must never depend on an app. Every
//! `🎮️commands/*` node that has to hit-test, frame or query the live map goes through here.

use crate::editor::gis2d::modes::edit::windows::map::config::MapWindowConfig;
use crate::tile_coordinates::gis_policy::{gis_map_extension, gis_map_overlays_value};
use crate::GisMapSnapshot;
use semio_framework_surface::tiled_map::projection::lonlat_to_world;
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

/// 🔭️ The closest zoom a framing uses, about 1.4° of longitude across 800 px.
const FRAMED_ZOOM_MAX: f64 = 100_000.0;

/// 🖼️ The camera JSON that shows every `[lon, lat]` of `points` with a margin, `None` without points.
pub fn framed_camera(document: &GisMapSnapshot, cfg: &MapWindowConfig, points: &[[f64; 2]]) -> Option<String> {
    let world: Vec<_> = points.iter().map(|[lon, lat]| lonlat_to_world(*lon, *lat)).collect();
    let first = world.first()?;
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (first.x, first.x, first.y, first.y);
    for point in &world {
        min_x = min_x.min(point.x);
        max_x = max_x.max(point.x);
        min_y = min_y.min(point.y);
        max_y = max_y.max(point.y);
    }
    let mut host = map_host_from(document, cfg);
    let [center_x, center_y, _] = host.camera();
    let (half_width, half_height) = host.world_to_screen_point(center_x, -center_y);
    let zoom = (half_width * 1.6 / (max_x - min_x)).min(half_height * 1.6 / (max_y - min_y)).min(FRAMED_ZOOM_MAX);
    host.set_camera((min_x + max_x) * 0.5, -(min_y + max_y) * 0.5, zoom);
    host.clamp_camera_to_world();
    Some(host.camera_json())
}
//#endregion 🔖️MapHost

//#region 🧪️Tests

//#endregion 🧪️Tests
