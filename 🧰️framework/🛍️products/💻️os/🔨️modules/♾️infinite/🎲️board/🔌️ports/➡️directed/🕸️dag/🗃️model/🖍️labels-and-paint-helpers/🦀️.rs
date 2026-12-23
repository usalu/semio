//! 🖍️ Labels and paint helpers of the DAG model: handle caps, the computing and status borders and the note caret. See [`super`].

use super::*;

pub fn handle_cap_peak(center: canvas::Point, outward: canvas::Vec2, radius: f64, shape: PortShape) -> canvas::Point {
    match shape {
        PortShape::Semicircle => handle_exterior_cap_peak(center, outward, radius),
        PortShape::Triangle => handle_exterior_cap_triangle_peak(center, outward, radius),
    }
}

pub fn handle_cap_fill_path(center: canvas::Point, outward: canvas::Vec2, radius: f64, shape: PortShape) -> canvas::BezPath {
    match shape {
        PortShape::Semicircle => handle_exterior_cap_fill_path(center, outward, radius),
        PortShape::Triangle => handle_exterior_cap_triangle_fill_path(center, outward, radius),
    }
}

pub fn handle_cap_stroke_path(center: canvas::Point, outward: canvas::Vec2, radius: f64, shape: PortShape) -> canvas::BezPath {
    match shape {
        PortShape::Semicircle => handle_exterior_cap_stroke_path(center, outward, radius),
        PortShape::Triangle => handle_exterior_cap_triangle_stroke_path(center, outward, radius),
    }
}

#[allow(clippy::too_many_arguments, reason = "internal rendering helper takes scene/camera/viewport/geometry/color context flatly, matching this crate's paint_* convention")]
pub fn paint_computing_border_arc(scene: &mut canvas::Scene, aff: &canvas::Affine, rect: &canvas::Rect, cam_zoom: f64, color: canvas::Color, start_t: f64, dashed: bool) {
    use canvas::{BezPath, Stroke};
    const SEGMENTS: usize = 40;
    const ARC_FRACTION: f64 = 0.24;
    let mut path = BezPath::new();
    for i in 0..=SEGMENTS {
        let local = i as f64 / SEGMENTS as f64;
        let t = (start_t + local * ARC_FRACTION).fract();
        let p = rect_perimeter_point(rect, t);
        if i == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    let stroke_px = dag_world_stroke(DAG_CHROME_STROKE_SCREEN_PX * 1.75, cam_zoom);
    let mut stroke = Stroke::new(stroke_px);
    if dashed {
        stroke.set_dash_pattern(vec![stroke_px * 2.5, stroke_px * 2.0]);
    }
    scene.stroke(&stroke, *aff, color, None, &path);
}

pub fn paint_eval_status_border(scene: &mut canvas::Scene, aff: &canvas::Affine, rect: &canvas::Rect, cam_zoom: f64, color: canvas::Color, dashed: bool) {
    paint_computing_border_arc(scene, aff, rect, cam_zoom, color, 0.0, dashed);
}

fn rect_perimeter_point(rect: &canvas::Rect, t: f64) -> canvas::Point {
    use canvas::Point;
    let t = t.fract();
    let w = rect.width();
    let h = rect.height();
    let perim = 2.0 * (w + h);
    let mut d = t * perim;
    if d <= w {
        return Point::new(rect.x0() + d, rect.y0());
    }
    d -= w;
    if d <= h {
        return Point::new(rect.x1(), rect.y0() + d);
    }
    d -= h;
    if d <= w {
        return Point::new(rect.x1() - d, rect.y1());
    }
    d -= w;
    Point::new(rect.x0(), rect.y1() - d)
}

/// ✍️ The caret of a note being edited, inside its centred control text.
#[allow(clippy::too_many_arguments, reason = "internal rendering helper takes scene/camera/viewport/geometry/color context flatly, matching this crate's paint_* convention")]
pub fn paint_note_caret_bar(scene: &mut canvas::Scene, aff: &canvas::Affine, node: &DagNodeSpec, caret_byte: usize, text: &str, font_px: f64, fill: canvas::Color, zoom: f64) {
    use canvas::FillRule;
    use canvas::Rect;
    let Some((_, y0, _, y1)) = dag_control_bounds(node) else {
        return;
    };
    let mut boundary = caret_byte.min(text.len());
    while !text.is_char_boundary(boundary) {
        boundary -= 1;
    }
    let caret_x = note_text_origin_x(node, text, font_px) + canvas::text::label_table_width(&text[..boundary], font_px);
    let caret_y = (y0 + y1) * 0.5;
    let bar_w = 1.5 / zoom.max(0.05);
    let rect = Rect::new(caret_x.min(node.x + node.width * 0.5 - DAG_NODE_PADDING), caret_y - font_px * 0.55, caret_x.min(node.x + node.width * 0.5 - DAG_NODE_PADDING) + bar_w, caret_y + font_px * 0.55);
    scene.fill(FillRule::NonZero, *aff, fill, None, &rect);
}
