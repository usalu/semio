//! 🔄️ A rotated canvas view: `screen = R(degrees) · (document − camera) · zoom + viewport / 2`, in logical screen pixels
//! with y down, so positive degrees turn the view clockwise. The linear part has determinant `zoom²`: the view never
//! mirrors. At zero degrees it is the law of the unrotated canvas camera. The device pixel ratio stays outside.

/// 📷️ The document point at the viewport's centre, the screen pixels per document pixel and the view's turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RotatedCamera {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
    pub degrees: f64,
}

/// 🔲️ An axis-aligned rectangle, in document or screen pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// 🔁️ `degrees` as the same turn in `0..360`.
pub fn normalize(degrees: f64) -> f64 {
    let turned = degrees.rem_euclid(360.0);
    if turned < 360.0 { turned } else { 0.0 }
}

/// 🧭️ Cosine and sine of the turn, exact at every quarter.
pub fn basis(degrees: f64) -> (f64, f64) {
    let turned = normalize(degrees);
    if turned == 0.0 {
        (1.0, 0.0)
    } else if turned == 90.0 {
        (0.0, 1.0)
    } else if turned == 180.0 {
        (-1.0, 0.0)
    } else if turned == 270.0 {
        (0.0, -1.0)
    } else {
        let (sine, cosine) = turned.to_radians().sin_cos();
        (cosine, sine)
    }
}

/// 🧮️ `[a, b, c, d, e, f]` of the document-to-screen transform, in the order of a canvas `setTransform`.
pub fn content_affine(camera: RotatedCamera, viewport: [f64; 2]) -> [f64; 6] {
    let (cosine, sine) = basis(camera.degrees);
    let (a, b) = (cosine * camera.zoom, sine * camera.zoom);
    [a, b, -b, a, viewport[0] / 2.0 - a * camera.x + b * camera.y, viewport[1] / 2.0 - b * camera.x - a * camera.y]
}

/// 🖥️ Where a document point is drawn.
pub fn document_to_screen(camera: RotatedCamera, viewport: [f64; 2], point: [f64; 2]) -> [f64; 2] {
    let (cosine, sine) = basis(camera.degrees);
    let (x, y) = (point[0] - camera.x, point[1] - camera.y);
    [(cosine * x - sine * y) * camera.zoom + viewport[0] / 2.0, (sine * x + cosine * y) * camera.zoom + viewport[1] / 2.0]
}

/// 📄️ The document point under a screen point.
pub fn screen_to_document(camera: RotatedCamera, viewport: [f64; 2], point: [f64; 2]) -> [f64; 2] {
    let (cosine, sine) = basis(camera.degrees);
    let (x, y) = ((point[0] - viewport[0] / 2.0) / camera.zoom, (point[1] - viewport[1] / 2.0) / camera.zoom);
    [cosine * x + sine * y + camera.x, cosine * y - sine * x + camera.y]
}

fn around(rect: Rect, map: impl Fn([f64; 2]) -> [f64; 2]) -> Rect {
    let corners = [[rect.x, rect.y], [rect.x + rect.width, rect.y], [rect.x, rect.y + rect.height], [rect.x + rect.width, rect.y + rect.height]].map(map);
    let low = |axis: usize| corners.iter().map(|corner| corner[axis]).fold(f64::INFINITY, f64::min);
    let high = |axis: usize| corners.iter().map(|corner| corner[axis]).fold(f64::NEG_INFINITY, f64::max);
    Rect { x: low(0), y: low(1), width: high(0) - low(0), height: high(1) - low(1) }
}

/// 🔭️ The smallest document rectangle holding everything the viewport shows: what tile culling loads.
pub fn visible_bounds(camera: RotatedCamera, viewport: [f64; 2]) -> Rect {
    around(Rect { x: 0.0, y: 0.0, width: viewport[0], height: viewport[1] }, |corner| screen_to_document(camera, viewport, corner))
}

/// 📦️ The smallest screen rectangle holding a document rectangle: what a repaint invalidates.
pub fn screen_bounds(camera: RotatedCamera, viewport: [f64; 2], rect: Rect) -> Rect {
    around(rect, |corner| document_to_screen(camera, viewport, corner))
}

/// 🎯️ Whether the screen point lies on the document rectangle, its left and top edges included.
pub fn hits_rect(camera: RotatedCamera, viewport: [f64; 2], screen: [f64; 2], rect: Rect) -> bool {
    let [x, y] = screen_to_document(camera, viewport, screen);
    x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height
}

/// 📍️ Whether the screen point lies within `radius` screen pixels of a document point, as a handle is picked.
pub fn hits_point(camera: RotatedCamera, viewport: [f64; 2], screen: [f64; 2], point: [f64; 2], radius: f64) -> bool {
    let [x, y] = document_to_screen(camera, viewport, point);
    (screen[0] - x).hypot(screen[1] - y) <= radius
}

/// ✋️ The camera after the content is dragged by `delta` screen pixels.
pub fn pan(camera: RotatedCamera, viewport: [f64; 2], delta: [f64; 2]) -> RotatedCamera {
    let [x, y] = screen_to_document(camera, viewport, [viewport[0] / 2.0 - delta[0], viewport[1] / 2.0 - delta[1]]);
    RotatedCamera { x, y, ..camera }
}

/// ⚓️ `camera` at another zoom and turn, with the document point under `anchor` staying there.
pub fn anchored(camera: RotatedCamera, viewport: [f64; 2], anchor: [f64; 2], zoom: f64, degrees: f64) -> RotatedCamera {
    let held = screen_to_document(camera, viewport, anchor);
    let next = RotatedCamera { x: 0.0, y: 0.0, zoom, degrees: normalize(degrees) };
    let offset = screen_to_document(next, viewport, anchor);
    RotatedCamera { x: held[0] - offset[0], y: held[1] - offset[1], ..next }
}

/// 🔍️ The camera that shows all of `content` turned by `degrees`, `padding` screen pixels from every edge.
pub fn fit(content: Rect, viewport: [f64; 2], padding: f64, degrees: f64, limits: [f64; 2]) -> RotatedCamera {
    let (cosine, sine) = basis(degrees);
    let width = cosine.abs() * content.width + sine.abs() * content.height;
    let height = sine.abs() * content.width + cosine.abs() * content.height;
    let scale = |side: f64, extent: f64| if extent > 0.0 { (side - padding * 2.0).max(1.0) / extent } else { f64::INFINITY };
    let zoom = scale(viewport[0], width).min(scale(viewport[1], height));
    let zoom = if zoom.is_finite() { zoom } else { 1.0 };
    RotatedCamera { x: content.x + content.width / 2.0, y: content.y + content.height / 2.0, zoom: zoom.clamp(limits[0], limits[1]), degrees: normalize(degrees) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
