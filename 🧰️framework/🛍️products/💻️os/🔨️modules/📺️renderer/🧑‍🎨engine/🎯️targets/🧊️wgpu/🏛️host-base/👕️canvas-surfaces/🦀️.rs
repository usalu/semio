//! 👕️ Where each painted canvas-2d window sits and where it looks, so the shell can publish the local pointer over it and
//! paint the other authors' cursors there.

use std::cell::RefCell;
use std::collections::BTreeMap;

/// 🖼️ One painted canvas-2d surface: its window, its bounds `[x, y, w, h]` in shell space and its camera `(x, y, zoom)`.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasSurface {
    pub window_id: String,
    pub bounds: [f32; 4],
    pub camera: (f64, f64, f64),
}

/// 🧮️ The most surfaces the registry keeps.
pub const CANVAS_SURFACES: usize = 64;

thread_local! {
    static SURFACES: RefCell<BTreeMap<String, CanvasSurface>> = const { RefCell::new(BTreeMap::new()) };
}

/// 📝️ Records the surface `host_id` as just painted.
pub fn record_canvas_surface(host_id: &str, surface: CanvasSurface) {
    SURFACES.with(|cell| {
        let mut surfaces = cell.borrow_mut();
        if let Some(known) = surfaces.get_mut(host_id) {
            *known = surface;
        } else if surfaces.len() < CANVAS_SURFACES {
            surfaces.insert(host_id.to_owned(), surface);
        }
    });
}

/// 🧹️ Forgets one surface of a closing window; `false` when none is left.
pub fn retire_canvas_surface_step(window_id: &str) -> bool {
    SURFACES.with(|cell| {
        let mut surfaces = cell.borrow_mut();
        let Some(host_id) = surfaces.iter().find(|(_, surface)| surface.window_id == window_id).map(|(host_id, _)| host_id.clone()) else { return false };
        surfaces.remove(&host_id);
        true
    })
}

/// 📋️ Every painted canvas-2d surface.
pub fn canvas_surfaces() -> Vec<CanvasSurface> {
    SURFACES.with(|cell| cell.borrow().values().cloned().collect())
}
