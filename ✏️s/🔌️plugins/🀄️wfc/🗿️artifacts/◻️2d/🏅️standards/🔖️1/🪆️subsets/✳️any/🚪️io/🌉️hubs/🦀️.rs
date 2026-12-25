//! 🌉️ `s.wfc.wfc2d` <-> `s.stdio.semio@v1/drawing` and the text carrier. A slot is one drawing layer: id = slot id,
//! name = pinned tile id, outline styled `wfc.slot`, tile vectors in slot units. Both sides are y-down with equal units;
//! tile space 0..1 is stretched over the slot and a tile stroke width scales with the slot's shorter side.

use crate::{Wfc2dSnapshot};
use crate::standards::v1::subsets::any::io::exchange::{refusal, refusal_data};
use semio_framework_diagnostic::notice::Notice;
use crate::standards::v1::subsets::any::io::binary::snapshot::tile_media_png_data_url;
use crate::standards::v1::subsets::any::schema::snapshot::{Wfc2dColor, Wfc2dPathSegment, Wfc2dSegmentCubic, Wfc2dSegmentQuad, Wfc2dSegmentTo, Wfc2dSlot, Wfc2dTile, Wfc2dTileMedia, Wfc2dVectorMedia, Wfc2dVectorPath};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult, CARRIER_TEXT};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{deserialize_dsl_txt, serialize_dsl_txt, ArchiveChildren, Deserializer, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioPoint3, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};

pub const WFC_2D_HUB_DIALECT: Dialect = Dialect { artifact_kind: "s.wfc.wfc2d", standard: StandardId("1"), subset: SubsetId("*") };
pub const DRAWING_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };
/// 🏷️ Style name of a slot's outline.
pub const SLOT_STYLE: &str = "wfc.slot";

fn refused(code: &str, params: &[(&str, String)]) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, refusal_data(&refusal(code, params))))
}

/// 📉️ What a drawing hop drops, by code, in each language.
pub const LOSSES: [(&str, &str, &str); 12] = [
    ("wfc.2d.drawing.problem", "Slot edges, rules, tile weights and labels, seed and solver are not part of a drawing", "Slotkanten, Regeln, Kachelgewichte und -namen, Startwert und Löser sind nicht Teil einer Zeichnung"),
    ("wfc.2d.drawing.bitmap", "A malformed bitmap tile is not drawn", "Eine fehlerhafte Bitmap-Kachel wird nicht gezeichnet"),
    ("wfc.2d.drawing.child", "Linked image tiles are not embedded", "Verknüpfte Bildkacheln werden nicht eingebettet"),
    ("wfc.2d.drawing.restrictions", "Slot restrictions are dropped", "Sloteinschränkungen entfallen"),
    ("wfc.2d.drawing.unplaced", "Tiles no slot pins are not drawn", "Von keinem Slot festgelegte Kacheln werden nicht gezeichnet"),
    ("wfc.2d.drawing.arc", "Paths with elliptical arcs are dropped", "Pfade mit Ellipsenbögen entfallen"),
    ("wfc.2d.drawing.text", "Text is dropped", "Text entfällt"),
    ("wfc.2d.drawing.image", "Placed images are dropped", "Platzierte Bilder entfallen"),
    ("wfc.2d.drawing.defaults", "A drawing states no slot edges, rules, weights, seed or solver; none are invented", "Eine Zeichnung nennt weder Slotkanten noch Regeln, Gewichte, Startwert oder Löser; es werden keine erfunden"),
    ("wfc.2d.drawing.hidden", "Hidden layers are dropped", "Ausgeblendete Ebenen entfallen"),
    ("wfc.2d.drawing.blank", "Layers without paths become no slot", "Ebenen ohne Pfade werden kein Slot"),
    ("wfc.2d.drawing.paint", "Gradients, dashes, caps and layer opacity are dropped", "Verläufe, Strichelung, Linienenden und Deckkraft entfallen"),
];

fn lost(diagnostics: &mut Vec<Diagnostic>, code: &'static str) {
    if diagnostics.iter().any(|diagnostic| diagnostic.code.0 == code) {
        return;
    }
    let (_, en, de) = LOSSES.iter().find(|row| row.0 == code).copied().unwrap_or(("", code, code));
    let mut diagnostic = Diagnostic::error(code, TextSpan::at(1, 1), refusal_data(&Notice::new(code, &[], en, de)));
    diagnostic.severity = Severity::Warning;
    diagnostics.push(diagnostic);
}

fn unit_color(color: Wfc2dColor) -> SemioRgba {
    let channel = |value: u32| value.min(255) as f32 / 255.0;
    SemioRgba { r: channel(color.r), g: channel(color.g), b: channel(color.b), a: channel(color.a) }
}

fn byte_color(color: SemioRgba) -> Wfc2dColor {
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;
    Wfc2dColor { r: channel(color.r), g: channel(color.g), b: channel(color.b), a: channel(color.a) }
}

fn outline(width: f64, height: f64) -> Vec<PathSegment> {
    let at = |x, y| SemioPoint2 { x, y };
    vec![PathSegment::MoveTo { to: at(0.0, 0.0) }, PathSegment::LineTo { to: at(width, 0.0) }, PathSegment::LineTo { to: at(width, height) }, PathSegment::LineTo { to: at(0.0, height) }, PathSegment::Close]
}

fn style_name(styles: &mut Vec<DrawStyle>, fill: Option<SemioRgba>, stroke: Option<SemioRgba>, stroke_width: Option<f64>) -> String {
    if let Some(style) = styles.iter().find(|style| style.name != SLOT_STYLE && style.fill == fill && style.stroke == stroke && style.stroke_width == stroke_width) {
        return style.name.clone();
    }
    let name = format!("wfc.style-{}", styles.len());
    styles.push(DrawStyle { name: name.clone(), fill, stroke, stroke_width, opacity: None, paint: None });
    name
}

fn scaled(segment: &Wfc2dPathSegment, width: f64, height: f64) -> PathSegment {
    let at = |point: [f64; 2]| SemioPoint2 { x: point[0] * width, y: point[1] * height };
    match *segment {
        Wfc2dPathSegment::Move(Wfc2dSegmentTo { to }) => PathSegment::MoveTo { to: at(to) },
        Wfc2dPathSegment::Line(Wfc2dSegmentTo { to }) => PathSegment::LineTo { to: at(to) },
        Wfc2dPathSegment::Quad(Wfc2dSegmentQuad { ctrl, to }) => PathSegment::QuadTo { c: at(ctrl), to: at(to) },
        Wfc2dPathSegment::Cubic(Wfc2dSegmentCubic { ctrl1, ctrl2, to }) => PathSegment::CubicTo { c1: at(ctrl1), c2: at(ctrl2), to: at(to) },
        Wfc2dPathSegment::Close => PathSegment::Close,
    }
}

/// 🖊️ Draws every slot, with the media of its pinned tile.
pub fn drawing_of(from: &Wfc2dSnapshot) -> IoOutcome<SemioDrawingSnapshot> {
    let mut diagnostics = Vec::new();
    lost(&mut diagnostics, "wfc.2d.drawing.problem");
    let mut styles = vec![DrawStyle { name: SLOT_STYLE.into(), fill: None, stroke: Some(SemioRgba { r: 0.5, g: 0.5, b: 0.5, a: 1.0 }), stroke_width: None, opacity: None, paint: None }];
    let mut layers = Vec::new();
    let mut extent = [0.0f64; 2];
    for slot in &from.slots {
        let (width, height) = (slot.width, slot.height);
        extent = [extent[0].max(slot.x + width), extent[1].max(slot.y + height)];
        let mut children = vec![DrawNode::Path { segments: outline(width, height), style: Some(SLOT_STYLE.into()) }];
        let tile = slot.pinned_tile_id.as_ref().and_then(|id| from.tiles.iter().find(|tile| &tile.id == id));
        match tile.map(|tile| &tile.media) {
            Some(Wfc2dTileMedia::Vector(Wfc2dVectorMedia { paths })) => {
                for path in paths {
                    let stroke_width = path.stroke.map(|_| path.stroke_width * width.min(height));
                    let style = style_name(&mut styles, path.fill.map(unit_color), path.stroke.map(unit_color), stroke_width);
                    children.push(DrawNode::Path { segments: path.segments.iter().map(|segment| scaled(segment, width, height)).collect(), style: Some(style) });
                }
            }
            Some(media @ Wfc2dTileMedia::Bitmap(_)) => match tile_media_png_data_url(media).and_then(|url| url.split_once(',').and_then(|(_, data)| base64_codec::base64_standard_decode(data).ok())) {
                Some(bytes) => children.push(DrawNode::Image { at: SemioPoint2 { x: 0.0, y: 0.0 }, width, height, mime: "image/png".into(), bytes }),
                None => lost(&mut diagnostics, "wfc.2d.drawing.bitmap"),
            },
            Some(Wfc2dTileMedia::Image(_)) => lost(&mut diagnostics, "wfc.2d.drawing.child"),
            Some(Wfc2dTileMedia::Empty) | None => {}
        }
        if !slot.allowed_tile_ids.is_empty() {
            lost(&mut diagnostics, "wfc.2d.drawing.restrictions");
        }
        let translation = SemioPoint3 { x: slot.x, y: slot.y, z: 0.0 };
        layers.push(DrawLayer { id: slot.id.clone(), name: slot.pinned_tile_id.clone().unwrap_or_default(), visible: true, root: DrawNode::Group { transform: SemioTransform { translation, ..SemioTransform::identity() }, children } });
    }
    if from.tiles.iter().any(|tile| !from.slots.iter().any(|slot| slot.pinned_tile_id.as_ref() == Some(&tile.id))) {
        lost(&mut diagnostics, "wfc.2d.drawing.unplaced");
    }
    IoOutcome { value: SemioDrawingSnapshot { canvas: DrawCanvas { width: extent[0], height: extent[1], background: None }, styles, layers, ..Default::default() }, diagnostics }
}

/// 📐️ `[a, b, c, d, e, f]`: `(x, y) -> (a x + c y + e, b x + d y + f)`.
type Affine = [f64; 6];

fn apply(m: &Affine, p: SemioPoint2) -> SemioPoint2 {
    SemioPoint2 { x: m[0] * p.x + m[2] * p.y + m[4], y: m[1] * p.x + m[3] * p.y + m[5] }
}

fn compose(outer: &Affine, t: &SemioTransform) -> Affine {
    let (sin, cos) = (2.0 * t.rotation.z.atan2(t.rotation.w)).sin_cos();
    let inner = [cos * t.scale.x, sin * t.scale.x, -sin * t.scale.y, cos * t.scale.y, t.translation.x, t.translation.y];
    let origin = apply(outer, SemioPoint2 { x: inner[4], y: inner[5] });
    [outer[0] * inner[0] + outer[2] * inner[1], outer[1] * inner[0] + outer[3] * inner[1], outer[0] * inner[2] + outer[2] * inner[3], outer[1] * inner[2] + outer[3] * inner[3], origin.x, origin.y]
}

struct Shape {
    segments: Vec<PathSegment>,
    style: Option<String>,
}

fn collect(node: &DrawNode, m: &Affine, shapes: &mut Vec<Shape>, diagnostics: &mut Vec<Diagnostic>) {
    match node {
        DrawNode::Group { transform, children } => {
            let m = compose(m, transform);
            children.iter().for_each(|child| collect(child, &m, shapes, diagnostics));
        }
        DrawNode::Path { segments, style } => {
            if segments.iter().any(|segment| matches!(segment, PathSegment::ArcTo { .. })) {
                return lost(diagnostics, "wfc.2d.drawing.arc");
            }
            let segments = segments
                .iter()
                .map(|segment| match *segment {
                    PathSegment::MoveTo { to } => PathSegment::MoveTo { to: apply(m, to) },
                    PathSegment::LineTo { to } => PathSegment::LineTo { to: apply(m, to) },
                    PathSegment::QuadTo { c, to } => PathSegment::QuadTo { c: apply(m, c), to: apply(m, to) },
                    PathSegment::CubicTo { c1, c2, to } => PathSegment::CubicTo { c1: apply(m, c1), c2: apply(m, c2), to: apply(m, to) },
                    ref other => other.clone(),
                })
                .collect();
            shapes.push(Shape { segments, style: style.clone() });
        }
        DrawNode::Text { .. } => lost(diagnostics, "wfc.2d.drawing.text"),
        DrawNode::Image { .. } => lost(diagnostics, "wfc.2d.drawing.image"),
    }
}

fn points(segment: &PathSegment) -> Vec<SemioPoint2> {
    match *segment {
        PathSegment::MoveTo { to } | PathSegment::LineTo { to } | PathSegment::ArcTo { to, .. } => vec![to],
        PathSegment::QuadTo { c, to } => vec![c, to],
        PathSegment::CubicTo { c1, c2, to } => vec![c1, c2, to],
        PathSegment::Close => Vec::new(),
    }
}

fn bounds<'a>(shapes: impl Iterator<Item = &'a Shape>) -> Option<[f64; 4]> {
    shapes.flat_map(|shape| shape.segments.iter().flat_map(points)).fold(None, |held, p| {
        let [x0, y0, x1, y1] = held.unwrap_or([p.x, p.y, p.x, p.y]);
        Some([x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y)])
    })
}

fn unscaled(segment: &PathSegment, origin: [f64; 2], size: [f64; 2]) -> Wfc2dPathSegment {
    let at = |p: SemioPoint2| [(p.x - origin[0]) / size[0], (p.y - origin[1]) / size[1]];
    match *segment {
        PathSegment::MoveTo { to } => Wfc2dPathSegment::Move(Wfc2dSegmentTo { to: at(to) }),
        PathSegment::LineTo { to } | PathSegment::ArcTo { to, .. } => Wfc2dPathSegment::Line(Wfc2dSegmentTo { to: at(to) }),
        PathSegment::QuadTo { c, to } => Wfc2dPathSegment::Quad(Wfc2dSegmentQuad { ctrl: at(c), to: at(to) }),
        PathSegment::CubicTo { c1, c2, to } => Wfc2dPathSegment::Cubic(Wfc2dSegmentCubic { ctrl1: at(c1), ctrl2: at(c2), to: at(to) }),
        PathSegment::Close => Wfc2dPathSegment::Close,
    }
}

/// 🧩️ Each visible layer becomes a slot over its bounds, pinned to a tile holding its paths. No edges or rules are made.
pub fn slots_of(drawing: &SemioDrawingSnapshot) -> Result<IoOutcome<Wfc2dSnapshot>, IoError> {
    let mut diagnostics = Vec::new();
    lost(&mut diagnostics, "wfc.2d.drawing.defaults");
    let (mut slots, mut tiles) = (Vec::<Wfc2dSlot>::new(), Vec::<Wfc2dTile>::new());
    for (at, layer) in drawing.layers.iter().enumerate() {
        if !layer.visible {
            lost(&mut diagnostics, "wfc.2d.drawing.hidden");
            continue;
        }
        let mut shapes = Vec::new();
        collect(&layer.root, &[1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &mut shapes, &mut diagnostics);
        let (marks, drawn): (Vec<Shape>, Vec<Shape>) = shapes.into_iter().partition(|shape| shape.style.as_deref() == Some(SLOT_STYLE));
        let marked = !marks.is_empty();
        let Some([x0, y0, x1, y1]) = bounds(marks.iter()).or_else(|| bounds(drawn.iter())) else {
            lost(&mut diagnostics, "wfc.2d.drawing.blank");
            continue;
        };
        let size = [if x1 > x0 { x1 - x0 } else { 1.0 }, if y1 > y0 { y1 - y0 } else { 1.0 }];
        let paths: Vec<Wfc2dVectorPath> = drawn
            .iter()
            .map(|shape| {
                let style = shape.style.as_ref().and_then(|name| drawing.styles.iter().find(|style| &style.name == name));
                if style.is_some_and(|style| style.paint.is_some() || style.opacity.is_some_and(|opacity| opacity < 1.0)) {
                    lost(&mut diagnostics, "wfc.2d.drawing.paint");
                }
                let stroke = style.and_then(|style| style.stroke).map(byte_color);
                let stroke_width = stroke.and_then(|_| style.and_then(|style| style.stroke_width)).map_or(0.0, |width| width / size[0].min(size[1]));
                Wfc2dVectorPath { segments: shape.segments.iter().map(|segment| unscaled(segment, [x0, y0], size)).collect(), fill: style.and_then(|style| style.fill).map(byte_color), stroke, stroke_width }
            })
            .collect();
        let mut id = if layer.id.is_empty() { format!("slot-{at}") } else { layer.id.clone() };
        while slots.iter().any(|slot| slot.id == id) {
            id.push('_');
        }
        let pinned_tile_id = (!paths.is_empty()).then(|| {
            let media = Wfc2dTileMedia::Vector(Wfc2dVectorMedia { paths });
            if let Some(tile) = tiles.iter().find(|tile| tile.media == media) {
                return tile.id.clone();
            }
            let mut name = if marked && !layer.name.is_empty() { layer.name.clone() } else { format!("tile-{}", tiles.len()) };
            while tiles.iter().any(|tile| tile.id == name) {
                name.push('_');
            }
            tiles.push(Wfc2dTile { id: name.clone(), label: None, weight: 1.0, media });
            name
        });
        slots.push(Wfc2dSlot { id, x: x0, y: y0, width: size[0], height: size[1], pinned_tile_id, allowed_tile_ids: Vec::new() });
    }
    if slots.is_empty() {
        return Err(refused("wfc2d.import.drawing-blank", &[]));
    }
    Ok(IoOutcome { value: Wfc2dSnapshot { slots, tiles, ..Default::default() }, diagnostics })
}

pub struct Wfc2dIntoDrawing;

impl Serializer<Wfc2dSnapshot> for Wfc2dIntoDrawing {
    const INTO: Dialect = DRAWING_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Wfc2dSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let outcome = drawing_of(from);
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&outcome.value)), diagnostics: outcome.diagnostics })
    }
}

pub struct DrawingIntoWfc2d;

impl Deserializer<Wfc2dSnapshot> for DrawingIntoWfc2d {
    const FROM: Dialect = DRAWING_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<Wfc2dSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let IoPayload::Binary(bytes) = payload else { return Err(refused("wfc2d.import.drawing", &[("detail", "not binary".to_string())])) };
        let drawing = <SemioDrawingSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refused("wfc2d.import.drawing", &[("detail", error.to_string())]))?;
        slots_of(&drawing)
    }
}

pub struct Wfc2dIntoTxt;

impl Serializer<Wfc2dSnapshot> for Wfc2dIntoTxt {
    const INTO: Dialect = CARRIER_TEXT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &Wfc2dSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        serialize_dsl_txt(from)
    }
}

pub struct TxtIntoWfc2d;

impl Deserializer<Wfc2dSnapshot> for TxtIntoWfc2d {
    const FROM: Dialect = CARRIER_TEXT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<Wfc2dSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        deserialize_dsl_txt(payload)
    }
}

/// 🧾️ The registered rows of this artifact.
pub fn entries() -> [semio_os_kernel::io::io_mechanism::IoEntry; 4] {
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry};
    [
        serializer_entry::<Wfc2dSnapshot, Wfc2dIntoTxt>(WFC_2D_HUB_DIALECT),
        deserializer_entry::<Wfc2dSnapshot, TxtIntoWfc2d>(WFC_2D_HUB_DIALECT),
        serializer_entry::<Wfc2dSnapshot, Wfc2dIntoDrawing>(WFC_2D_HUB_DIALECT),
        deserializer_entry::<Wfc2dSnapshot, DrawingIntoWfc2d>(WFC_2D_HUB_DIALECT),
    ]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
