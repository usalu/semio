//! 🖼️ A laid-out graph as a semio drawing, written to svg, pdf and png by the drawing subset's own encoders.

use crate::{attributes_dropped, Exported, GraphError, GraphExchange, GraphFormat, Notice, SemioGraphNode, SemioGraphPortKind, SemioPoint2};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf_reporting;
use semio_s_artifact_stdio_semio_drawing_png_export::{encode_raster_png, DrawingRasterizer};
use semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_drawing_svg_export::encode_svg;
use std::collections::HashMap;

const MARGIN: f64 = 24.0;
const MINIMUM_WIDTH: f64 = 120.0;
const MINIMUM_HEIGHT: f64 = 48.0;
const PORT_PITCH: f64 = 18.0;
const CHARACTER_WIDTH: f64 = 7.0;
const COLUMN_GAP: f64 = 72.0;
const ROW_GAP: f64 = 32.0;

/// 📦️ Where one node is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

fn caption(node: &SemioGraphNode) -> &str {
    if node.label.is_empty() { &node.id.value } else { &node.label }
}

fn size(node: &SemioGraphNode) -> (f64, f64) {
    let inputs = node.ports.iter().filter(|port| port.kind != SemioGraphPortKind::Out).count();
    let rows = inputs.max(node.ports.len() - inputs) as f64;
    let longest = caption(node).chars().count().max(node.kind.chars().count()) as f64;
    let width = if node.width > 0.0 { node.width } else { (longest * CHARACTER_WIDTH + 24.0).max(MINIMUM_WIDTH) };
    let height = if node.height > 0.0 { node.height } else { (40.0 + rows * PORT_PITCH).max(MINIMUM_HEIGHT) };
    (width, height)
}

/// 🪜️ Left-to-right layers for graphs that carry no positions: a node sits one column right of its last predecessor, cycles cut where met.
fn layered(exchange: &GraphExchange, sizes: &[(f64, f64)]) -> Vec<Frame> {
    let index: HashMap<&str, usize> = exchange.graph.nodes.iter().enumerate().map(|(i, node)| (node.id.value.as_str(), i)).collect();
    let mut layer = vec![0usize; sizes.len()];
    let mut incoming = vec![0usize; sizes.len()];
    let edges: Vec<(usize, usize)> = exchange.graph.edges.iter().filter_map(|edge| Some((*index.get(edge.source.value.as_str())?, *index.get(edge.target.value.as_str())?))).filter(|(from, to)| from != to).collect();
    let mut outgoing = vec![Vec::new(); sizes.len()];
    for &(from, to) in &edges {
        incoming[to] += 1;
        outgoing[from].push(to);
    }
    let mut queue: std::collections::VecDeque<usize> = (0..sizes.len()).filter(|&i| incoming[i] == 0).collect();
    let mut placed = vec![false; sizes.len()];
    loop {
        while let Some(node) = queue.pop_front() {
            placed[node] = true;
            for &next in &outgoing[node] {
                if !placed[next] {
                    layer[next] = layer[next].max(layer[node] + 1);
                    incoming[next] = incoming[next].saturating_sub(1);
                    if incoming[next] == 0 {
                        queue.push_back(next);
                    }
                }
            }
        }
        let Some(cycle) = (0..sizes.len()).find(|&i| !placed[i] && incoming[i] > 0) else { break };
        incoming[cycle] = 0;
        queue.push_back(cycle);
    }
    let columns = layer.iter().max().map_or(0, |max| max + 1);
    let mut widths = vec![0.0f64; columns];
    for (i, &(width, _)) in sizes.iter().enumerate() {
        widths[layer[i]] = widths[layer[i]].max(width);
    }
    let mut left = Vec::with_capacity(columns);
    let mut x = 0.0;
    for width in &widths {
        left.push(x);
        x += width + COLUMN_GAP;
    }
    let mut top = vec![0.0f64; columns];
    sizes.iter().enumerate().map(|(i, &(width, height))| {
        let y = top[layer[i]];
        top[layer[i]] += height + ROW_GAP;
        Frame { x: left[layer[i]], y, width, height }
    }).collect()
}

/// 📐️ The frame of every node: the graph's own positions, or layers where no two nodes differ in position.
pub fn layout(exchange: &GraphExchange) -> Vec<Frame> {
    let nodes = &exchange.graph.nodes;
    let sizes: Vec<(f64, f64)> = nodes.iter().map(size).collect();
    if nodes.len() > 1 && nodes.iter().all(|node| node.position == nodes[0].position) {
        return layered(exchange, &sizes);
    }
    nodes.iter().zip(sizes).map(|(node, (width, height))| Frame { x: node.position.x, y: node.position.y, width, height }).collect()
}

fn point(x: f64, y: f64) -> SemioPoint2 {
    SemioPoint2 { x, y }
}

fn color(r: f32, g: f32, b: f32) -> SemioRgba {
    SemioRgba { r, g, b, a: 1.0 }
}

fn style(name: &str, fill: Option<SemioRgba>, stroke: Option<SemioRgba>) -> DrawStyle {
    DrawStyle { name: name.to_string(), fill, stroke, stroke_width: stroke.map(|_| 1.5), ..Default::default() }
}

fn path(style: &str, segments: Vec<PathSegment>) -> DrawNode {
    DrawNode::Path { segments, style: Some(style.to_string()) }
}

fn text(style: &str, value: &str, x: f64, y: f64) -> DrawNode {
    DrawNode::Text { value: value.to_string(), at: point(x, y), style: Some(style.to_string()), metadata: None }
}

fn closed(points: &[(f64, f64)]) -> Vec<PathSegment> {
    let mut segments: Vec<PathSegment> = points.iter().enumerate().map(|(i, &(x, y))| if i == 0 { PathSegment::MoveTo { to: point(x, y) } } else { PathSegment::LineTo { to: point(x, y) } }).collect();
    segments.push(PathSegment::Close);
    segments
}

/// 🔌️ Where an edge meets a node: the named port on its side, else the middle of the side.
fn anchor(node: &SemioGraphNode, frame: Frame, port: Option<&str>, outgoing: bool) -> (f64, f64) {
    let side: Vec<_> = node.ports.iter().filter(|candidate| (candidate.kind == SemioGraphPortKind::Out) == outgoing).collect();
    let x = if outgoing { frame.x + frame.width } else { frame.x };
    match port.and_then(|name| side.iter().position(|candidate| candidate.name == name)) {
        Some(index) => (x, frame.y + frame.height * (index as f64 + 1.0) / (side.len() as f64 + 1.0)),
        None => (x, frame.y + frame.height / 2.0),
    }
}

/// 🖼️ The graph as a drawing: edges under node boxes, each with its caption, kind and ports.
pub fn drawing(exchange: &GraphExchange) -> SemioDrawingSnapshot {
    let frames = layout(exchange);
    let left = frames.iter().map(|frame| frame.x).fold(f64::INFINITY, f64::min);
    let top = frames.iter().map(|frame| frame.y).fold(f64::INFINITY, f64::min);
    let frames: Vec<Frame> = frames.into_iter().map(|frame| Frame { x: frame.x - left + MARGIN, y: frame.y - top + MARGIN, ..frame }).collect();
    let width = frames.iter().map(|frame| frame.x + frame.width).fold(MINIMUM_WIDTH, f64::max) + MARGIN;
    let height = frames.iter().map(|frame| frame.y + frame.height).fold(MINIMUM_HEIGHT, f64::max) + MARGIN;
    let index: HashMap<&str, usize> = exchange.graph.nodes.iter().enumerate().map(|(i, node)| (node.id.value.as_str(), i)).collect();
    let mut children = Vec::new();
    for edge in &exchange.graph.edges {
        let (Some(&from), Some(&to)) = (index.get(edge.source.value.as_str()), index.get(edge.target.value.as_str())) else { continue };
        let (x0, y0) = anchor(&exchange.graph.nodes[from], frames[from], edge.source_port.as_deref(), true);
        let (x1, y1) = anchor(&exchange.graph.nodes[to], frames[to], edge.target_port.as_deref(), false);
        let bend = ((x1 - x0).abs() / 2.0).max(40.0);
        children.push(path("edge", vec![PathSegment::MoveTo { to: point(x0, y0) }, PathSegment::CubicTo { c1: point(x0 + bend, y0), c2: point(x1 - bend, y1), to: point(x1, y1) }]));
        children.push(path("arrow", closed(&[(x1, y1), (x1 - 8.0, y1 - 4.0), (x1 - 8.0, y1 + 4.0)])));
        if !edge.label.is_empty() {
            children.push(text("muted", &edge.label, (x0 + x1) / 2.0, (y0 + y1) / 2.0 - 4.0));
        }
    }
    for (node, frame) in exchange.graph.nodes.iter().zip(&frames) {
        let Frame { x, y, width, height } = *frame;
        children.push(path("node", closed(&[(x, y), (x + width, y), (x + width, y + height), (x, y + height)])));
        children.push(text("label", caption(node), x + 12.0, y + 18.0));
        if !node.kind.is_empty() {
            children.push(text("muted", &node.kind, x + 12.0, y + 34.0));
        }
        for port in &node.ports {
            let outgoing = port.kind == SemioGraphPortKind::Out;
            let (px, py) = anchor(node, *frame, Some(&port.name), outgoing);
            children.push(path("arrow", closed(&[(px - 3.0, py - 3.0), (px + 3.0, py - 3.0), (px + 3.0, py + 3.0), (px - 3.0, py + 3.0)])));
        }
    }
    let ink = color(0.1, 0.1, 0.12);
    let line = color(0.35, 0.37, 0.42);
    SemioDrawingSnapshot {
        canvas: DrawCanvas { width, height, background: Some(color(1.0, 1.0, 1.0)) },
        styles: vec![style("node", Some(color(0.96, 0.97, 0.98)), Some(line)), style("edge", None, Some(line)), style("arrow", Some(line), None), style("label", Some(ink), None), style("muted", Some(line), None)],
        layers: vec![DrawLayer { id: "graph".to_string(), name: "graph".to_string(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } }],
        ..Default::default()
    }
}

pub(crate) fn export(exchange: &GraphExchange, format: GraphFormat) -> Result<Exported, GraphError> {
    let drawing = drawing(exchange);
    let mut notices: Vec<Notice> = Vec::new();
    let mut report = |code: &'static str, detail: String| notices.push(Notice::new(code, format!("drawing: {detail}"), format!("Zeichnung: {detail}")));
    let bytes = match format {
        GraphFormat::Svg => encode_svg(&drawing).map_err(GraphError::new)?,
        GraphFormat::Pdf => {
            let noticed = encode_drawing_pdf_reporting(&drawing, "1.7").map_err(GraphError::new)?;
            for notice in &noticed.notices {
                report("graph.drawing-adjusted", format!("{notice:?}"));
            }
            noticed.value
        }
        _ => {
            let mut rasterizer = DrawingRasterizer::new(&drawing).map_err(|refusal| GraphError::new(format!("{refusal:?}")))?;
            while rasterizer.step().map_err(|refusal| GraphError::new(format!("{refusal:?}")))? {}
            let noticed = rasterizer.finish();
            for notice in &noticed.notices {
                report("graph.drawing-adjusted", format!("{notice:?}"));
            }
            encode_raster_png(noticed.value).map_err(GraphError::new)?
        }
    };
    notices.push(Notice::new("graph.drawing-is-visual", "a drawing shows the graph but cannot be re-imported", "eine Zeichnung zeigt den Graphen, kann aber nicht wieder importiert werden"));
    notices.extend(attributes_dropped(exchange));
    Ok(Exported { bytes, notices })
}
