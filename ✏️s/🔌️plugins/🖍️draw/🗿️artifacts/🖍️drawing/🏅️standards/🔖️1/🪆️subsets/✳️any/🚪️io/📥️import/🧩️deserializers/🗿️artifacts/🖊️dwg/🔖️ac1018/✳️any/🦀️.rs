//! 🚪️ Drawing from DWG: the stdio DWG reader decodes the file; this leaf keeps its layer names, colours, line widths and text heights.
use crate::lift::{lift, Dropped, Imported, Losses};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::{dwg_geometry_to_path_segments, DwgColor, DwgDrawing, DwgGeometry, DwgPathSegment};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{aci_rgb, mirrored_y};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, DrawingSourceTextMetadata, DrawingSourceTextSize, DrawingTextAffine, PathSegment, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};

pub const DWG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1018"), subset: SubsetId::ANY };

fn hub_segment(segment: &DwgPathSegment) -> PathSegment {
    let p = |[x, y]: [f64; 2]| SemioPoint2 { x, y };
    match *segment {
        DwgPathSegment::Move { to } => PathSegment::MoveTo { to: p(to) },
        DwgPathSegment::Line { to } => PathSegment::LineTo { to: p(to) },
        DwgPathSegment::Quad { ctrl, to } => PathSegment::QuadTo { c: p(ctrl), to: p(to) },
        DwgPathSegment::Cubic { ctrl1, ctrl2, to } => PathSegment::CubicTo { c1: p(ctrl1), c2: p(ctrl2), to: p(to) },
        DwgPathSegment::Arc { rx, ry, rotation, large_arc, sweep, to } => PathSegment::ArcTo { rx, ry, x_rotation: rotation, large_arc, sweep, to: p(to) },
        DwgPathSegment::Close => PathSegment::Close,
    }
}

fn colour(color: DwgColor, layer: u8) -> SemioRgba {
    let index = match color { DwgColor::Index(index) => index, DwgColor::ByLayer => layer, DwgColor::ByBlock => 7 };
    if index == 7 || index == 0 {
        return SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    }
    let [r, g, b] = aci_rgb(index).map(|channel| (channel / 255.0) as f32);
    SemioRgba { r, g, b, a: 1.0 }
}

fn segments_of(geometry: &DwgGeometry) -> Option<Vec<PathSegment>> {
    if let DwgGeometry::Face3d { corners } = geometry {
        if corners.iter().any(|corner| (corner[2] - corners[0][2]).abs() > 1e-9) {
            return None;
        }
        let ring = if corners[3] == corners[2] { &corners[..3] } else { &corners[..] };
        let mut segments: Vec<PathSegment> = ring.iter().enumerate().map(|(index, c)| { let to = SemioPoint2 { x: c[0], y: c[1] }; if index == 0 { PathSegment::MoveTo { to } } else { PathSegment::LineTo { to } } }).collect();
        segments.push(PathSegment::Close);
        return Some(segments);
    }
    dwg_geometry_to_path_segments(geometry).map(|segments| segments.iter().map(hub_segment).collect())
}

/// 🔝️ The `y` that turns the file's upward axis into a page: the stated extents, else the highest point drawn.
fn frame(snapshot: &DwgSnapshot, drawing: &DwgDrawing) -> [f64; 2] {
    let stated = |sides: &[f64]| match sides { [x, y, ..] if [x, y].iter().all(|side| side.is_finite() && side.abs() < 1e19 && **side > 0.0) => Some([*x, *y]), _ => None };
    stated(&snapshot.header.model_space.extents_maximum).or_else(|| stated(&drawing.extmax)).unwrap_or_else(|| {
        drawing.entities.iter().flat_map(|entity| match &entity.geometry { DwgGeometry::Text { at, .. } => vec![[at[0], at[1]]], geometry => segments_of(geometry).unwrap_or_default().iter().filter_map(|segment| match segment { PathSegment::MoveTo { to } | PathSegment::LineTo { to } | PathSegment::CubicTo { to, .. } | PathSegment::QuadTo { to, .. } | PathSegment::ArcTo { to, .. } => Some([to.x, to.y]), PathSegment::Close => None }).collect() }).fold([0.0_f64; 2], |top, point| [top[0].max(point[0]), top[1].max(point[1])])
    })
}

/// 🧱️ The hub drawing of `snapshot`: one layer per DWG layer in table order, every entity with its own paint.
pub fn hub_from_dwg(snapshot: &DwgSnapshot, losses: &mut Losses) -> Result<SemioDrawingSnapshot, String> {
    let drawing: DwgDrawing = snapshot.drawing.to_native()?;
    let mut widths = snapshot.drawing.objects.iter().filter_map(|object| match object.body.as_ref() { Some(DwgLogicalObjectBody::Entity(DwgEntityBody::LwPolyline(polyline))) => Some(polyline.constant_width), _ => None });
    let [width, top] = frame(snapshot, &drawing);
    let mut styles: Vec<DrawStyle> = Vec::new();
    let mut buckets: Vec<Vec<DrawNode>> = vec![Vec::new(); drawing.layers.len()];
    for entity in &drawing.entities {
        let stated = if matches!(entity.geometry, DwgGeometry::LwPolyline { .. }) { widths.next().flatten() } else { None };
        let Some(layer) = drawing.layers.get(entity.layer) else {
            losses.add(Dropped::Entity);
            continue;
        };
        let paint = colour(entity.color, layer.color);
        let id = format!("dwg{}", styles.len());
        let filled = matches!(entity.geometry, DwgGeometry::Text { .. } | DwgGeometry::Face3d { .. });
        let node = if let DwgGeometry::Text { at, height, rotation, content } = &entity.geometry {
            let anchor = SemioPoint2 { x: at[0], y: top - at[1] };
            let (sin, cos) = (-rotation).sin_cos();
            let transform = (*rotation != 0.0).then(|| DrawingTextAffine { a: cos, b: sin, c: -sin, d: cos, e: anchor.x - (cos * anchor.x - sin * anchor.y), f: anchor.y - (sin * anchor.x + cos * anchor.y) });
            let size = if *height > 0.0 { DrawingSourceTextSize::unitless(*height).ok() } else { None };
            DrawNode::Text { value: content.clone(), at: anchor, style: Some(id.clone()), metadata: Some(DrawingSourceTextMetadata { family: None, size, transform }) }
        } else {
            match segments_of(&entity.geometry) {
                Some(segments) => DrawNode::Path { segments: mirrored_y(&segments, top), style: Some(id.clone()) },
                None => {
                    losses.add(if matches!(entity.geometry, DwgGeometry::Point { .. }) { Dropped::Entity } else { Dropped::Tilted });
                    continue;
                }
            }
        };
        styles.push(DrawStyle { name: id, fill: filled.then_some(paint), stroke: (!filled).then_some(paint), stroke_width: (!filled).then(|| stated.filter(|width| *width > 0.0).unwrap_or(1.0)), opacity: None, paint: None });
        buckets[entity.layer].push(node);
    }
    let layers = drawing.layers.iter().zip(buckets).filter(|(_, children)| !children.is_empty()).map(|(layer, children)| DrawLayer { id: layer.name.clone(), name: layer.name.clone(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } }).collect();
    Ok(SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas: DrawCanvas { width, height: top, background: None }, styles, layers })
}

/// 📥️ The drawing of the DWG `bytes`, with the identity `id`.
pub fn drawing_from_dwg_bytes(bytes: &[u8], id: &str) -> Result<Imported, String> {
    let snapshot = semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg(bytes)?;
    let mut losses = Losses::default();
    let hub = hub_from_dwg(&snapshot, &mut losses)?;
    Ok(lift(&hub, id, losses))
}

pub struct DwgIntoDraw;

impl Deserializer<DrawingSnapshot> for DwgIntoDraw {
    const FROM: Dialect = DWG_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<DrawingSnapshot> {
        let bytes: &[u8] = match payload { IoPayload::Text(text) => text.as_bytes(), IoPayload::Binary(bytes) => bytes };
        let id = crate::identity(bytes, control)?;
        let imported = drawing_from_dwg_bytes(bytes, &id).map_err(crate::refused)?;
        Ok(IoOutcome { diagnostics: imported.losses.diagnostics(), value: imported.snapshot })
    }
}
