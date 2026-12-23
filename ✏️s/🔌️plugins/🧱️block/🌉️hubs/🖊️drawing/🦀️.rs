//! 🖊️ The block kind's flat presentation and rim ports as a drawing, and back. The drawing places the
//! kind centre in the middle of its canvas; a port mark is named `block.port|<kind>|<id>`.

use crate::{loss, refusal, BlockView, Class, Outline, Planar, Port};
use semio_framework::io_schema::{IoError, IoOutcome};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioPoint3, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};

const OUTLINE_STYLE: &str = "block.outline";
const LABEL_STYLE: &str = "block.label";
const PORT_STYLE: &str = "block.port";

fn point(x: f64, y: f64) -> SemioPoint2 {
    SemioPoint2 { x, y }
}

fn circle(center: (f64, f64), radius: f64) -> Vec<PathSegment> {
    let arc = |x: f64| PathSegment::ArcTo { rx: radius, ry: radius, x_rotation: 0.0, large_arc: false, sweep: true, to: point(x, center.1) };
    vec![PathSegment::MoveTo { to: point(center.0 + radius, center.1) }, arc(center.0 - radius), arc(center.0 + radius), PathSegment::Close]
}

fn rectangle(width: f64, height: f64) -> Vec<PathSegment> {
    let (x, y) = (width / 2.0, height / 2.0);
    vec![PathSegment::MoveTo { to: point(-x, -y) }, PathSegment::LineTo { to: point(x, -y) }, PathSegment::LineTo { to: point(x, y) }, PathSegment::LineTo { to: point(-x, y) }, PathSegment::Close]
}

/// 🎨️ `#rrggbb` or `#rrggbbaa`.
fn color(hex: &str) -> Option<SemioRgba> {
    let digits = hex.strip_prefix('#').filter(|digits| digits.is_ascii() && matches!(digits.len(), 6 | 8))?;
    let channel = |index: usize| digits.get(index * 2..index * 2 + 2).map_or(Some(1.0), |pair| u8::from_str_radix(pair, 16).ok().map(|byte| f32::from(byte) / 255.0));
    Some(SemioRgba { r: channel(0)?, g: channel(1)?, b: channel(2)?, a: channel(3)? })
}

fn hex(color: SemioRgba) -> String {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(color.r), byte(color.g), byte(color.b))
}

/// 🖊️ Outline, label and one round mark per planar port.
pub fn drawing(view: &BlockView) -> IoOutcome<SemioDrawingSnapshot> {
    let mut diagnostics = view.dropped("a drawing", &[Class::Identity, Class::PortKindStyle, Class::Compatibility, Class::Attributes, Class::Authors, Class::Representations]);
    let outline = &view.outline;
    let path = match (outline.width, outline.height, outline.radius) {
        (Some(width), Some(height), _) => Some((rectangle(width, height), width / 2.0, height / 2.0)),
        (_, _, Some(radius)) => Some((circle((0.0, 0.0), radius), radius, radius)),
        _ => None,
    };
    if path.is_none() {
        diagnostics.push(loss("io.block.missing", "the kind has no presentation size, so no outline is drawn"));
    }
    if outline.shape.as_deref().is_some_and(|shape| !matches!(shape, "circle" | "rectangle" | "rect")) {
        diagnostics.push(loss("io.block.dropped", "the outline shape name is drawn as its circle or rectangle extent"));
    }
    if outline.icon_kind.is_some() {
        diagnostics.push(loss("io.block.dropped", "a drawing has no place for the icon kind"));
    }
    let (mut half_width, mut half_height) = path.as_ref().map_or((0.0, 0.0), |(_, x, y)| (*x, *y));
    let fill = outline.color.as_deref().and_then(color);
    if outline.color.is_some() && fill.is_none() {
        diagnostics.push(loss("io.block.dropped", "the presentation color is no hex color and is not painted"));
    }
    let ink = Some(SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 });
    let mut styles = vec![DrawStyle { name: OUTLINE_STYLE.into(), fill, stroke: ink, stroke_width: None, opacity: None, paint: None }];
    let mut nodes: Vec<DrawNode> = path.into_iter().map(|(segments, _, _)| DrawNode::Path { segments, style: Some(OUTLINE_STYLE.into()) }).collect();
    let mut marks = Vec::new();
    for port in &view.ports {
        let Some(planar) = port.planar else {
            diagnostics.push(loss("io.block.dropped", format!("port {} has no planar placement", port.id)));
            continue;
        };
        let center = (planar.distance * planar.angle.cos(), planar.distance * planar.angle.sin());
        let mark = (planar.distance.abs() * 0.05).max(f64::EPSILON);
        half_width = half_width.max(center.0.abs() + mark);
        half_height = half_height.max(center.1.abs() + mark);
        let name = format!("{PORT_STYLE}|{}|{}", port.kind, port.id);
        let painted = view.port_kinds.iter().find(|kind| kind.id == port.kind).and_then(|kind| color(&kind.color));
        styles.push(DrawStyle { name: name.clone(), fill: painted, stroke: ink, stroke_width: None, opacity: None, paint: None });
        marks.push(DrawNode::Path { segments: circle(center, mark), style: Some(name) });
        if port.label.is_some() {
            diagnostics.push(loss("io.block.dropped", format!("the label of port {} is not drawn", port.id)));
        }
    }
    if !view.identity.label.is_empty() {
        styles.push(DrawStyle { name: LABEL_STYLE.into(), fill: ink, stroke: None, stroke_width: None, opacity: None, paint: None });
        nodes.push(DrawNode::Text { value: view.identity.label.clone(), at: point(0.0, 0.0), style: Some(LABEL_STYLE.into()), metadata: None });
    }
    diagnostics.push(loss("io.block.dropped", "a drawing has no place for the kind id and name"));
    let centred = |children: Vec<DrawNode>| DrawNode::Group { transform: SemioTransform { translation: SemioPoint3 { x: half_width, y: half_height, z: 0.0 }, ..SemioTransform::identity() }, children };
    let layer = |id: &str, children: Vec<DrawNode>| DrawLayer { id: id.into(), name: id.into(), visible: true, root: centred(children) };
    let layers = vec![layer("outline", nodes), layer("ports", marks)];
    IoOutcome { value: SemioDrawingSnapshot { canvas: DrawCanvas { width: half_width * 2.0, height: half_height * 2.0, background: None }, styles, layers, ..SemioDrawingSnapshot::default() }, diagnostics }
}

/// 📦️ An axis-aligned extent in drawing coordinates.
#[derive(Clone, Copy)]
struct Extent {
    min: (f64, f64),
    max: (f64, f64),
}

impl Extent {
    fn add(extent: &mut Option<Self>, point: (f64, f64)) {
        let grown = extent.get_or_insert(Self { min: point, max: point });
        grown.min = (grown.min.0.min(point.0), grown.min.1.min(point.1));
        grown.max = (grown.max.0.max(point.0), grown.max.1.max(point.1));
    }
    fn center(self) -> (f64, f64) {
        ((self.min.0 + self.max.0) / 2.0, (self.min.1 + self.max.1) / 2.0)
    }
    fn size(self) -> (f64, f64) {
        (self.max.0 - self.min.0, self.max.1 - self.min.1)
    }
}

/// 🧮️ Translation and scale accumulated down the group tree.
#[derive(Clone, Copy)]
struct Placement {
    scale: (f64, f64),
    offset: (f64, f64),
}

impl Placement {
    fn apply(self, point: &SemioPoint2) -> (f64, f64) {
        (self.offset.0 + self.scale.0 * point.x, self.offset.1 + self.scale.1 * point.y)
    }
    fn then(self, transform: &SemioTransform) -> Self {
        Self { scale: (self.scale.0 * transform.scale.x, self.scale.1 * transform.scale.y), offset: (self.offset.0 + self.scale.0 * transform.translation.x, self.offset.1 + self.scale.1 * transform.translation.y) }
    }
}

fn path_extent(segments: &[PathSegment], placement: Placement) -> (Option<Extent>, bool) {
    let mut extent = None;
    let mut last = (0.0, 0.0);
    let mut round = false;
    for segment in segments {
        let to = match segment {
            PathSegment::MoveTo { to } | PathSegment::LineTo { to } => to,
            PathSegment::CubicTo { c1, c2, to } => {
                Extent::add(&mut extent, placement.apply(c1));
                Extent::add(&mut extent, placement.apply(c2));
                to
            }
            PathSegment::QuadTo { c, to } => {
                Extent::add(&mut extent, placement.apply(c));
                to
            }
            PathSegment::ArcTo { rx, ry, to, .. } => {
                round = true;
                let end = placement.apply(to);
                let middle = ((last.0 + end.0) / 2.0, (last.1 + end.1) / 2.0);
                let reach = ((rx * placement.scale.0).abs(), (ry * placement.scale.1).abs());
                Extent::add(&mut extent, (middle.0 - reach.0, middle.1 - reach.1));
                Extent::add(&mut extent, (middle.0 + reach.0, middle.1 + reach.1));
                to
            }
            PathSegment::Close => continue,
        };
        last = placement.apply(to);
        Extent::add(&mut extent, last);
    }
    (extent, round)
}

#[derive(Default)]
struct Found {
    outline: Option<(Extent, bool, Option<SemioRgba>)>,
    other: Option<Extent>,
    ports: Vec<(String, String, Extent)>,
    label: Option<String>,
    unused: usize,
}

fn walk(node: &DrawNode, placement: Placement, styles: &[DrawStyle], found: &mut Found) {
    match node {
        DrawNode::Group { transform, children } => {
            if transform.rotation.x != 0.0 || transform.rotation.y != 0.0 || transform.rotation.z != 0.0 {
                found.unused += 1;
            }
            children.iter().for_each(|child| walk(child, placement.then(transform), styles, found));
        }
        DrawNode::Path { segments, style } => {
            let (Some(extent), round) = path_extent(segments, placement) else { return };
            let name = style.as_deref().unwrap_or_default();
            if let Some((kind, id)) = name.strip_prefix(PORT_STYLE).and_then(|rest| rest.strip_prefix('|')).and_then(|rest| rest.split_once('|')) {
                found.ports.push((kind.to_string(), id.to_string(), extent));
                return;
            }
            let fill = styles.iter().find(|row| row.name == name).and_then(|row| row.fill);
            if name == OUTLINE_STYLE && found.outline.is_none() {
                found.outline = Some((extent, round, fill));
            } else {
                Extent::add(&mut found.other, extent.min);
                Extent::add(&mut found.other, extent.max);
                found.unused += 1;
            }
        }
        DrawNode::Text { value, style, .. } if style.as_deref() == Some(LABEL_STYLE) && found.label.is_none() => found.label = Some(value.clone()),
        DrawNode::Text { .. } => found.unused += 1,
        DrawNode::Image { at, width, height, .. } => {
            Extent::add(&mut found.other, placement.apply(at));
            Extent::add(&mut found.other, placement.apply(&point(at.x + width, at.y + height)));
            found.unused += 1;
        }
    }
}

/// 🖊️ Reads the kind's outline from a drawing: the path named `block.outline`, else the extent of all
/// its content; ports only from marks that name them.
pub fn from_drawing(drawing: &SemioDrawingSnapshot) -> Result<IoOutcome<BlockView>, IoError> {
    let mut found = Found::default();
    drawing.layers.iter().for_each(|layer| walk(&layer.root, Placement { scale: (1.0, 1.0), offset: (0.0, 0.0) }, &drawing.styles, &mut found));
    let mut diagnostics = vec![loss("io.block.missing", "a drawing names no kind id, compatibility rules, port kinds or representations")];
    let mut view = BlockView::default();
    let whole = (drawing.canvas.width > 0.0 && drawing.canvas.height > 0.0).then_some(Extent { min: (0.0, 0.0), max: (drawing.canvas.width, drawing.canvas.height) });
    let Some(extent) = found.outline.map(|(extent, _, _)| extent).or(found.other).or(whole) else { return Err(refusal("the drawing holds no geometry and no canvas size")) };
    let center = extent.center();
    let (width, height) = extent.size();
    match found.outline {
        Some((_, true, fill)) if (width - height).abs() <= width.abs() * 1e-9 => view.outline = Outline { shape: Some("circle".into()), radius: Some(width / 2.0), color: fill.map(hex), ..Outline::default() },
        outline => view.outline = Outline { shape: Some("rectangle".into()), width: Some(width), height: Some(height), color: outline.and_then(|(_, _, fill)| fill).map(hex), ..Outline::default() },
    }
    if found.outline.is_none() {
        diagnostics.push(loss("io.block.missing", "no path is named block.outline; the outline is the extent of the drawing"));
    }
    if found.unused > 0 {
        diagnostics.push(loss("io.block.dropped", format!("{} drawing elements or rotations have no place in a block presentation", found.unused)));
    }
    view.ports = found
        .ports
        .into_iter()
        .map(|(kind, id, mark)| {
            let (x, y) = mark.center();
            let (dx, dy) = (x - center.0, y - center.1);
            Port { id, kind, label: None, planar: Some(Planar { angle: dy.atan2(dx), distance: dx.hypot(dy) }), spatial: None }
        })
        .collect();
    view.identity.label = found.label.unwrap_or_default();
    Ok(IoOutcome { value: view, diagnostics })
}
