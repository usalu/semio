//! 🏷️ Mark paint of the DAG host: outlines, line patterns, corner glyphs and hover text of the marked elements. Every
//! mark is drawn outside the selection ring and over the interaction colour of a wire, so selection and hover stay visible. See [`super`].

use super::*;

const NODE_GAP_PX: f64 = 7.0;
const DOUBLE_GAP_PX: f64 = 4.0;
const GLYPH_RADIUS_PX: f64 = 7.0;
const GLYPH_STROKE_PX: f64 = 1.75;
const PORT_GAP_PX: f64 = 4.0;
const UNDERLAY_PX: f64 = 5.0;
const MUTED_VEIL_ALPHA: u8 = 150;
const TIP_PAD_PX: f64 = 4.0;
const TIP_LIFT_PX: f64 = 18.0;

struct MarkCanvas<'a> {
    scene: &'a mut Scene,
    aff: &'a Affine,
    zoom: f64,
    ground: semio_framework_canvas::Color,
}

impl MarkCanvas<'_> {
    fn world(&self, screen_px: f64) -> f64 {
        screen_px / self.zoom.max(0.05)
    }

    fn pen(&self, style: &DagMarkStyle) -> Stroke {
        let mut stroke = Stroke::new(self.world(style.width));
        if !style.dash.is_empty() {
            stroke.set_dash_pattern(style.dash.iter().map(|part| self.world(*part)).collect::<Vec<_>>());
        }
        stroke
    }

    fn outline(&mut self, style: &DagMarkStyle, rect: Rect, gap_px: f64) {
        for extra in if style.double { &[0.0, DOUBLE_GAP_PX][..] } else { &[0.0][..] } {
            let gap = self.world(gap_px + extra);
            self.scene.stroke(&self.pen(style), *self.aff, style.color, None, &Rect::new(rect.x0() - gap, rect.y0() - gap, rect.x1() + gap, rect.y1() + gap));
        }
    }

    fn ring(&mut self, style: &DagMarkStyle, center: Point, radius: f64) {
        for extra in if style.double { &[0.0, DOUBLE_GAP_PX][..] } else { &[0.0][..] } {
            let circle = Circle::new(center, radius + self.world(*extra));
            self.scene.stroke(&self.pen(style), *self.aff, style.color, None, &circle);
        }
    }

    /// 🔣️ A badge holding the tone's glyph.
    fn glyph(&mut self, style: &DagMarkStyle, center: Point) {
        let radius = self.world(GLYPH_RADIUS_PX);
        let badge = Circle::new(center, radius);
        self.scene.fill(FillRule::NonZero, *self.aff, self.ground, None, &badge);
        let pen = Stroke::new(self.world(GLYPH_STROKE_PX));
        self.scene.stroke(&pen, *self.aff, style.color, None, &badge);
        let arm = radius * 0.55;
        let mut path = semio_framework_canvas::BezPath::new();
        let mut line = |from: (f64, f64), to: (f64, f64)| {
            path.move_to(semio_framework_canvas::Point::new(center.x + from.0, center.y + from.1));
            path.line_to(semio_framework_canvas::Point::new(center.x + to.0, center.y + to.1));
        };
        match style.glyph {
            DagMarkGlyph::Plus => {
                line((-arm, 0.0), (arm, 0.0));
                line((0.0, -arm), (0.0, arm));
            }
            DagMarkGlyph::Minus => line((-arm, 0.0), (arm, 0.0)),
            DagMarkGlyph::Equals => {
                line((-arm, -arm * 0.45), (arm, -arm * 0.45));
                line((-arm, arm * 0.45), (arm, arm * 0.45));
            }
            DagMarkGlyph::Cross => {
                line((-arm, -arm), (arm, arm));
                line((-arm, arm), (arm, -arm));
            }
            DagMarkGlyph::Dot => self.scene.fill(FillRule::NonZero, *self.aff, style.color, None, &Circle::new(center, radius * 0.45)),
            DagMarkGlyph::Target => {
                self.scene.stroke(&pen, *self.aff, style.color, None, &Circle::new(center, radius * 0.55));
                self.scene.fill(FillRule::NonZero, *self.aff, style.color, None, &Circle::new(center, radius * 0.2));
            }
            DagMarkGlyph::Ring => self.scene.stroke(&pen, *self.aff, style.color, None, &Circle::new(center, radius * 0.45)),
        }
        self.scene.stroke(&pen, *self.aff, style.color, None, &path);
    }
}

/// 🎯️ The middle of a routed wire: of its only curve, else of its middle segment.
fn wire_middle(path: &semio_framework_canvas::BezPath) -> Option<Point> {
    let mut from = None;
    let mut segments = Vec::new();
    for element in path.elements() {
        match element {
            semio_framework_canvas::PathEl::MoveTo(point) => from = Some((point.x, point.y)),
            semio_framework_canvas::PathEl::LineTo(end) => {
                let start = from.replace((end.x, end.y))?;
                segments.push(((start.0 + end.x) * 0.5, (start.1 + end.y) * 0.5));
            }
            semio_framework_canvas::PathEl::QuadTo(control, end) => {
                let start = from.replace((end.x, end.y))?;
                segments.push(((start.0 + 2.0 * control.x + end.x) * 0.25, (start.1 + 2.0 * control.y + end.y) * 0.25));
            }
            semio_framework_canvas::PathEl::CurveTo(first, second, end) => {
                let start = from.replace((end.x, end.y))?;
                segments.push(((start.0 + 3.0 * first.x + 3.0 * second.x + end.x) * 0.125, (start.1 + 3.0 * first.y + 3.0 * second.y + end.y) * 0.125));
            }
            semio_framework_canvas::PathEl::ClosePath => {}
        }
    }
    segments.get(segments.len() / 2).map(|&(x, y)| Point { x, y })
}

/// 💬️ The hover text of the marked element under the pointer and the world point it is written above.
pub(super) struct DagMarkTip {
    pub(super) target: String,
    pub(super) tone: DagMarkTone,
    pub(super) text: String,
    pub(super) x: f64,
    pub(super) y: f64,
}

impl DagHost {
    /// 🎨️ Replaces the marks this host paints.
    pub fn set_marks(&mut self, marks: DagMarks) {
        self.paint.marks = marks;
    }

    fn wire_path(&self, eid: graph::EdgeId) -> Option<semio_framework_canvas::BezPath> {
        match self.graph.edge_route_style.get(&eid).copied().unwrap_or_default() {
            EdgeRouteStyle::Bezier => self.graph.engine.edge_curve(eid).map(|curve| {
                let mut path = semio_framework_canvas::BezPath::new();
                path.move_to(curve.p0);
                path.curve_to(curve.p1, curve.p2, curve.p3);
                path
            }),
            EdgeRouteStyle::SharpSz => self.graph.edge_sharp_path(eid),
        }
    }

    fn port_center(&self, hid: HandleId) -> Option<Point> {
        let handle = self.graph.engine.handles.get(&hid)?;
        let node = self.graph.engine.nodes.get(&handle.node_id)?;
        Some(handle_position(node, handle))
    }

    pub(super) fn mark_tip(&self) -> Option<DagMarkTip> {
        let marks = &self.paint.marks;
        if marks.is_empty() {
            return None;
        }
        let tip = |target: &str, x: f64, y: f64| marks.get(target).and_then(|mark| mark.label.as_ref().map(|text| DagMarkTip { target: target.to_string(), tone: mark.tone, text: text.clone(), x, y }));
        if let Some(hid) = self.graph.engine.hover {
            if let (Some(key), Some(center)) = (self.graph.handle_key_map.get(&hid), self.port_center(hid)) {
                if let Some(found) = tip(key, center.x, center.y) {
                    return Some(found);
                }
            }
            if let Some(middle) = self.wire_path(hid).as_ref().and_then(wire_middle) {
                if let Some(found) = self.graph.edge_id_map.get(&hid).and_then(|id| tip(id, middle.x, middle.y)) {
                    return Some(found);
                }
            }
        }
        let hovered = semio_os_infinite_board_dag_graph::hovered_node_id(&self.viewport, &self.graph)?;
        let node = self.graph.host_snapshot.nodes.iter().find(|node| node.id == hovered)?;
        tip(&node.id, node.x, node.y - node.height * 0.5)
    }

    /// 💬️ The hover text as one label row, so every presentation writes it with the shared face.
    pub(super) fn mark_tip_row(&self) -> Option<DagTextRow> {
        let tip = self.mark_tip()?;
        let zoom = self.graph.host_snapshot.camera.zoom;
        let px = semio_os_infinite_board_dag_model::dag_secondary_px(zoom);
        Some(DagTextRow {
            key: format!("mark:{}", tip.target),
            node: tip.target,
            role: DagRowRole::Summary,
            width: semio_framework_canvas::text::label_table_width(&tip.text, px),
            height: px * 1.4,
            text: tip.text,
            x: tip.x,
            y: tip.y - TIP_LIFT_PX / zoom.max(0.05),
            px,
            align: DagRowAlign::Center,
            tone: DagRowTone::Primary,
            opacity: 1.0,
            level: draw_lod_for_frame(&self.viewport, &self.graph),
            port: None,
            input: false,
            control: None,
            value: String::new(),
            detail: String::new(),
            ghost: false,
        })
    }

    /// 🎨️ Paints every mark over the graph: wires first, then nodes, then ports, then the hover text's ground.
    pub(super) fn paint_marks(&self, scene: &mut Scene, aff: &Affine, rect: [f64; 4]) {
        if self.paint.marks.is_empty() {
            return;
        }
        let theme = &self.viewport.canvas_theme;
        let ground = theme.raster_clear;
        let zoom = self.graph.host_snapshot.camera.zoom;
        let mut canvas = MarkCanvas { scene, aff, zoom, ground };
        let mut edges = Vec::new();
        self.graph.visible_edges(rect, &mut edges);
        for index in edges {
            let Some(eid) = self.graph.edge_engine_ids.get(index).copied().flatten() else { continue };
            let Some(mark) = self.graph.edge_id_map.get(&eid).and_then(|id| self.paint.marks.get(id)) else { continue };
            let Some(path) = self.wire_path(eid) else { continue };
            let style = mark.tone.style(ground);
            let (selected, highlighted, hovered) = self.graph.edge_interaction_chrome(eid);
            if selected || highlighted || hovered {
                let under = dag_edge_body_stroke(theme, false, selected, highlighted, hovered);
                canvas.scene.stroke(&Stroke::new(canvas.world(style.width + UNDERLAY_PX)), *aff, under, None, &path);
            } else {
                canvas.scene.stroke(&Stroke::new(canvas.world(style.width + 1.0)), *aff, if mark.tone == DagMarkTone::Muted { canvas_color_with_alpha(ground, MUTED_VEIL_ALPHA) } else { ground }, None, &path);
            }
            canvas.scene.stroke(&canvas.pen(&style), *aff, style.color, None, &path);
            if let Some(middle) = wire_middle(&path) {
                canvas.glyph(&style, middle);
            }
        }
        let mut visible = Vec::new();
        self.graph.visible_nodes(rect, &mut visible);
        for &index in &visible {
            let node = &self.graph.host_snapshot.nodes[index];
            let Some(mark) = self.paint.marks.get(&node.id) else { continue };
            let style = mark.tone.style(ground);
            let bounds = Rect::new(node.x - node.width * 0.5, node.y - node.height * 0.5, node.x + node.width * 0.5, node.y + node.height * 0.5);
            let engaged = self.graph.engine_node_id_for_index(index).is_some_and(|id| {
                let (selected, highlighted, hovered) = self.graph.node_interaction_chrome(id);
                selected || highlighted || hovered
            });
            if mark.tone == DagMarkTone::Muted && !engaged {
                canvas.scene.fill(FillRule::NonZero, *aff, canvas_color_with_alpha(ground, MUTED_VEIL_ALPHA), None, &bounds);
            }
            canvas.outline(&style, bounds, NODE_GAP_PX);
            let gap = canvas.world(NODE_GAP_PX);
            canvas.glyph(&style, Point { x: bounds.x1() + gap, y: bounds.y0() - gap });
        }
        for &index in &visible {
            for &hid in self.graph.node_handles(index) {
                if self.graph.handle_port_visible.get(&hid) == Some(&false) {
                    continue;
                }
                let Some(mark) = self.graph.handle_key_map.get(&hid).and_then(|key| self.paint.marks.get(key)) else { continue };
                let Some(center) = self.port_center(hid) else { continue };
                let style = mark.tone.style(ground);
                let radius = DAG_HANDLE_WORLD_RADIUS + canvas.world(PORT_GAP_PX);
                canvas.ring(&style, center, radius);
                let outward = if center.x < self.graph.host_snapshot.nodes[index].x { -1.0 } else { 1.0 };
                canvas.glyph(&style, Point { x: center.x + outward * (radius + canvas.world(GLYPH_RADIUS_PX)), y: center.y - radius });
            }
        }
        if let Some(row) = self.mark_tip_row() {
            let (half_width, half_height) = (canvas.world(row.width * 0.5 + TIP_PAD_PX), canvas.world(row.height * 0.5 + TIP_PAD_PX * 0.5));
            let chip = Rect::new(row.x - half_width, row.y - half_height, row.x + half_width, row.y + half_height);
            canvas.scene.fill(FillRule::NonZero, *aff, theme.node_fill, None, &chip);
            if let Some(tip) = self.mark_tip() {
                canvas.scene.stroke(&Stroke::new(canvas.world(1.0)), *aff, tip.tone.style(ground).color, None, &chip);
            }
        }
    }
}
