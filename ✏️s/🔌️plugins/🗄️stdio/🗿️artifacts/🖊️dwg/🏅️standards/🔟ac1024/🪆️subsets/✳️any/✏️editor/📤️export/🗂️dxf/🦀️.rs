//! 🗂️ ASCII DXF AC1021 (UTF-8) of the shown space: blocks as BLOCKS with INSERT, hatches as HATCH, filled areas as SOLID or solid
//! HATCH, dimensions as DIMENSION with their block; entities without a native writer are written as they are drawn.
//! [DXF reference](https://help.autodesk.com/view/OARX/2024/ENU/?guid=GUID-235B22E0-A567-4CF6-92D3-38A2306D73F3) · [ezdxf](https://ezdxf.readthedocs.io/en/stable/dxfinternals/index.html)

use super::{content, flatten};
use semio_s_artifact_stdio_dwg_scene::{DwgScene, DwgSceneItem, DwgSpace, DwgTextAlign};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::{DwgBlockHeaderTableRecord, DwgComplexColorValue, DwgLayerTableRecord, DwgLinetypeTableRecord, DwgTableRecordBody};
use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Write};

const LINEWEIGHTS: [u16; 24] = [0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120, 140, 158, 200, 211];
const ROOT_HANDLES: u64 = 0x30;

/// 📝️ Group code and value pairs.
#[derive(Default)]
struct Pairs(String);

impl Pairs {
    fn put(&mut self, code: u16, value: impl Display) {
        let _ = writeln!(self.0, "{code:>3}\n{value}");
    }

    fn number(&mut self, code: u16, value: f64) {
        self.put(code, if value.is_finite() { value } else { 0.0 });
    }

    fn text(&mut self, code: u16, value: &str) {
        self.put(code, value.replace('^', "^ ").replace('\r', "^M").replace('\n', "^J").replace('\t', "^I"));
    }

    fn point(&mut self, code: u16, at: [f64; 3]) {
        self.number(code, at[0]);
        self.number(code + 10, at[1]);
        self.number(code + 20, at[2]);
    }

    fn extrusion(&mut self, values: &[f64]) {
        let axis = p3(values);
        if axis != [0.0; 3] && axis != [0.0, 0.0, 1.0] { self.point(210, axis); }
    }
}

fn p3(values: &[f64]) -> [f64; 3] {
    [0, 1, 2].map(|axis| values.get(axis).copied().unwrap_or_default())
}

fn high(values: &[f64], z: f64) -> [f64; 3] {
    [values.first().copied().unwrap_or_default(), values.get(1).copied().unwrap_or_default(), z]
}

struct Block {
    record: u64,
    name: String,
    base: [f64; 3],
    anonymous: bool,
    body: String,
}

struct Writer<'a> {
    snapshot: &'a DwgSnapshot,
    objects: HashMap<u64, &'a DwgLogicalObject>,
    layers: HashMap<u64, &'a DwgLayerTableRecord>,
    linetypes: HashMap<u64, &'a DwgLinetypeTableRecord>,
    names: HashMap<u64, String>,
    blocks: Vec<Block>,
    handle: u64,
}

impl<'a> Writer<'a> {
    fn fresh(&mut self) -> u64 {
        self.handle += 1;
        self.handle
    }

    fn entity_of(&self, handle: u64) -> Option<&'a DwgEntityBody> {
        match self.objects.get(&handle)?.body.as_ref()? {
            DwgLogicalObjectBody::Entity(body) => Some(body),
            _ => None,
        }
    }

    fn block_record(&self, handle: u64) -> Option<&'a DwgBlockHeaderTableRecord> {
        match self.objects.get(&handle)?.body.as_ref()? {
            DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(block)) => Some(block),
            _ => None,
        }
    }

    fn layer_name(&self, handle: u64) -> &str {
        self.layers.get(&handle).map_or("0", |layer| layer.common.name.as_str())
    }

    /// 🧩️ The entities of one block record in draw order; model and paper space also own by entity mode.
    fn members(&self, block: u64) -> Vec<u64> {
        let drawable = |body: &DwgEntityBody| !matches!(body, DwgEntityBody::BlockBegin(_) | DwgEntityBody::BlockEnd(_) | DwgEntityBody::Vertex(_) | DwgEntityBody::Vertex2d(_) | DwgEntityBody::PolyfaceFace(_) | DwgEntityBody::SequenceEnd(_) | DwgEntityBody::Attribute(_));
        let owned = self.block_record(block).map_or(&[][..], |record| record.owned_entity_handles.as_slice());
        let mut seen: HashSet<u64> = HashSet::new();
        let mut members: Vec<u64> = owned.iter().copied().filter(|&handle| self.entity_of(handle).is_some_and(drawable) && seen.insert(handle)).collect();
        let name = self.block_record(block).map_or("", |record| record.common.name.as_str());
        let mode = if name.eq_ignore_ascii_case("*Model_Space") { Some(DwgEntityMode::ModelSpace) } else if name.eq_ignore_ascii_case("*Paper_Space") { Some(DwgEntityMode::PaperSpace) } else { None };
        members.extend(self.snapshot.drawing.objects.iter().filter(|object| {
            !seen.contains(&object.handle) && self.entity_of(object.handle).is_some_and(|body| drawable(body) && (object.owner_handle == Some(block) || mode.as_ref().is_some_and(|mode| body.common().mode == *mode)))
        }).map(|object| object.handle));
        members
    }

    /// 🎫️ Record type, handle, owner and the common properties of an entity.
    fn head(&mut self, out: &mut Pairs, kind: &str, owner: u64, common: &DwgEntityCommon) -> u64 {
        let handle = self.fresh();
        out.put(0, kind);
        out.put(5, format_args!("{handle:X}"));
        out.put(330, format_args!("{owner:X}"));
        out.put(100, "AcDbEntity");
        out.put(8, self.layer_name(common.layer_handle));
        match common.linetype {
            DwgEntityReferenceMode::ByLayer => {}
            DwgEntityReferenceMode::ByBlock => out.put(6, "ByBlock"),
            DwgEntityReferenceMode::Continuous => out.put(6, "Continuous"),
            DwgEntityReferenceMode::Explicit => {
                if let Some(linetype) = common.linetype_handle.and_then(|handle| self.linetypes.get(&handle)) { out.put(6, &linetype.common.name); }
            }
        }
        match common.color.kind {
            DwgEntityColorKind::ByLayer => {}
            DwgEntityColorKind::ByBlock => out.put(62, 0),
            DwgEntityColorKind::Index => out.put(62, common.color.index),
            DwgEntityColorKind::TrueColor => out.put(420, common.color.rgb & 0x00ff_ffff),
        }
        if common.linetype_scale > 0.0 && common.linetype_scale != 1.0 { out.number(48, common.linetype_scale); }
        if common.invisible != 0 { out.put(60, 1); }
        match common.lineweight {
            29 => {}
            30 => out.put(370, -2),
            31 => out.put(370, -3),
            code => { if let Some(weight) = LINEWEIGHTS.get(usize::from(code)) { out.put(370, weight); } }
        }
        handle
    }

    /// 🖌️ A record head for geometry taken from the drawn scene.
    fn drawn_head(&mut self, out: &mut Pairs, kind: &str, owner: u64, item: &DwgSceneItem) {
        let handle = self.fresh();
        out.put(0, kind);
        out.put(5, format_args!("{handle:X}"));
        out.put(330, format_args!("{owner:X}"));
        out.put(100, "AcDbEntity");
        out.put(8, self.layer_name(item.layer_handle));
        if item.foreground {
            out.put(62, 7);
        } else {
            let color = item.color;
            let byte = |at: usize| (color[at].clamp(0.0, 1.0) * 255.0).round() as u32;
            out.put(420, byte(0) << 16 | byte(1) << 8 | byte(2));
        }
    }

    /// 🖼️ Scene items as lines, polylines, solid hatches and texts.
    fn drawn(&mut self, out: &mut Pairs, owner: u64, items: &[DwgSceneItem]) {
        for item in items {
            let paths = flatten(&item.segments);
            if item.fill.is_some() {
                let loops: Vec<&Vec<[f64; 2]>> = paths.iter().map(|(points, _)| points).filter(|points| points.len() > 2).collect();
                if !loops.is_empty() {
                    self.drawn_head(out, "HATCH", owner, item);
                    out.put(100, "AcDbHatch");
                    out.point(10, [0.0; 3]);
                    out.point(210, [0.0, 0.0, 1.0]);
                    out.put(2, "SOLID");
                    out.put(70, 1);
                    out.put(71, 0);
                    out.put(91, loops.len());
                    for points in loops {
                        out.put(92, 2);
                        out.put(72, 0);
                        out.put(73, 1);
                        out.put(93, points.len());
                        for point in points {
                            out.number(10, point[0]);
                            out.number(20, point[1]);
                        }
                        out.put(97, 0);
                    }
                    out.put(75, 0);
                    out.put(76, 1);
                    out.put(98, 0);
                }
            }
            if item.stroke {
                for (points, closed) in &paths {
                    match points.as_slice() {
                        [a, b] if !closed => {
                            self.drawn_head(out, "LINE", owner, item);
                            out.put(100, "AcDbLine");
                            out.point(10, [a[0], a[1], 0.0]);
                            out.point(11, [b[0], b[1], 0.0]);
                        }
                        [_, _, ..] => {
                            self.drawn_head(out, "LWPOLYLINE", owner, item);
                            out.put(100, "AcDbPolyline");
                            out.put(90, points.len());
                            out.put(70, u8::from(*closed));
                            for point in points {
                                out.number(10, point[0]);
                                out.number(20, point[1]);
                            }
                        }
                        _ => {}
                    }
                }
            }
            for text in &item.texts {
                let value = content(text);
                if value.is_empty() { continue; }
                self.drawn_head(out, "TEXT", owner, item);
                out.put(100, "AcDbText");
                out.point(10, [text.anchor[0], text.anchor[1], 0.0]);
                out.number(40, text.height);
                out.text(1, &value);
                out.number(50, text.rotation.to_degrees());
                out.number(41, text.width_factor);
                out.number(51, text.oblique.to_degrees());
                let align = match text.align {
                    DwgTextAlign::Left => 0,
                    DwgTextAlign::Center => 1,
                    DwgTextAlign::Right => 2,
                };
                if align != 0 {
                    out.put(72, align);
                    out.point(11, [text.anchor[0], text.anchor[1], 0.0]);
                }
                out.put(100, "AcDbText");
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn lettering(&mut self, out: &mut Pairs, insertion: [f64; 3], alignment: Option<[f64; 3]>, height: f64, value: &str, rotation: f64, width_factor: f64, oblique: f64, generation: u16, horizontal: u16, extrusion: &[f64]) {
        out.put(100, "AcDbText");
        out.point(10, insertion);
        out.number(40, height);
        out.text(1, value);
        out.number(50, rotation.to_degrees());
        out.number(41, if width_factor > 0.0 { width_factor } else { 1.0 });
        out.number(51, oblique.to_degrees());
        out.put(71, generation);
        out.put(72, horizontal);
        if let Some(alignment) = alignment { out.point(11, alignment); }
        out.extrusion(extrusion);
    }

    fn attribute(&mut self, out: &mut Pairs, insert: u64, handle: u64) {
        let Some(DwgEntityBody::Attribute(attribute)) = self.entity_of(handle) else { return };
        self.head(out, "ATTRIB", insert, &attribute.common);
        let z = attribute.elevation;
        self.lettering(out, high(&attribute.insertion, z), attribute.alignment.as_deref().map(|at| high(at, z)), attribute.height, &attribute.value, attribute.rotation, attribute.width_factor, attribute.oblique_angle, attribute.generation, attribute.horizontal_alignment, &attribute.extrusion);
        out.put(100, "AcDbAttribute");
        out.put(280, 0);
        out.text(2, &attribute.tag);
        out.put(70, attribute.flags);
        out.put(74, attribute.vertical_alignment);
    }

    fn insert(&mut self, out: &mut Pairs, owner: u64, insert: &DwgInsertEntity, array: Option<&DwgMInsertEntity>) {
        let Some(name) = self.names.get(&insert.block_header_handle).cloned() else { return };
        let handle = self.head(out, "INSERT", owner, &insert.common);
        out.put(100, if array.is_some() { "AcDbMInsertBlock" } else { "AcDbBlockReference" });
        if !insert.attribute_handles.is_empty() { out.put(66, 1); }
        out.put(2, name);
        out.point(10, p3(&insert.insertion));
        let scale = p3(&insert.scale).map(|factor| if factor == 0.0 { 1.0 } else { factor });
        out.number(41, scale[0]);
        out.number(42, scale[1]);
        out.number(43, scale[2]);
        out.number(50, insert.rotation.to_degrees());
        if let Some(array) = array {
            out.put(70, array.columns.max(1));
            out.put(71, array.rows.max(1));
            out.number(44, array.column_spacing);
            out.number(45, array.row_spacing);
        }
        out.extrusion(&insert.extrusion);
        if insert.attribute_handles.is_empty() { return; }
        for &attribute in &insert.attribute_handles { self.attribute(out, handle, attribute); }
        let end = self.fresh();
        out.put(0, "SEQEND");
        out.put(5, format_args!("{end:X}"));
        out.put(330, format_args!("{handle:X}"));
        out.put(100, "AcDbEntity");
        out.put(8, self.layer_name(insert.common.layer_handle));
    }

    fn hatch(&mut self, out: &mut Pairs, owner: u64, hatch: &DwgHatchEntity) {
        self.head(out, "HATCH", owner, &hatch.common);
        out.put(100, "AcDbHatch");
        out.point(10, [0.0, 0.0, hatch.elevation]);
        let axis = p3(&hatch.extrusion);
        out.point(210, if axis == [0.0; 3] { [0.0, 0.0, 1.0] } else { axis });
        let solid = hatch.solid || hatch.gradient.enabled != 0;
        out.put(2, if hatch.pattern_name.is_empty() || hatch.gradient.enabled != 0 { "SOLID" } else { hatch.pattern_name.as_str() });
        out.put(70, u8::from(solid));
        out.put(71, 0);
        out.put(91, hatch.paths.len());
        for path in &hatch.paths {
            out.put(92, path.flags);
            if path.flags & 2 != 0 {
                out.put(72, 1);
                out.put(73, u8::from(path.closed));
                out.put(93, path.vertices.len());
                for vertex in &path.vertices {
                    out.number(10, p3(&vertex.point)[0]);
                    out.number(20, p3(&vertex.point)[1]);
                    out.number(42, vertex.bulge);
                }
            } else {
                out.put(93, path.edges.len());
                for edge in &path.edges { hatch_edge(out, edge); }
            }
            out.put(97, 0);
        }
        out.put(75, hatch.style);
        out.put(76, hatch.pattern_type);
        if !solid {
            out.number(52, hatch.pattern_angle.to_degrees());
            out.number(41, hatch.pattern_scale);
            out.put(77, u8::from(hatch.pattern_double));
            out.put(78, hatch.pattern_lines.len());
            for line in &hatch.pattern_lines {
                out.number(53, line.angle.to_degrees());
                out.number(43, p3(&line.base)[0]);
                out.number(44, p3(&line.base)[1]);
                out.number(45, p3(&line.offset)[0]);
                out.number(46, p3(&line.offset)[1]);
                out.put(79, line.dashes.len());
                for &dash in &line.dashes { out.number(49, dash); }
            }
        }
        out.put(98, 0);
    }

    /// 📐️ A DIMENSION over its anonymous block, or over a block of its drawn lines when the file has none.
    fn dimension(&mut self, out: &mut Pairs, owner: u64, dimension: &DwgDimensionEntityCommon, kind: u8, definition: &[f64], items: &[DwgSceneItem], specific: impl FnOnce(&mut Pairs)) {
        let existing = dimension.dimension_block_handle.filter(|&block| !self.members(block).is_empty()).and_then(|block| self.names.get(&block).cloned());
        let name = existing.unwrap_or_else(|| {
            let record = self.fresh();
            let name = format!("*D{record:X}");
            let mut body = Pairs::default();
            self.drawn(&mut body, record, items);
            self.blocks.push(Block { record, name: name.clone(), base: [0.0; 3], anonymous: true, body: body.0 });
            name
        });
        self.head(out, "DIMENSION", owner, &dimension.common);
        out.put(100, "AcDbDimension");
        out.put(280, 0);
        out.put(2, name);
        out.point(10, p3(definition));
        out.point(11, high(&dimension.text_midpoint, dimension.elevation));
        out.put(70, u16::from(kind) + 32);
        out.put(71, match dimension.attachment {
            DwgDimensionTextAttachment::TopLeft => 1,
            DwgDimensionTextAttachment::TopCenter => 2,
            DwgDimensionTextAttachment::TopRight => 3,
            DwgDimensionTextAttachment::MiddleLeft => 4,
            DwgDimensionTextAttachment::MiddleCenter => 5,
            DwgDimensionTextAttachment::MiddleRight => 6,
            DwgDimensionTextAttachment::BottomLeft => 7,
            DwgDimensionTextAttachment::BottomCenter => 8,
            DwgDimensionTextAttachment::BottomRight => 9,
        });
        if !dimension.user_text.is_empty() { out.text(1, &dimension.user_text); }
        out.put(3, "Standard");
        out.number(53, dimension.text_rotation.to_degrees());
        out.extrusion(&dimension.extrusion);
        specific(out);
    }

    fn entity(&mut self, out: &mut Pairs, owner: u64, handle: u64, scene: &DwgScene) {
        let Some(body) = self.entity_of(handle) else { return };
        let items: Vec<DwgSceneItem> = match body {
            DwgEntityBody::DimensionLinear(_) | DwgEntityBody::DimensionAligned(_) | DwgEntityBody::DimensionAngular3Point(_) | DwgEntityBody::DimensionAngular2Line(_) | DwgEntityBody::DimensionRadius(_) | DwgEntityBody::DimensionDiameter(_) | DwgEntityBody::DimensionOrdinate(_) => scene.items_of(handle).to_vec(),
            _ => Vec::new(),
        };
        match body {
            DwgEntityBody::Insert(insert) => self.insert(out, owner, insert, None),
            DwgEntityBody::MInsert(array) => self.insert(out, owner, &array.insert, Some(array)),
            DwgEntityBody::Hatch(hatch) => self.hatch(out, owner, hatch),
            DwgEntityBody::Solid(solid) | DwgEntityBody::Trace(solid) if solid.corners.len() >= 6 => {
                self.head(out, "SOLID", owner, &solid.common);
                out.put(100, "AcDbTrace");
                for index in 0..4 {
                    let corner = solid.corners.chunks_exact(2).nth(index).or_else(|| solid.corners.chunks_exact(2).last()).unwrap_or(&[0.0, 0.0]);
                    out.point(10 + index as u16, high(corner, solid.elevation));
                }
                out.extrusion(&solid.extrusion);
            }
            DwgEntityBody::Line(line) => {
                self.head(out, "LINE", owner, &line.common);
                out.put(100, "AcDbLine");
                out.point(10, p3(&line.start));
                out.point(11, p3(&line.end));
                out.extrusion(&line.extrusion);
            }
            DwgEntityBody::Circle(circle) => {
                self.head(out, "CIRCLE", owner, &circle.common);
                out.put(100, "AcDbCircle");
                out.point(10, p3(&circle.center));
                out.number(40, circle.radius);
                out.extrusion(&circle.extrusion);
            }
            DwgEntityBody::Arc(arc) => {
                self.head(out, "ARC", owner, &arc.common);
                out.put(100, "AcDbCircle");
                out.point(10, p3(&arc.center));
                out.number(40, arc.radius);
                out.extrusion(&arc.extrusion);
                out.put(100, "AcDbArc");
                out.number(50, arc.start_angle.to_degrees());
                out.number(51, arc.end_angle.to_degrees());
            }
            DwgEntityBody::Ellipse(ellipse) => {
                self.head(out, "ELLIPSE", owner, &ellipse.common);
                out.put(100, "AcDbEllipse");
                out.point(10, p3(&ellipse.center));
                out.point(11, p3(&ellipse.major_axis));
                out.extrusion(&ellipse.extrusion);
                out.number(40, ellipse.axis_ratio);
                out.number(41, ellipse.start_parameter);
                out.number(42, ellipse.end_parameter);
            }
            DwgEntityBody::LwPolyline(polyline) => {
                self.head(out, "LWPOLYLINE", owner, &polyline.common);
                out.put(100, "AcDbPolyline");
                out.put(90, polyline.vertices.len());
                out.put(70, u8::from(polyline.closed));
                if let Some(width) = polyline.constant_width { out.number(43, width); }
                out.number(38, polyline.elevation);
                for vertex in &polyline.vertices {
                    out.number(10, p3(&vertex.point)[0]);
                    out.number(20, p3(&vertex.point)[1]);
                    if let Some(width) = vertex.start_width { out.number(40, width); }
                    if let Some(width) = vertex.end_width { out.number(41, width); }
                    if vertex.bulge != 0.0 { out.number(42, vertex.bulge); }
                }
                out.extrusion(&polyline.extrusion);
            }
            DwgEntityBody::Spline(spline) => {
                self.head(out, "SPLINE", owner, &spline.common);
                out.put(100, "AcDbSpline");
                out.put(70, u8::from(spline.closed) | u8::from(spline.periodic) << 1 | u8::from(spline.rational) << 2);
                out.put(71, spline.degree);
                out.put(72, spline.knots.len());
                out.put(73, spline.control_points.len() / 3);
                out.put(74, 0);
                for &knot in &spline.knots { out.number(40, knot); }
                for (index, point) in spline.control_points.chunks_exact(3).enumerate() {
                    if spline.rational { out.number(41, spline.weights.get(index).copied().unwrap_or(1.0)); }
                    out.point(10, p3(point));
                }
            }
            DwgEntityBody::Point(point) => {
                self.head(out, "POINT", owner, &point.common);
                out.put(100, "AcDbPoint");
                out.point(10, p3(&point.point));
                out.extrusion(&point.extrusion);
            }
            DwgEntityBody::Ray(ray) | DwgEntityBody::XLine(ray) => {
                let endless = matches!(body, DwgEntityBody::XLine(_));
                self.head(out, if endless { "XLINE" } else { "RAY" }, owner, &ray.common);
                out.put(100, if endless { "AcDbXline" } else { "AcDbRay" });
                out.point(10, p3(&ray.point));
                out.point(11, p3(&ray.direction));
            }
            DwgEntityBody::Text(text) => {
                self.head(out, "TEXT", owner, &text.common);
                let z = text.elevation;
                self.lettering(out, high(&text.insertion, z), text.alignment.as_deref().map(|at| high(at, z)), text.height, &text.value, text.rotation, text.width_factor, text.oblique_angle, text.generation, text.horizontal_alignment, &text.extrusion);
                out.put(100, "AcDbText");
                out.put(73, text.vertical_alignment);
            }
            DwgEntityBody::AttributeDefinition(attribute) => {
                self.head(out, "ATTDEF", owner, &attribute.common);
                let z = attribute.elevation;
                self.lettering(out, high(&attribute.insertion, z), attribute.alignment.as_deref().map(|at| high(at, z)), attribute.height, &attribute.value, attribute.rotation, attribute.width_factor, attribute.oblique_angle, attribute.generation, attribute.horizontal_alignment, &attribute.extrusion);
                out.put(100, "AcDbAttributeDefinition");
                out.put(280, 0);
                out.text(3, &attribute.prompt);
                out.text(2, &attribute.tag);
                out.put(70, attribute.flags);
                out.put(74, attribute.vertical_alignment);
            }
            DwgEntityBody::MText(text) => {
                self.head(out, "MTEXT", owner, &text.common);
                out.put(100, "AcDbMText");
                out.point(10, p3(&text.insertion));
                out.number(40, text.height);
                out.number(41, text.rectangle_width);
                out.put(71, text.attachment);
                out.put(72, text.drawing_direction);
                let characters: Vec<char> = text.value.chars().collect();
                let mut chunks: Vec<String> = characters.chunks(125).map(|chunk| chunk.iter().collect()).collect();
                let last = chunks.pop().unwrap_or_default();
                for chunk in chunks { out.text(3, &chunk); }
                out.text(1, &last);
                out.point(11, p3(&text.x_axis_direction));
                out.extrusion(&text.extrusion);
            }
            DwgEntityBody::DimensionLinear(value) => self.dimension(out, owner, &value.dimension, 0, &value.definition_point, &items, |out| {
                out.put(100, "AcDbAlignedDimension");
                out.point(13, p3(&value.extension_line_1));
                out.point(14, p3(&value.extension_line_2));
                out.number(50, value.dimension_rotation.to_degrees());
                out.number(52, value.oblique_angle.to_degrees());
                out.put(100, "AcDbRotatedDimension");
            }),
            DwgEntityBody::DimensionAligned(value) => self.dimension(out, owner, &value.dimension, 1, &value.definition_point, &items, |out| {
                out.put(100, "AcDbAlignedDimension");
                out.point(13, p3(&value.extension_line_1));
                out.point(14, p3(&value.extension_line_2));
                out.number(52, value.oblique_angle.to_degrees());
            }),
            DwgEntityBody::DimensionAngular2Line(value) => self.dimension(out, owner, &value.dimension, 2, &value.definition_point, &items, |out| {
                out.put(100, "AcDb2LineAngularDimension");
                out.point(13, p3(&value.line_1_start));
                out.point(14, p3(&value.line_1_end));
                out.point(15, p3(&value.line_2_start));
                out.point(16, p3(&value.arc_point));
            }),
            DwgEntityBody::DimensionDiameter(value) => self.dimension(out, owner, &value.dimension, 3, &value.definition_point, &items, |out| {
                out.put(100, "AcDbDiametricDimension");
                out.point(15, p3(&value.chord_point));
                out.number(40, value.leader_length);
            }),
            DwgEntityBody::DimensionRadius(value) => self.dimension(out, owner, &value.dimension, 4, &value.definition_point, &items, |out| {
                out.put(100, "AcDbRadialDimension");
                out.point(15, p3(&value.chord_point));
                out.number(40, value.leader_length);
            }),
            DwgEntityBody::DimensionAngular3Point(value) => self.dimension(out, owner, &value.dimension, 5, &value.definition_point, &items, |out| {
                out.put(100, "AcDb3PointAngularDimension");
                out.point(13, p3(&value.extension_line_1));
                out.point(14, p3(&value.extension_line_2));
                out.point(15, p3(&value.vertex));
            }),
            DwgEntityBody::DimensionOrdinate(value) => self.dimension(out, owner, &value.dimension, if value.flags & 1 != 0 { 70 } else { 6 }, &value.definition_point, &items, |out| {
                out.put(100, "AcDbOrdinateDimension");
                out.point(13, p3(&value.feature_location));
                out.point(14, p3(&value.leader_endpoint));
            }),
            _ => {
                let items = scene.items_of(handle).to_vec();
                self.drawn(out, owner, &items);
            }
        }
    }
}

fn hatch_edge(out: &mut Pairs, edge: &DwgHatchEdge) {
    let pair = |out: &mut Pairs, code: u16, values: &[f64], at: usize| {
        out.number(code, values.get(at).copied().unwrap_or_default());
        out.number(code + 10, values.get(at + 1).copied().unwrap_or_default());
    };
    match edge.kind {
        DwgHatchEdgeKind::Line => {
            out.put(72, 1);
            pair(out, 10, &edge.points, 0);
            pair(out, 11, &edge.points, 2);
        }
        DwgHatchEdgeKind::CircularArc => {
            out.put(72, 2);
            pair(out, 10, &edge.points, 0);
            out.number(40, edge.radius);
            out.number(50, edge.start_angle.to_degrees());
            out.number(51, edge.end_angle.to_degrees());
            out.put(73, u8::from(edge.counter_clockwise));
        }
        DwgHatchEdgeKind::EllipticalArc => {
            out.put(72, 3);
            pair(out, 10, &edge.points, 0);
            pair(out, 11, &edge.points, 2);
            out.number(40, edge.axis_ratio);
            out.number(50, edge.start_angle.to_degrees());
            out.number(51, edge.end_angle.to_degrees());
            out.put(73, u8::from(edge.counter_clockwise));
        }
        DwgHatchEdgeKind::Spline => {
            out.put(72, 4);
            out.put(94, edge.degree);
            out.put(73, u8::from(edge.rational));
            out.put(74, u8::from(edge.periodic));
            out.put(95, edge.knots.len());
            out.put(96, edge.control_points.len() / 2);
            for &knot in &edge.knots { out.number(40, knot); }
            for (index, point) in edge.control_points.chunks_exact(2).enumerate() {
                pair(out, 10, point, 0);
                if edge.rational { out.number(42, edge.weights.get(index).copied().unwrap_or(1.0)); }
            }
        }
    }
}

/// 🗄️ One symbol table: its head and the records `rows` appends, each owned by the table.
fn table(out: &mut Pairs, name: &str, handle: u64, count: usize, rows: impl FnOnce(&mut Pairs)) {
    out.put(0, "TABLE");
    out.put(2, name);
    out.put(5, format_args!("{handle:X}"));
    out.put(330, 0);
    out.put(100, "AcDbSymbolTable");
    out.put(70, count);
    if name == "DIMSTYLE" {
        out.put(100, "AcDbDimStyleTable");
        out.put(71, count);
    }
    rows(out);
    out.put(0, "ENDTAB");
}

fn record(out: &mut Pairs, kind: &str, subclass: &str, handle: u64, owner: u64, name: &str) {
    out.put(0, kind);
    out.put(if kind == "DIMSTYLE" { 105 } else { 5 }, format_args!("{handle:X}"));
    out.put(330, format_args!("{owner:X}"));
    out.put(100, "AcDbSymbolTableRecord");
    out.put(100, subclass);
    out.put(2, name);
}

fn section(out: &mut Pairs, name: &str, body: impl FnOnce(&mut Pairs)) {
    out.put(0, "SECTION");
    out.put(2, name);
    body(out);
    out.put(0, "ENDSEC");
}

/// 📐️ The shown space (`0` is model space, else the layout handle) of a drawing as the model space of a DXF document;
/// `scene` is the drawn scene of that space.
pub fn dxf(snapshot: &DwgSnapshot, scene: &DwgScene, space: u64) -> String {
    let drawing = &snapshot.drawing;
    let mut writer = Writer { snapshot, objects: drawing.objects.iter().map(|object| (object.handle, object)).collect(), layers: HashMap::new(), linetypes: HashMap::new(), names: HashMap::new(), blocks: Vec::new(), handle: ROOT_HANDLES };
    let mut records: Vec<(u64, &DwgBlockHeaderTableRecord)> = Vec::new();
    let mut model = 0;
    for object in &drawing.objects {
        match object.body.as_ref() {
            Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(layer))) => { writer.layers.insert(object.handle, layer); }
            Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Linetype(linetype))) => { writer.linetypes.insert(object.handle, linetype); }
            Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(block))) => {
                if block.common.name.eq_ignore_ascii_case("*Model_Space") {
                    model = object.handle;
                } else if block.layout_handle.is_none() && !block.common.name.to_ascii_lowercase().starts_with("*paper_space") {
                    records.push((object.handle, block));
                }
            }
            _ => {}
        }
    }
    let shown = match drawing.objects.iter().find(|object| object.handle == space).and_then(|object| object.body.as_ref()) {
        Some(DwgLogicalObjectBody::Layout(layout)) => layout.block_header_handle,
        _ => model,
    };
    let mut taken: HashSet<String> = HashSet::new();
    for &(handle, block) in &records {
        let mut name = block.common.name.clone();
        if !taken.insert(name.to_lowercase()) || (name.starts_with('*') && name.len() == 2) {
            name = format!("{name}{handle:X}");
            taken.insert(name.to_lowercase());
        }
        writer.names.insert(handle, name);
    }
    let [model_record, paper_record] = [writer.fresh(), writer.fresh()];
    for &(handle, block) in &records {
        let record = writer.fresh();
        let inner = DwgScene::build(drawing, &snapshot.header, DwgSpace::Layout(handle));
        let mut body = Pairs::default();
        for member in writer.members(handle) { writer.entity(&mut body, record, member, &inner); }
        let name = writer.names[&handle].clone();
        writer.blocks.push(Block { record, anonymous: name.starts_with('*'), name, base: block.base_point, body: body.0 });
    }
    let mut entities = Pairs::default();
    for member in writer.members(shown) { writer.entity(&mut entities, model_record, member, scene); }

    let mut tables = Pairs::default();
    let owner = writer.fresh();
    let view = writer.fresh();
    table(&mut tables, "VPORT", owner, 1, |out| {
        record(out, "VPORT", "AcDbViewportTableRecord", view, owner, "*Active");
        out.put(70, 0);
        let bounds = scene.bounds().unwrap_or([0.0, 0.0, 1.0, 1.0]);
        out.put(10, 0);
        out.put(20, 0);
        out.put(11, 1);
        out.put(21, 1);
        out.number(12, (bounds[0] + bounds[2]) / 2.0);
        out.number(22, (bounds[1] + bounds[3]) / 2.0);
        out.number(40, (bounds[3] - bounds[1]).max(1.0));
        out.number(41, ((bounds[2] - bounds[0]) / (bounds[3] - bounds[1]).max(1e-9)).max(1e-3));
    });
    let mut linetypes: Vec<&DwgLinetypeTableRecord> = writer.linetypes.values().copied().filter(|linetype| !["bylayer", "byblock", "continuous"].contains(&linetype.common.name.to_ascii_lowercase().as_str())).collect();
    linetypes.sort_by(|a, b| a.common.name.cmp(&b.common.name));
    let owner = writer.fresh();
    let handles: Vec<u64> = (0..linetypes.len() + 3).map(|_| writer.fresh()).collect();
    table(&mut tables, "LTYPE", owner, handles.len(), |out| {
        let basic = ["ByBlock", "ByLayer", "Continuous"].map(|name| (name, "", Vec::new()));
        let named = linetypes.iter().map(|linetype| (linetype.common.name.as_str(), linetype.description.as_str(), linetype.dashes.iter().map(|dash| dash.length).collect::<Vec<f64>>()));
        for ((name, description, dashes), &handle) in basic.into_iter().chain(named).zip(&handles) {
            record(out, "LTYPE", "AcDbLinetypeTableRecord", handle, owner, name);
            out.put(70, 0);
            out.text(3, description);
            out.put(72, 65);
            out.put(73, dashes.len());
            out.number(40, dashes.iter().map(|dash| dash.abs()).sum());
            for dash in dashes {
                out.number(49, dash);
                out.put(74, 0);
            }
        }
    });
    let mut layers: Vec<&DwgLayerTableRecord> = writer.layers.values().copied().collect();
    layers.sort_by(|a, b| a.common.name.cmp(&b.common.name));
    let owner = writer.fresh();
    let handles: Vec<u64> = (0..layers.len()).map(|_| writer.fresh()).collect();
    table(&mut tables, "LAYER", owner, layers.len(), |out| {
        for (layer, &handle) in layers.iter().zip(&handles) {
            record(out, "LAYER", "AcDbLayerTableRecord", handle, owner, &layer.common.name);
            out.put(70, u8::from(layer.frozen) | u8::from(layer.locked) << 2);
            let (index, rgb) = match layer.color.value {
                DwgComplexColorValue::ByColor { red, green, blue } => (7, Some(u32::from(red) << 16 | u32::from(green) << 8 | u32::from(blue))),
                DwgComplexColorValue::ByAci { index } => (index, None),
                _ => (layer.color.index, None),
            };
            let index = i32::from(if (1..=255).contains(&index) { index } else { 7 });
            out.put(62, if layer.off { -index } else { index });
            if let Some(rgb) = rgb { out.put(420, rgb); }
            out.put(6, layer.linetype_handle.and_then(|handle| writer.linetypes.get(&handle)).map_or("Continuous", |linetype| linetype.common.name.as_str()));
            out.put(290, u8::from(layer.plottable));
        }
    });
    let owner = writer.fresh();
    let style = writer.fresh();
    table(&mut tables, "STYLE", owner, 1, |out| {
        record(out, "STYLE", "AcDbTextStyleTableRecord", style, owner, "Standard");
        for (code, value) in [(70, "0"), (40, "0"), (41, "1"), (50, "0"), (71, "0"), (42, "2.5"), (3, "txt"), (4, "")] { out.put(code, value); }
    });
    for name in ["VIEW", "UCS"] {
        let owner = writer.fresh();
        table(&mut tables, name, owner, 0, |_| {});
    }
    let owner = writer.fresh();
    let application = writer.fresh();
    table(&mut tables, "APPID", owner, 1, |out| {
        record(out, "APPID", "AcDbRegAppTableRecord", application, owner, "ACAD");
        out.put(70, 0);
    });
    let owner = writer.fresh();
    let dimension_style = writer.fresh();
    table(&mut tables, "DIMSTYLE", owner, 1, |out| {
        record(out, "DIMSTYLE", "AcDbDimStyleTableRecord", dimension_style, owner, "Standard");
        out.put(70, 0);
    });
    let block_table = writer.fresh();
    let spaces = [(model_record, "*Model_Space"), (paper_record, "*Paper_Space")];
    table(&mut tables, "BLOCK_RECORD", block_table, writer.blocks.len() + 2, |out| {
        for (handle, name) in spaces.into_iter().chain(writer.blocks.iter().map(|block| (block.record, block.name.as_str()))) {
            record(out, "BLOCK_RECORD", "AcDbBlockTableRecord", handle, block_table, name);
        }
    });

    let mut blocks = Pairs::default();
    let empty = |record: u64, name: &str| Block { record, name: name.into(), base: [0.0; 3], anonymous: false, body: String::new() };
    let listed: Vec<Block> = spaces.map(|(record, name)| empty(record, name)).into_iter().chain(std::mem::take(&mut writer.blocks)).collect();
    for block in listed {
        let [begin, end] = [writer.fresh(), writer.fresh()];
        blocks.put(0, "BLOCK");
        blocks.put(5, format_args!("{begin:X}"));
        blocks.put(330, format_args!("{:X}", block.record));
        blocks.put(100, "AcDbEntity");
        blocks.put(8, "0");
        blocks.put(100, "AcDbBlockBegin");
        blocks.put(2, &block.name);
        blocks.put(70, u8::from(block.anonymous));
        blocks.point(10, block.base);
        blocks.put(3, &block.name);
        blocks.put(1, "");
        blocks.0.push_str(&block.body);
        blocks.put(0, "ENDBLK");
        blocks.put(5, format_args!("{end:X}"));
        blocks.put(330, format_args!("{:X}", block.record));
        blocks.put(100, "AcDbEntity");
        blocks.put(8, "0");
        blocks.put(100, "AcDbBlockEnd");
    }

    let [root, groups] = [writer.fresh(), writer.fresh()];
    let seed = writer.fresh();
    let mut out = Pairs::default();
    section(&mut out, "HEADER", |out| {
        for (name, code, value) in [("$ACADVER", 1, "AC1021".to_string()), ("$DWGCODEPAGE", 3, "ANSI_1252".to_string()), ("$HANDSEED", 5, format!("{seed:X}"))] {
            out.put(9, name);
            out.put(code, value);
        }
    });
    section(&mut out, "CLASSES", |_| {});
    section(&mut out, "TABLES", |out| out.0.push_str(&tables.0));
    section(&mut out, "BLOCKS", |out| out.0.push_str(&blocks.0));
    section(&mut out, "ENTITIES", |out| out.0.push_str(&entities.0));
    section(&mut out, "OBJECTS", |out| {
        out.put(0, "DICTIONARY");
        out.put(5, format_args!("{root:X}"));
        out.put(330, 0);
        out.put(100, "AcDbDictionary");
        out.put(281, 1);
        out.put(3, "ACAD_GROUP");
        out.put(350, format_args!("{groups:X}"));
        out.put(0, "DICTIONARY");
        out.put(5, format_args!("{groups:X}"));
        out.put(330, format_args!("{root:X}"));
        out.put(100, "AcDbDictionary");
        out.put(281, 1);
    });
    out.put(0, "EOF");
    out.0
}
