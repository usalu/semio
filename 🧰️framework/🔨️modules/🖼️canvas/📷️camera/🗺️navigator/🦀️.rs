//! 🗺️ The overview map of a canvas: an upright small picture of the content and the view, which may be turned, and the
//! pointer and key steps that move the camera through it. Twin of `🟦️.ts`.

use crate::rotation::{screen_to_world, view_quad, visible_bounds, world_to_screen, RotatedCamera};

/// 👣️ The share of the view one key step moves, plain and with shift.
pub const NAVIGATOR_KEY_STEP: f64 = 0.1;
/// 📄️ See [`NAVIGATOR_KEY_STEP`].
pub const NAVIGATOR_KEY_PAGE: f64 = 1.0;

/// 📏️ `map = world · scale + offset`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigatorLayout {
    pub scale: f64,
    pub offset: [f64; 2],
}

impl NavigatorLayout {
    /// ➡️ The map point of a world point.
    pub fn to_map(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [x * self.scale + self.offset[0], y * self.scale + self.offset[1]]
    }

    /// ⬅️ The world point of a map point.
    pub fn to_world(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [(x - self.offset[0]) / self.scale, (y - self.offset[1]) / self.scale]
    }
}

/// ✊️ One open pointer drag: the layout of the press, held so the map does not rescale under the pointer, and the vector
/// from the pointed world point to the camera centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigatorDrag {
    pub layout: NavigatorLayout,
    pub grab: [f64; 2],
}

/// 🧩️ Fits the content box `[x0, y0, x1, y1]`, if any, together with the view into a map of `map` size.
pub fn navigator_layout(content: Option<[f64; 4]>, camera: &RotatedCamera, viewport: [f64; 2], map: [f64; 2], padding: f64) -> NavigatorLayout {
    let view = visible_bounds(camera, viewport);
    let [x0, y0, x1, y1] = content.filter(|bounds| bounds.iter().all(|value| value.is_finite())).map_or(view, |[a, b, c, d]| [view[0].min(a), view[1].min(b), view[2].max(c), view[3].max(d)]);
    let inner = map.map(|side| (side - 2.0 * padding).max(1.0));
    let scale = (inner[0] / (x1 - x0).max(1e-9)).min(inner[1] / (y1 - y0).max(1e-9));
    NavigatorLayout { scale, offset: [map[0] / 2.0 - (x0 + x1) / 2.0 * scale, map[1] / 2.0 - (y0 + y1) / 2.0 * scale] }
}

/// 🔶️ The view as a quadrilateral on the map.
pub fn navigator_view(layout: &NavigatorLayout, camera: &RotatedCamera, viewport: [f64; 2]) -> [[f64; 2]; 4] {
    view_quad(camera, viewport).map(|corner| layout.to_map(corner))
}

/// 👇️ Opens a drag at a map point. A press outside the view centres the view there first.
pub fn navigator_press(layout: NavigatorLayout, camera: &RotatedCamera, viewport: [f64; 2], point: [f64; 2]) -> (RotatedCamera, NavigatorDrag) {
    let world = layout.to_world(point);
    let [x, y] = world_to_screen(camera, viewport, world);
    let inside = x >= 0.0 && x <= viewport[0] && y >= 0.0 && y <= viewport[1];
    let grab = if inside { [camera.x - world[0], camera.y - world[1]] } else { [0.0, 0.0] };
    let drag = NavigatorDrag { layout, grab };
    (navigator_drag(&drag, camera, point), drag)
}

/// ✋️ The camera of a pointer at `point` during a drag.
pub fn navigator_drag(drag: &NavigatorDrag, camera: &RotatedCamera, point: [f64; 2]) -> RotatedCamera {
    let [x, y] = drag.layout.to_world(point);
    RotatedCamera { x: x + drag.grab[0], y: y + drag.grab[1], ..*camera }
}

/// ⌨️ Arrows move the view along the map by a share of what it shows, `Home` centres the content; `None` for other keys.
pub fn navigator_key(content: Option<[f64; 4]>, camera: &RotatedCamera, viewport: [f64; 2], key: &str, shift: bool) -> Option<RotatedCamera> {
    if key == "Home" {
        let [x, y] = content.map_or([0.0, 0.0], |[x0, y0, x1, y1]| [(x0 + x1) / 2.0, (y0 + y1) / 2.0]);
        return Some(RotatedCamera { x, y, ..*camera });
    }
    let share = if shift { NAVIGATOR_KEY_PAGE } else { NAVIGATOR_KEY_STEP };
    let centre = screen_to_world(camera, viewport, [viewport[0] / 2.0, viewport[1] / 2.0]);
    let [across, down] = viewport.map(|side| side / camera.zoom * share);
    let [dx, dy] = match key {
        "ArrowLeft" => [-across, 0.0],
        "ArrowRight" => [across, 0.0],
        "ArrowUp" => [0.0, -down],
        "ArrowDown" => [0.0, down],
        _ => return None,
    };
    Some(RotatedCamera { x: centre[0] + dx, y: centre[1] + dy, ..*camera })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
