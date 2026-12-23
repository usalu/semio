//! 🖍️ Paint state and palette of the DAG host: the paint state methods, the canvas palette setter and the label overlay rows of a node spec. See [`super`].

use super::*;
use semio_os_infinite_board_dag_model::dag_level_mix;

/// 🔭️ The level a gesture, a forced choice or manual mode holds the frame at; `None` while the zoom decides.
fn pinned_level(viewport: &DagViewportState, graph: &DagGraphState) -> Option<DagDrawLod> {
    let lod = draw_lod_for_frame(viewport, graph);
    let automatic = DagDrawLod::from_scale_index(dag_lod_index(graph.host_snapshot.camera.zoom));
    (viewport.wheel_zoom_active || lod != automatic).then_some(lod)
}

/// 🌗️ The levels this frame draws with their opacities.
pub(super) fn frame_mix(viewport: &DagViewportState, graph: &DagGraphState) -> Vec<(DagDrawLod, f64)> {
    pinned_level(viewport, graph).map_or_else(|| dag_level_mix(graph.host_snapshot.camera.zoom, viewport.reduced_motion), |level| vec![(level, 1.0)])
}

/// ⚖️ The share of a frame drawn by levels for which `holds`.
pub(super) fn level_share(mix: &[(DagDrawLod, f64)], holds: impl Fn(DagDrawLod) -> bool) -> f64 {
    mix.iter().filter(|(level, _)| holds(*level)).map(|(_, opacity)| opacity).sum::<f64>().min(1.0)
}

/// 🌍️ The world rect a viewport shows, with a margin for what reaches over its rim.
pub(super) fn visible_world_rect(viewport: &DagViewportState, graph: &DagGraphState, width: u32, height: u32) -> [f64; 4] {
    let camera = &graph.host_snapshot.camera;
    let zoom = camera.zoom.max(ui_styling::metrics::camera::ZOOM_MIN);
    let half_w = (f64::from(width.max(viewport.width.min(1))) * 0.5 + 32.0) / zoom;
    let half_h = (f64::from(height.max(1)) * 0.5 + 32.0) / zoom;
    [camera.x - half_w, camera.y - half_h, camera.x + half_w, camera.y + half_h]
}

/// 🏷️ The rows of one node as this frame draws them.
pub(super) fn node_frame_rows(viewport: &DagViewportState, graph: &DagGraphState, paint: &DagPaintState, node: &DagNodeSpec, ghost: bool) -> Vec<DagTextRow> {
    let engine = graph.node_id_for_widget_id_hint(&node.id);
    let status = engine.and_then(|nid| paint.node_eval_status.get(&nid).copied()).unwrap_or(DagNodeEvalStatusKind::Ok);
    let attention = engine.is_some_and(|nid| graph.node_interaction_chrome(nid).2);
    let mut rows = graph.node_rows(node, graph.host_snapshot.camera.zoom, pinned_level(viewport, graph), viewport.reduced_motion, status, ghost, attention);
    for row in &mut rows {
        if row.role == DagRowRole::Port && row.input && !row.text.is_empty() {
            let unresolved = graph.node_id_for_widget_id_hint(&node.id).zip(node.inputs().iter().position(|port| Some(&port.id) == row.port.as_ref())).is_some_and(|key| paint.unresolved_input_ports.contains(&key));
            if unresolved {
                row.tone = semio_os_infinite_board_dag_model::DagRowTone::Error;
            }
        }
    }
    rows
}

impl DagPaintState {
    pub(super) fn paint_preview_image_content(&self, scene: &mut canvas::Scene, center: canvas::Point, width: f64, height: f64, src: &str, fg: canvas::Color, bg: canvas::Color) {
        if !src.is_empty() {
            self.icon_paint_cache.append_icon_at_screen_rect(scene, src, semio_os_infinite_board_engine::IconScreenRect { center, width: width.max(1.0), height: height.max(1.0) }, fg, bg, true);
        }
    }

    pub(super) fn paint_computing_active_border(&self, scene: &mut canvas::Scene, aff: &canvas::Affine, rect: &canvas::Rect, cam_zoom: f64, color: canvas::Color) {
        paint_computing_border_arc(scene, aff, rect, cam_zoom, color, self.computing_active_anim_phase.get(), false);
    }

    pub(super) fn paint_computing_stale_border(&self, scene: &mut canvas::Scene, aff: &canvas::Affine, rect: &canvas::Rect, cam_zoom: f64, color: canvas::Color) {
        paint_computing_border_arc(scene, aff, rect, cam_zoom, color, self.computing_stale_anim_phase.get(), true);
    }
}

pub fn dag_set_canvas_palette(viewport: &mut DagViewportState, paint: &mut DagPaintState, overlay:&BoardPaletteOverlay) {
    viewport.canvas_theme.apply_overlay(overlay);
    paint.icon_paint_cache.clear();
}

/// 🏷️ The label rows of one node that need not be in the graph yet.
pub fn label_overlay_rows_for_node_spec(viewport: &DagViewportState, graph: &DagGraphState, paint: &DagPaintState, node: &DagNodeSpec, ghost: bool) -> Vec<Value> {
    node_frame_rows(viewport, graph, paint, node, ghost).iter().map(dag_text_row_value).collect()
}
