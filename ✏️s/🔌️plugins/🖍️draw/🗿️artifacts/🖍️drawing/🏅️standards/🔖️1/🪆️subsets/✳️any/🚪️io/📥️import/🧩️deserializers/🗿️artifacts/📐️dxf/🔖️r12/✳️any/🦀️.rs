//! 🚪️ Drawing from DXF R12: the stdio DXF reader and hub bridge give the geometry; this leaf keeps the layer names, colours and line widths the file states.
//!
//! @see https://help.autodesk.com/view/OARX/2023/ENU/?guid=GUID-235B22E0-A567-4CF6-92D3-38A2306D73F3 — DXF reference.
use crate::lift::{lift, Dropped, Imported, Losses};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dxf::{schema::snapshot::{DxfEntity, DxfHeaderVar, DxfTables, DxfValue}, DxfSnapshot};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{aci_rgb, DrawingAxis};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawLayer, DrawNode, DrawStyle, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_drawing_import::deserializers::artifacts::dxf::v_r12::any::drawing_from_dxf;

pub const DXF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId::ANY };

fn codes(entity: &DxfEntity) -> &[(i32, DxfValue)] {
    match entity {
        DxfEntity::Line(value) => &value.unknown_group_codes,
        DxfEntity::Circle(value) => &value.unknown_group_codes,
        DxfEntity::Arc(value) => &value.unknown_group_codes,
        DxfEntity::Polyline(value) => &value.unknown_group_codes,
        DxfEntity::Text(value) => &value.unknown_group_codes,
        DxfEntity::Solid(value) => &value.unknown_group_codes,
        DxfEntity::Insert(value) => &value.unknown_group_codes,
        DxfEntity::LwPolyline(value) => &value.unknown_group_codes,
        DxfEntity::Ellipse(value) => &value.unknown_group_codes,
        DxfEntity::Spline(value) => &value.unknown_group_codes,
        DxfEntity::MText(value) => &value.unknown_group_codes,
        DxfEntity::Face3d(value) => &value.unknown_group_codes,
        DxfEntity::Point(value) => &value.unknown_group_codes,
        DxfEntity::Mesh(value) => &value.unknown_group_codes,
        DxfEntity::PolyfaceMesh(value) => &value.unknown_group_codes,
        DxfEntity::Other(value) => &value.group_codes,
    }
}

fn number(codes: &[(i32, DxfValue)], code: i32) -> Option<f64> {
    codes.iter().find(|(key, _)| *key == code).and_then(|(_, value)| match value {
        DxfValue::Double { value } => Some(*value),
        DxfValue::Int { value } => Some(*value as f64),
        DxfValue::Str { value } => value.trim().parse().ok(),
        _ => None,
    })
}

fn text_code<'a>(codes: &'a [(i32, DxfValue)], code: i32) -> Option<&'a str> {
    codes.iter().find(|(key, _)| *key == code).and_then(|(_, value)| match value { DxfValue::Str { value } => Some(value.as_str()), _ => None })
}

/// 🎨️ The true colour (420), else the index colour (62) of an entity or its layer; index 7 is black on a page.
fn colour(codes: &[(i32, DxfValue)], layer_index: i32) -> SemioRgba {
    if let Some(rgb) = number(codes, 420) {
        let rgb = rgb as u32;
        let channel = |shift: u32| ((rgb >> shift) & 255) as f32 / 255.0;
        return SemioRgba { r: channel(16), g: channel(8), b: channel(0), a: 1.0 };
    }
    let index = match number(codes, 62).map(|value| value as i64) {
        None | Some(256) => i64::from(layer_index.unsigned_abs()),
        Some(0) => 7,
        Some(value) => value.abs(),
    };
    if !(1..=255).contains(&index) || index == 7 {
        return SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    }
    let [r, g, b] = aci_rgb(index as u8).map(|channel| (channel / 255.0) as f32);
    SemioRgba { r, g, b, a: 1.0 }
}

/// 📏️ The polyline width (40, or 43 on an `LWPOLYLINE`) in drawing units, else the line weight (370, hundredths of a millimetre), else one unit.
fn width(entity: &DxfEntity) -> f64 {
    let codes = codes(entity);
    let code = match entity { DxfEntity::Polyline(_) => Some(40), DxfEntity::LwPolyline(_) => Some(43), _ => None };
    let constant = code.and_then(|code| number(codes, code)).filter(|width| *width > 0.0);
    constant.or_else(|| number(codes, 370).filter(|weight| *weight > 0.0).map(|weight| weight / 100.0)).unwrap_or(1.0)
}

/// 🧱️ The hub drawing of `document`: one layer per DXF layer, every entity with its own paint.
pub fn hub_from_dxf(document: &DxfSnapshot, losses: &mut Losses) -> SemioDrawingSnapshot {
    let canvas = drawing_from_dxf(document, DrawingAxis::Page).canvas;
    let extent = DxfHeaderVar { name: "$EXTMAX".into(), group_code: 10, value: DxfValue::Point { value: [canvas.width, canvas.height, 0.0] }, extra_group_codes: Vec::new() };
    let mut styles: Vec<DrawStyle> = Vec::new();
    let mut layers: Vec<(String, bool, Vec<DrawNode>)> = Vec::new();
    for entity in &document.entities {
        let name = if entity.layer().is_empty() { "0".to_string() } else { entity.layer().to_string() };
        let table = document.tables.layers.iter().find(|layer| layer.name == name);
        let single = DxfSnapshot { schema: document.schema.clone(), header_vars: vec![extent.clone()], tables: DxfTables::default(), other_tables: Vec::new(), blocks: Vec::new(), entities: vec![entity.clone()] };
        let node = drawing_from_dxf(&single, DrawingAxis::Page).layers.into_iter().next().and_then(|layer| match layer.root { DrawNode::Group { mut children, .. } => children.pop(), _ => None });
        let Some(mut node) = node else {
            losses.add(if matches!(entity, DxfEntity::Insert(_)) { Dropped::Block } else { Dropped::Entity });
            continue;
        };
        let codes = codes(entity);
        let line_type = text_code(codes, 6).filter(|name| !name.eq_ignore_ascii_case("BYLAYER")).or_else(|| table.map(|layer| layer.linetype.as_str()));
        if line_type.is_some_and(|name| !name.is_empty() && !name.eq_ignore_ascii_case("CONTINUOUS") && !name.eq_ignore_ascii_case("BYBLOCK")) {
            losses.add(Dropped::LineType);
        }
        let paint = colour(codes, table.map_or(7, |layer| layer.color));
        let filled = matches!(entity, DxfEntity::Solid(_) | DxfEntity::Text(_) | DxfEntity::MText(_));
        let id = format!("dxf{}", styles.len());
        styles.push(DrawStyle { name: id.clone(), fill: filled.then_some(paint), stroke: (!filled).then_some(paint), stroke_width: (!filled).then(|| width(entity)), opacity: None, paint: None });
        if let DrawNode::Path { style, .. } | DrawNode::Text { style, .. } = &mut node {
            *style = Some(id);
        }
        let visible = table.is_none_or(|layer| layer.flags & 1 == 0 && layer.color >= 0);
        match layers.iter_mut().find(|layer| layer.0 == name) {
            Some(layer) => layer.2.push(node),
            None => layers.push((name, visible, vec![node])),
        }
    }
    let layers = layers.into_iter().map(|(name, visible, children)| DrawLayer { id: name.clone(), name, visible, root: DrawNode::Group { transform: SemioTransform::identity(), children } }).collect();
    SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas, styles, layers }
}

/// 📥️ The drawing `text`, one DXF document, with the identity `id`.
pub fn drawing_from_dxf_text(text: &str, id: &str) -> Result<Imported, String> {
    if text.starts_with("AutoCAD Binary DXF") {
        return Err("drawing.import.dxf-binary".into());
    }
    let document = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(text).map_err(|error| error.to_string())?;
    let mut losses = Losses::default();
    let hub = hub_from_dxf(&document, &mut losses);
    Ok(lift(&hub, id, losses))
}

pub struct DxfIntoDraw;

impl Deserializer<DrawingSnapshot> for DxfIntoDraw {
    const FROM: Dialect = DXF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<DrawingSnapshot> {
        let bytes: &[u8] = match payload { IoPayload::Text(text) => text.as_bytes(), IoPayload::Binary(bytes) => bytes };
        let id = crate::identity(bytes, control)?;
        let imported = drawing_from_dxf_text(&String::from_utf8_lossy(bytes), &id).map_err(crate::refused)?;
        Ok(IoOutcome { diagnostics: imported.losses.diagnostics(), value: imported.snapshot })
    }
}
