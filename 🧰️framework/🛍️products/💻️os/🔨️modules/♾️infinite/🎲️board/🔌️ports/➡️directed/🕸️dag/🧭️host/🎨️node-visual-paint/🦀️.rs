//! 🎨️ Node visual paint of the DAG host: the body, category strip, status and selection marks, and every non-text row of a node; text rows are drawn by the presentation. See [`super`].

use super::*;

const CATEGORY_STRIP: f64 = 3.0;
const HATCH_STEP_SCREEN_PX: f64 = 6.0;
/// 🔁️ Distance of the second outline that marks a node running its body over a list or in rounds, at every level.
const LOOP_FRAME_INSET_SCREEN_PX: f64 = 3.0;

fn hatch(scene: &mut canvas::Scene, aff: &canvas::Affine, rect: &canvas::Rect, zoom: f64, color: canvas::Color) {
    let step = (HATCH_STEP_SCREEN_PX / zoom.max(0.05)).max(2.0);
    let mut path = canvas::BezPath::new();
    let mut offset = step;
    while offset < rect.width() + rect.height() {
        let top = offset.min(rect.width());
        let drop = offset - top;
        let left = offset.min(rect.height());
        let shift = offset - left;
        path.move_to(canvas::Point::new(rect.x0() + top, rect.y0() + drop));
        path.line_to(canvas::Point::new(rect.x0() + shift, rect.y0() + left));
        offset += step;
    }
    scene.stroke(&canvas::Stroke::new(dag_world_stroke(1.0, zoom)), *aff, color, None, &path);
}

fn segments(points: &[(f64, f64)]) -> canvas::BezPath {
    let mut path = canvas::BezPath::new();
    for pair in points.chunks_exact(2) {
        path.move_to(canvas::Point::new(pair[0].0, pair[0].1));
        path.line_to(canvas::Point::new(pair[1].0, pair[1].1));
    }
    path
}

fn hex_color(value: &str) -> Option<canvas::Color> {
    let digits = value.strip_prefix('#').filter(|digits| digits.len() == 6 && digits.is_ascii())?;
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some(canvas::Color::from_rgba8(channel(0)?, channel(2)?, channel(4)?, 255))
}

/// 🖌️ The engine's share of one row: a shape in world units around the row's anchor.
#[allow(clippy::too_many_arguments, reason = "internal rendering helper takes scene/camera/viewport/geometry/color context flatly, matching this crate's paint_* convention")]
fn paint_row_mark(viewport_state: &DagViewportState, graph: &DagGraphState, paint: &DagPaintState, scene: &mut canvas::Scene, aff: &canvas::Affine, cam: &canvas::camera::Camera, viewport: &canvas::camera::Viewport, node: &DagNodeSpec, row: &DagTextRow, ink: canvas::Color) {
    use canvas::camera::world_to_screen;
    use canvas::{Circle, FillRule, Point, Rect, Stroke};
    let theme = &viewport_state.canvas_theme;
    let zoom = cam.zoom.max(0.05);
    let ink = canvas_color_with_alpha(ink, (row.opacity * 255.0) as u8);
    let [left, top, right, bottom] = row.zoomed_box(zoom).map(|value| value / zoom);
    let (center, width, height) = (Point::new((left + right) * 0.5, (top + bottom) * 0.5), right - left, bottom - top);
    let line = Stroke::new(dag_world_stroke(DAG_CHROME_STROKE_SCREEN_PX, zoom));
    match row.role {
        DagRowRole::Icon => {
            let screen = world_to_screen(cam, viewport, center);
            paint.icon_paint_cache.append_icon_at_screen_rect(scene, &row.text, semio_os_infinite_board_engine::IconScreenRect { center: screen, width: row.width, height: row.height }, ink, theme.node_fill, false);
        }
        DagRowRole::Badge => {
            let radius = width * 0.5;
            match row.text.as_str() {
                "error" => {
                    scene.fill(FillRule::NonZero, *aff, theme.node_stroke_error, None, &Circle::new(center, radius));
                    scene.stroke(&line, *aff, theme.node_fill, None, &segments(&[(left + radius * 0.5, top + radius * 0.5), (right - radius * 0.5, bottom - radius * 0.5), (right - radius * 0.5, top + radius * 0.5), (left + radius * 0.5, bottom - radius * 0.5)]));
                }
                "blocked" => scene.fill(FillRule::NonZero, *aff, theme.node_stroke_blocked, None, &Rect::new(left, top, right, bottom)),
                "queued" => scene.stroke(&line, *aff, theme.node_stroke_stale, None, &Circle::new(center, radius)),
                _ => scene.fill(FillRule::NonZero, *aff, theme.node_stroke_computing, None, &Circle::new(center, radius)),
            }
        }
        DagRowRole::Action => {
            let (x0, x1, y0, y1) = (left + width * 0.25, right - width * 0.25, top + height * 0.25, bottom - height * 0.25);
            let path = match row.text.as_str() {
                "add-input" | "add-output" => segments(&[(x0, center.y), (x1, center.y), (center.x, y0), (center.x, y1)]),
                "expand" => segments(&[(x0, y0), (x1, center.y), (x1, center.y), (x0, y1)]),
                "collapse" => segments(&[(x0, y0), (center.x, y1), (center.x, y1), (x1, y0)]),
                _ => segments(&[(x0, y1), (x1, y0), (x1, y0), (center.x, y0), (x1, y0), (x1, center.y)]),
            };
            scene.stroke(&line, *aff, ink, None, &path);
        }
        DagRowRole::Picture => {
            let frame = Rect::new(left, top, right, bottom);
            scene.stroke(&line, *aff, theme.edge_stroke, None, &frame);
            let source = match &node.kind {
                DagNodeKind::Image { src, .. } => src.as_str(),
                DagNodeKind::Preview { content: DagPreviewContent::Image { src }, .. } => src.as_str(),
                DagNodeKind::Screen { media: Some(media), .. } => media.src.as_str(),
                _ => "",
            };
            if row.text == "cluster" {
                for [x, y, w, h] in graph.scene.facts.get(&node.id).and_then(|facts| facts.cluster.as_ref()).map_or(&[][..], |picture| picture.nodes.as_slice()).iter().copied() {
                    scene.fill(FillRule::NonZero, *aff, canvas_color_with_alpha(ink, ui_styling::opacities::DIM_LABEL_ALPHA), None, &Rect::new(left + x * width, top + y * height, left + (x + w) * width, top + (y + h) * height));
                }
            } else {
                let screen = world_to_screen(cam, viewport, center);
                paint.paint_preview_image_content(scene, screen, width * zoom, height * zoom, source, ink, theme.raster_clear);
            }
        }
        DagRowRole::Control => {
            let frame = Rect::new(left, top, right, bottom);
            match row.control {
                Some(DagControlKind::Slider) => {}
                Some(DagControlKind::Toggle) => {
                    let radius = height * 0.4;
                    let on = matches!(row.value.as_str(), "true" | "1" | "on");
                    let knob = Point::new(if on { center.x + radius } else { center.x - radius }, center.y);
                    scene.stroke(&line, *aff, ink, None, &Rect::new(center.x - radius * 2.0, center.y - radius, center.x + radius * 2.0, center.y + radius));
                    scene.fill(FillRule::NonZero, *aff, if on { ink } else { theme.edge_stroke }, None, &Circle::new(knob, radius * 0.8));
                }
                Some(DagControlKind::Colour) => {
                    if let Some(color) = hex_color(&row.value) {
                        scene.fill(FillRule::NonZero, *aff, color, None, &frame);
                    }
                    scene.stroke(&line, *aff, ink, None, &frame);
                }
                _ => scene.stroke(&line, *aff, theme.edge_stroke, None, &frame),
            }
        }
        _ => {}
    }
}

/// 🎨️ Paints one node without its text.
#[allow(clippy::too_many_arguments, reason = "internal rendering helper takes scene/camera/viewport/geometry/color context flatly, matching this crate's paint_* convention")]
pub(super) fn paint_node_visual(viewport_state: &DagViewportState, graph: &DagGraphState, paint: &DagPaintState, notes: &DagNotesState, scene: &mut canvas::Scene, aff: &canvas::Affine, cam: &canvas::camera::Camera, viewport: &canvas::camera::Viewport, lod: DagDrawLod, node: &DagNodeSpec, rows: &[DagTextRow], chrome: DagNodePaintChrome) {
    use canvas::{FillRule, Rect, Stroke};

    let theme = &viewport_state.canvas_theme;
    let (hw, hh) = (node.width * 0.5, node.height * 0.5);
    let rect = Rect::new(node.x - hw, node.y - hh, node.x + hw, node.y + hh);
    let tint = chrome.tint_highlighted();
    let fill = dag_node_paint_fill(lod, theme, chrome.is_dimmed, chrome.is_selected, chrome.is_highlighted, chrome.is_hovered).map(|color| canvas_color_with_alpha(color, chrome.body_fill_alpha));
    let stroke = dag_node_body_stroke(theme, chrome.is_dimmed, chrome.is_selected, tint, chrome.is_hovered);
    let ink = dag_node_label_fill(theme, chrome.is_dimmed, chrome.is_selected, tint, chrome.is_hovered);
    let stroke_px = dag_world_stroke(dag_node_stroke_screen_px(chrome.is_dimmed, chrome.is_selected, chrome.is_highlighted, chrome.is_hovered), cam.zoom);
    let category = dag_category_color(graph.scene.facts.get(&node.id).and_then(|facts| facts.category.as_deref()));
    let minimap = lod == DagDrawLod::Minimap;
    if let Some(fill) = fill {
        let marked = chrome.is_selected || chrome.is_highlighted || chrome.is_hovered;
        scene.fill(FillRule::NonZero, *aff, if minimap && !marked { category } else { fill }, None, &rect);
    }
    if !minimap {
        scene.fill(FillRule::NonZero, *aff, category, None, &Rect::new(node.x - hw, node.y - hh, node.x - hw + CATEGORY_STRIP, node.y + hh));
        scene.stroke(&Stroke::new(stroke_px), *aff, stroke, None, &rect);
    }
    if graph.scene.facts.get(&node.id).is_some_and(|facts| facts.mode.is_some()) {
        let inset = dag_world_stroke(LOOP_FRAME_INSET_SCREEN_PX, cam.zoom).min(hw.min(hh) * 0.5);
        scene.stroke(&Stroke::new(dag_world_stroke(DAG_CHROME_STROKE_SCREEN_PX, cam.zoom)), *aff, ink, None, &Rect::new(rect.x0() + inset, rect.y0() + inset, rect.x1() - inset, rect.y1() - inset));
    }
    if chrome.is_selected {
        let gap = dag_world_stroke(3.0, cam.zoom);
        scene.stroke(&Stroke::new(stroke_px), *aff, theme.node_stroke_selected, None, &Rect::new(rect.x0() - gap, rect.y0() - gap, rect.x1() + gap, rect.y1() + gap));
        scene.stroke(&Stroke::new(stroke_px), *aff, theme.node_stroke_selected, None, &rect);
    }
    match chrome.eval_status {
        DagNodeEvalStatusKind::Computing => paint.paint_computing_active_border(scene, aff, &rect, cam.zoom, theme.node_stroke_computing),
        DagNodeEvalStatusKind::Queued => paint.paint_computing_stale_border(scene, aff, &rect, cam.zoom, theme.node_stroke_stale),
        DagNodeEvalStatusKind::Error => {
            scene.stroke(&Stroke::new(dag_world_stroke(DAG_CHROME_STROKE_SCREEN_PX * 2.5, cam.zoom)), *aff, theme.node_stroke_error, None, &rect);
            if minimap {
                hatch(scene, aff, &rect, cam.zoom, theme.node_stroke_error);
            }
        }
        DagNodeEvalStatusKind::Blocked => paint_eval_status_border(scene, aff, &rect, cam.zoom, theme.node_stroke_blocked, true),
        DagNodeEvalStatusKind::Ok => {}
    }
    if lod.uses_channel_row_pick() {
        graph.paint_computation_channel_row_highlights(scene, aff, node, theme, chrome.is_dimmed);
    }
    if lod.shows_port_labels() {
        let y = node.y - hh + DAG_HEADER_HEIGHT;
        scene.stroke(&Stroke::new(dag_world_stroke(1.0, cam.zoom)), *aff, canvas_color_with_alpha(stroke, ui_styling::opacities::DIM_STROKE_ALPHA), None, &segments(&[(node.x - hw, y), (node.x + hw, y)]));
    }
    for row in rows {
        paint_row_mark(viewport_state, graph, paint, scene, aff, cam, viewport, node, row, ink);
    }
    if let (DagNodeKind::Note { text, .. }, Some(edit)) = (&node.kind, &notes.editing_note) {
        if edit.node_id == node.id && notes.caret_visible && dag_control_bounds(node).is_some() {
            paint_note_caret_bar(scene, aff, node, edit.caret, text, dag_label_paint_px(cam.zoom) / cam.zoom.max(0.05), ink, cam.zoom);
        }
    }
}
