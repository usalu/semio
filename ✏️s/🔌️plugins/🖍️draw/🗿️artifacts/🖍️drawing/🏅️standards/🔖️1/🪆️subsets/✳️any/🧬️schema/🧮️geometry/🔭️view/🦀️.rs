//! 🔭️ Camera zoom steps and artboard fitting shared by Drawing surfaces.

/// 🔎️ The smallest zoom the canvas camera accepts, mirrored by the canvas host.
pub const DRAWING_ZOOM_MINIMUM: f64 = 0.05;
/// 🔎️ The largest zoom the canvas camera accepts, mirrored by the canvas host.
pub const DRAWING_ZOOM_MAXIMUM: f64 = 32.0;
/// 🪜️ The factor of one zoom in or zoom out step.
pub const DRAWING_ZOOM_STEP: f64 = 1.25;
/// 📏️ The largest artboard edge a user can author.
pub const DRAWING_ARTBOARD_MAXIMUM: f64 = 1_000_000.0;

/// 🔍️ The zoom after `zoomIn`, `zoomOut` or `zoomActual`; the camera centre stays, so the view centre is the anchor.
pub fn drawing_zoom(zoom: f64, operation: &str) -> Option<f64> {
    let next = match operation { "zoomIn" => zoom * DRAWING_ZOOM_STEP, "zoomOut" => zoom / DRAWING_ZOOM_STEP, "zoomActual" => 1.0, _ => return None };
    Some(next.clamp(DRAWING_ZOOM_MINIMUM, DRAWING_ZOOM_MAXIMUM))
}

/// 🖼️ The move that brings the artwork `[x0, y0, x1, y1]` boxes to the artboard origin, and the artboard size around them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawingArtboardFit {
    pub offset: [f64; 2],
    pub size: [f64; 2],
}

/// 📐️ `None` without any finite box or when the artwork exceeds the authorable artboard.
pub fn drawing_artboard_fit(boxes: impl IntoIterator<Item = [f64; 4]>) -> Option<DrawingArtboardFit> {
    let [x0, y0, x1, y1] = boxes.into_iter().filter(|bounds| bounds.iter().all(|value| value.is_finite())).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])?;
    let size = [(x1 - x0).max(1.0), (y1 - y0).max(1.0)];
    size.iter().all(|edge| *edge <= DRAWING_ARTBOARD_MAXIMUM).then_some(DrawingArtboardFit { offset: [0.0 - x0, 0.0 - y0], size })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
