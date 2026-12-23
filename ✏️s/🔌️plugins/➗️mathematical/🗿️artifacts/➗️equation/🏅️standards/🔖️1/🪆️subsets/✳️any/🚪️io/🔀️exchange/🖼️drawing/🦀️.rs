//! 🖼️ The picture of an equation for svg and png: the expression as one line of text above the graph and the point
//! cloud, drawn as a stdio semio drawing so both raster and vector export come from the stdio codecs.

use crate::exchange::{expression::Term, Loss};
use semio_s_artifact_mathematical_equation_snapshot::standards::v1::subsets::any::schema::snapshot::EquationCarrierSnapshot;
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};

const MARGIN: f64 = 24.0;
const NODE_RADIUS: f64 = 14.0;
const POINT_RADIUS: f64 = 3.0;
const TEXT_SIZE: f64 = 12.0;
const EXPRESSION_HEIGHT: f64 = 32.0;
const MAXIMUM_EXTENT: f64 = 100_000.0;

/// 🔤️ The expression as one line of plain text.
pub fn linear(term: &Term) -> String {
    match term {
        Term::Add(terms) => terms.iter().enumerate().map(|(index, term)| match term.negated_chain() {
            Some(chain) => format!("{}{}", if index == 0 { "−" } else { " − " }, product(&chain)),
            None => format!("{}{}", if index == 0 { "" } else { " + " }, linear(term)),
        }).collect(),
        _ => match term.negated_chain() {
            Some(chain) => format!("−{}", product(&chain)),
            None => match term {
                Term::Integer(value) => value.clone(),
                Term::Rational(numer, denom) => format!("{numer}/{denom}"),
                Term::Symbol(name) => name.clone(),
                Term::Mul(factors) => product(factors),
                Term::Pow(base, exponent) => format!("{}^{}", operand(base), operand(exponent)),
                Term::Add(_) => String::new(),
            },
        },
    }
}

fn operand(term: &Term) -> String {
    let grouped = matches!(term, Term::Add(_) | Term::Mul(_) | Term::Pow(..) | Term::Rational(..)) || term.is_negative_number();
    if grouped {
        format!("({})", linear(term))
    } else {
        linear(term)
    }
}

fn product(factors: &[Term]) -> String {
    factors.iter().map(|factor| if matches!(factor, Term::Add(_) | Term::Mul(_)) || factor.is_negative_number() { format!("({})", linear(factor)) } else { linear(factor) }).collect::<Vec<_>>().join("·")
}

fn point(x: f64, y: f64) -> SemioPoint2 {
    SemioPoint2 { x, y }
}

fn circle(center: SemioPoint2, radius: f64, style: &str) -> DrawNode {
    let arc = |x: f64| PathSegment::ArcTo { rx: radius, ry: radius, x_rotation: 0.0, large_arc: false, sweep: true, to: point(x, center.y) };
    DrawNode::Path { segments: vec![PathSegment::MoveTo { to: point(center.x - radius, center.y) }, arc(center.x + radius), arc(center.x - radius), PathSegment::Close], style: Some(style.into()) }
}

fn text(value: impl Into<String>, at: SemioPoint2) -> DrawNode {
    DrawNode::Text { value: value.into(), at, style: Some("text".into()), metadata: None }
}

fn styles() -> Vec<DrawStyle> {
    let black = SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    let white = SemioRgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
    let style = |name: &str, fill: Option<SemioRgba>, stroke: Option<SemioRgba>| DrawStyle { name: name.into(), fill, stroke, stroke_width: stroke.map(|_| 1.5), ..DrawStyle::default() };
    vec![style("text", Some(black), None), style("node", Some(white), Some(black)), style("edge", None, Some(black)), style("arrow", Some(black), None), style("point", Some(black), None)]
}

/// 🎨️ The drawing of `carrier`, and what the picture cannot hold of it.
pub fn drawing(carrier: &EquationCarrierSnapshot) -> (SemioDrawingSnapshot, Vec<Loss>) {
    let mut losses = vec![Loss::picture_only()];
    let expression = match Term::from_node(&carrier.equation.expr) {
        Ok(term) => linear(&term),
        Err(error) => {
            losses.push(Loss::expression_omitted(&error));
            String::new()
        }
    };
    let placed = |x: f64, y: f64| x.is_finite() && y.is_finite() && x.abs() <= MAXIMUM_EXTENT && y.abs() <= MAXIMUM_EXTENT;
    let graph = &carrier.graph;
    let nodes: Vec<_> = graph.nodes.iter().filter(|node| placed(node.x, node.y)).collect();
    let points: Vec<_> = carrier.geometry.points.iter().filter(|point| placed(point.x, point.y)).collect();
    let unplaced = graph.nodes.len() - nodes.len() + carrier.geometry.points.len() - points.len();
    if unplaced > 0 {
        losses.push(Loss::unplaced(unplaced));
    }
    let bounds = |values: &mut dyn Iterator<Item = (f64, f64)>| values.fold(None, |bounds: Option<[f64; 4]>, (x, y)| Some(bounds.map_or([x, y, x, y], |[left, top, right, bottom]| [left.min(x), top.min(y), right.max(x), bottom.max(y)])));
    let graph_bounds = bounds(&mut nodes.iter().map(|node| (node.x, node.y))).unwrap_or_default();
    let point_bounds = bounds(&mut points.iter().map(|point| (point.x, point.y))).unwrap_or_default();
    let top = MARGIN + EXPRESSION_HEIGHT + NODE_RADIUS;
    let graph_at = |x: f64, y: f64| point(MARGIN + NODE_RADIUS + x - graph_bounds[0], top + y - graph_bounds[1]);
    let graph_width = if nodes.is_empty() { 0.0 } else { graph_bounds[2] - graph_bounds[0] + 2.0 * NODE_RADIUS + MARGIN };
    let cloud_at = |x: f64, y: f64| point(MARGIN + graph_width + x - point_bounds[0], top + y - point_bounds[1]);
    let width = (MARGIN + graph_width + (point_bounds[2] - point_bounds[0]) + MARGIN).max(2.0 * MARGIN + expression.chars().count() as f64 * TEXT_SIZE * 0.7);
    let height = top + (graph_bounds[3] - graph_bounds[1]).max(point_bounds[3] - point_bounds[1]) + NODE_RADIUS + MARGIN;
    let mut children = vec![text(expression, point(MARGIN, MARGIN + TEXT_SIZE))];
    for edge in &graph.edges {
        let end = |id: &str| nodes.iter().find(|node| node.id == id).map(|node| graph_at(node.x, node.y));
        let (Some(source), Some(target)) = (end(&edge.source), end(&edge.target)) else {
            losses.push(Loss::dangling_edge(&edge.id));
            continue;
        };
        let (dx, dy) = (target.x - source.x, target.y - source.y);
        let length = (dx * dx + dy * dy).sqrt();
        if length <= 2.0 * NODE_RADIUS {
            continue;
        }
        let (ux, uy) = (dx / length, dy / length);
        let tip = point(target.x - ux * NODE_RADIUS, target.y - uy * NODE_RADIUS);
        let from = point(source.x + ux * NODE_RADIUS, source.y + uy * NODE_RADIUS);
        children.push(DrawNode::Path { segments: vec![PathSegment::MoveTo { to: from }, PathSegment::LineTo { to: tip }], style: Some("edge".into()) });
        if graph.directed {
            let wing = |side: f64| point(tip.x - ux * 8.0 - uy * 4.0 * side, tip.y - uy * 8.0 + ux * 4.0 * side);
            children.push(DrawNode::Path { segments: vec![PathSegment::MoveTo { to: tip }, PathSegment::LineTo { to: wing(1.0) }, PathSegment::LineTo { to: wing(-1.0) }, PathSegment::Close], style: Some("arrow".into()) });
        }
    }
    for node in &nodes {
        let center = graph_at(node.x, node.y);
        children.push(circle(center, NODE_RADIUS, "node"));
        children.push(text(node.label.clone(), point(center.x - node.label.chars().count() as f64 * TEXT_SIZE * 0.3, center.y + TEXT_SIZE * 0.35)));
    }
    children.extend(points.iter().map(|entry| circle(cloud_at(entry.x, entry.y), POINT_RADIUS, "point")));
    let root = DrawNode::Group { transform: SemioTransform::identity(), children };
    let canvas = DrawCanvas { width: width.ceil(), height: height.ceil(), background: Some(SemioRgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }) };
    (SemioDrawingSnapshot { canvas, styles: styles(), layers: vec![DrawLayer { id: "equation".into(), name: "Equation".into(), visible: true, root }], ..SemioDrawingSnapshot::default() }, losses)
}
