//! 🗺️ World3d terrain overlay: the regions, routes and position markers drawn over a terrain tile, and the pick of a marker.

use super::*;
use semio_os_infinite_world_scene::WorldTerrainState;

/// 📍 Appends depth-tested geographic overlay lines for a resident terrain tile.
pub fn append_terrain_overlay_lines(terrain: &mut WorldTerrainState, tile: (u32, u32, u32), camera: &Camera3d, viewport: Rect, lines: &mut Vec<LineVertex3d>) {
    let Some(overlays) = terrain.tile_overlays(tile) else { return };
    let color = |[r, g, b]: [u8; 3]| [srgb_byte_to_linear(r), srgb_byte_to_linear(g), srgb_byte_to_linear(b), 1.0];
    let bias = terrain_overlay_bias(tile.0);
    for (paths, color) in [(&overlays.regions, color([0x4f, 0xd4, 0xe8])), (&overlays.routes, color([0xf7, 0xf4, 0xe8]))] {
        lines.extend(paths.iter().flat_map(|path| path.segments.iter().flatten()).map(|[x, y, z]| LineVertex3d { position: [*x, *y, z + bias], color }));
    }
    let [forward, right, up] = terrain_marker_axes(camera);
    let color = color([0xf8, 0xd9, 0x4e]);
    for marker in &overlays.positions {
        let (tip, pixel) = terrain_marker_tip(camera, viewport, marker.point, bias, forward);
        let shoulder = tip.add(up.scale(7.0 * pixel));
        let points = [tip, shoulder.add(right.scale(4.0 * pixel)), tip.add(up.scale(12.0 * pixel)), shoulder.sub(right.scale(4.0 * pixel)), tip];
        lines.extend(points.windows(2).flatten().map(|point| LineVertex3d { position: point.to_array(), color }));
    }
}

fn terrain_overlay_bias(zoom: u32) -> f32 {
    (40_075_200.0 / (1_u64 << zoom) as f32 * 0.0002).clamp(0.1, 20.0)
}

fn terrain_marker_axes(camera: &Camera3d) -> [Vec3; 3] {
    let forward = camera.target.sub(camera.position).normalize();
    let right = forward.cross(camera.up);
    let right = if right.length() > 1e-6 { right.normalize() } else { Vec3::new(1.0, 0.0, 0.0) };
    [forward, right, right.cross(forward)]
}

fn terrain_marker_tip(camera: &Camera3d, viewport: Rect, [x, y, z]: [f32; 3], bias: f32, forward: Vec3) -> (Vec3, f32) {
    let tip = Vec3::new(x, y, z + bias);
    let pixel = world_units_per_pixel(camera, viewport, tip.sub(camera.position).dot(forward));
    (tip, pixel)
}

/// 📍️ The id of the nearest position marker under the ray, unless the terrain hides it.
pub fn pick_terrain_position_marker<'a>(terrain: &'a WorldTerrainState, camera: &Camera3d, viewport: Rect, origin: Vec3, direction: Vec3, terrain_depth: Option<f32>) -> Option<&'a str> {
    let [forward, right, up] = terrain_marker_axes(camera);
    let alignment = direction.dot(forward);
    if alignment <= 1e-6 {
        return None;
    }
    terrain.visible_overlay_tiles()
        .flat_map(|((zoom, _, _), tile)| tile.positions.iter().map(move |marker| (zoom, marker)))
        .filter_map(|(zoom, marker)| {
            let (tip, pixel) = terrain_marker_tip(camera, viewport, marker.point, terrain_overlay_bias(zoom), forward);
            let depth = tip.sub(origin).dot(forward) / alignment;
            if marker.id.is_empty() || marker.id.len() > 256 || !depth.is_finite() || depth < 0.0 || terrain_depth.is_some_and(|ground| ground < depth) {
                return None;
            }
            let offset = origin.add(direction.scale(depth)).sub(tip);
            let height = offset.dot(up) / pixel;
            let width = offset.dot(right).abs() / pixel;
            let half_width = 4.0 * (height / 7.0).min((12.0 - height) / 5.0);
            (width <= half_width + 2.0 && (-2.0..=14.0).contains(&height)).then_some((depth, marker.id.as_str()))
        })
        .min_by(|(depth_a, id_a), (depth_b, id_b)| depth_a.total_cmp(depth_b).then_with(|| id_a.cmp(id_b)))
        .map(|(_, id)| id)
}
