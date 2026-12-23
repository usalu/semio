//! 🔍️ The zoom tool: a click zooms in at the point, Alt-click zooms out, a dragged rectangle is zoomed to, and the same by
//! keyboard. Cameras are `[x, y, zoom]` with the view centre at `(x, y)`; screen points are logical pixels of the view.
//! The TypeScript twin is `🟦️.ts`, both run `🧪️tests/🧫️fixtures/🔍️zoom`.

/// 🔎️ What one click or Enter multiplies the zoom by.
pub const ZOOM_STEP: f64 = 2.0;
pub const ZOOM_MIN: f64 = 0.05;
pub const ZOOM_MAX: f64 = 32.0;
/// 📏️ The screen distance from the press at which a click becomes a rectangle.
pub const DRAG_THRESHOLD: f64 = 4.0;
/// ⌨️ The screen distance one arrow moves or resizes the keyboard rectangle.
pub const KEY_STRIDE: f64 = 20.0;
const MIN_SIDE: f64 = 8.0;

pub type Camera = [f64; 3];

fn clamp(zoom: f64) -> f64 {
    zoom.clamp(ZOOM_MIN, ZOOM_MAX)
}

/// 🌍️ The world point under a screen point.
pub fn world_at([x, y, zoom]: Camera, viewport: [f64; 2], screen: [f64; 2]) -> [f64; 2] {
    [(screen[0] - viewport[0] / 2.0) / zoom + x, (screen[1] - viewport[1] / 2.0) / zoom + y]
}

/// 📌️ Multiplies the zoom by `factor` and keeps the world point under `screen` in place.
pub fn zoom_at(camera: Camera, viewport: [f64; 2], screen: [f64; 2], factor: f64) -> Camera {
    let world = world_at(camera, viewport, screen);
    let zoom = clamp(camera[2] * factor);
    [world[0] - (screen[0] - viewport[0] / 2.0) / zoom, world[1] - (screen[1] - viewport[1] / 2.0) / zoom, zoom]
}

/// ▭ The camera that shows the screen rectangle `[x, y, width, height]` as large as the view allows, centred on it.
pub fn zoom_to_rect(camera: Camera, viewport: [f64; 2], [x, y, width, height]: [f64; 4]) -> Camera {
    let scale = (viewport[0] / width).min(viewport[1] / height);
    if !scale.is_finite() || scale <= 0.0 {
        return camera;
    }
    let center = world_at(camera, viewport, [x + width / 2.0, y + height / 2.0]);
    [center[0], center[1], clamp(camera[2] * scale)]
}

fn rect_between(a: [f64; 2], b: [f64; 2]) -> [f64; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), (a[0] - b[0]).abs(), (a[1] - b[1]).abs()]
}

#[derive(Clone, Copy, Debug)]
struct Drag {
    from: [f64; 2],
    to: [f64; 2],
    out: bool,
    dragged: bool,
}

/// ⌨️ What one key asks of the host.
#[derive(Clone, Debug, PartialEq)]
pub enum ZoomKey {
    Ignored,
    Consumed(String),
    Camera(Camera, String),
}

/// 🔍️ The zoom tool's ephemeral state: the pointer gesture in flight and the keyboard rectangle.
#[derive(Clone, Debug, Default)]
pub struct ZoomTool {
    drag: Option<Drag>,
    rect: Option<[f64; 4]>,
}

fn percent(zoom: f64) -> f64 {
    (zoom * 100.0).round()
}

fn camera_text(locale: &str, camera: Camera) -> String {
    format!("{} {} %", if locale == "de" { "Vergrößerung" } else { "Zoom" }, percent(camera[2]))
}

fn rect_text(locale: &str, [x, y, width, height]: [f64; 4]) -> String {
    let [x, y, width, height] = [x.round(), y.round(), width.round(), height.round()];
    if locale == "de" {
        format!("Zoombereich {x}, {y}, Breite {width}, Höhe {height}")
    } else {
        format!("Zoom area {x}, {y}, width {width}, height {height}")
    }
}

impl ZoomTool {
    pub fn press(&mut self, screen: [f64; 2], alt: bool) {
        self.rect = None;
        self.drag = Some(Drag { from: screen, to: screen, out: alt, dragged: false });
    }

    pub fn drag_to(&mut self, screen: [f64; 2]) {
        if let Some(drag) = self.drag.as_mut() {
            drag.to = screen;
            drag.dragged |= (screen[0] - drag.from[0]).hypot(screen[1] - drag.from[1]) >= DRAG_THRESHOLD;
        }
    }

    /// 🖱️ The camera of the finished gesture, `None` without one.
    pub fn release(&mut self, camera: Camera, viewport: [f64; 2], screen: [f64; 2]) -> Option<Camera> {
        self.drag_to(screen);
        let drag = self.drag.take()?;
        Some(if drag.out {
            zoom_at(camera, viewport, drag.from, 1.0 / ZOOM_STEP)
        } else if drag.dragged {
            zoom_to_rect(camera, viewport, rect_between(drag.from, drag.to))
        } else {
            zoom_at(camera, viewport, drag.from, ZOOM_STEP)
        })
    }

    pub fn cancel(&mut self) -> bool {
        let dragged = self.drag.take().is_some();
        self.rect.take().is_some() || dragged
    }

    /// 🟨️ The screen rectangle `[x, y, width, height]` to outline, of the drag or the keyboard.
    pub fn marquee(&self) -> Option<[f64; 4]> {
        match self.drag {
            Some(drag) => (drag.dragged && !drag.out).then(|| rect_between(drag.from, drag.to)),
            None => self.rect,
        }
    }

    /// ⌨️ Enter zooms in at the view centre or to the keyboard rectangle, Alt+Enter zooms out, Shift+arrows open and resize
    /// the rectangle, arrows move it and Escape drops it. Everything else stays with the camera keys.
    pub fn key(&mut self, camera: Camera, viewport: [f64; 2], key: &str, shift: bool, alt: bool, locale: &str) -> ZoomKey {
        let center = [viewport[0] / 2.0, viewport[1] / 2.0];
        let step = match key {
            "ArrowLeft" => Some([-1.0, 0.0]),
            "ArrowRight" => Some([1.0, 0.0]),
            "ArrowUp" => Some([0.0, -1.0]),
            "ArrowDown" => Some([0.0, 1.0]),
            _ => None,
        };
        match (key, step) {
            ("Enter", _) => {
                let next = match self.rect.take() {
                    Some(rect) if !alt => zoom_to_rect(camera, viewport, rect),
                    _ => zoom_at(camera, viewport, center, if alt { 1.0 / ZOOM_STEP } else { ZOOM_STEP }),
                };
                ZoomKey::Camera(next, camera_text(locale, next))
            }
            ("Escape", _) if self.cancel() => ZoomKey::Consumed(if locale == "de" { "Zoombereich verworfen" } else { "Zoom area dropped" }.into()),
            (_, Some([dx, dy])) if !alt && (shift || self.rect.is_some()) => {
                let [mut x, mut y, mut width, mut height] = self.rect.unwrap_or([viewport[0] / 4.0, viewport[1] / 4.0, viewport[0] / 2.0, viewport[1] / 2.0]);
                if shift {
                    let next = [(width + dx * KEY_STRIDE).max(MIN_SIDE).min(viewport[0]), (height + dy * KEY_STRIDE).max(MIN_SIDE).min(viewport[1])];
                    x += (width - next[0]) / 2.0;
                    y += (height - next[1]) / 2.0;
                    [width, height] = next;
                } else {
                    x += dx * KEY_STRIDE;
                    y += dy * KEY_STRIDE;
                }
                let rect = [x.min(viewport[0] - width).max(0.0), y.min(viewport[1] - height).max(0.0), width, height];
                self.rect = Some(rect);
                ZoomKey::Consumed(rect_text(locale, rect))
            }
            _ => ZoomKey::Ignored,
        }
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🔍️zoom/🦀️.rs"]
mod tests;
