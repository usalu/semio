//! 🛤️ Typed io-graph edges between `s.gis.gismap` and the semio `drawing` and `table` hubs.
//!
//! The map's coordinate reference system is CRS84 (WGS 84 longitude, latitude, degrees). The drawing hub is a y-down page,
//! the map is north up: the `gis-features` layer keeps every coordinate as `(lon, lat)` minus the origin named in the layer
//! name, and its root transform alone scales, flips and offsets them onto the page, so a consumer with 32 bit floats still
//! sees small numbers. The table hub carries geometry as WKT in the `wkt_crs84` column.

use crate::standards::v1::subsets::any::map_composition::gis_map_snapshot_with_derived_children;
use crate::{GisMapSnapshot, MapFeature};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_framework_value::{DslValue, ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioPoint3, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{circle_normal_form, compose_affine, flatten_segments, semio_transform_affine};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::{SemioTableCellKind, SemioTableColumn, SemioTableRow, SemioTableSnapshot};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;
use serde_json::{Map, Value};
use std::sync::OnceLock;

/// 🏷️ The native gismap dialect of every edge here.
pub const NATIVE: Dialect = Dialect { artifact_kind: "s.gis.gismap", standard: StandardId("1"), subset: SubsetId::ANY };
/// 🖊️ The semio drawing hub.
pub const DRAWING: Dialect = hub_dialect("drawing");
/// 📊️ The semio table hub.
pub const TABLE: Dialect = hub_dialect("table");
/// 🗺️ The id of the drawing layer that holds georeferenced map features.
pub const GIS_LAYER: &str = "gis-features";
const LAYER_NAME: &str = "CRS84 origin=";
const POINT_STYLE: &str = "gis-point";
const LINE_STYLE: &str = "gis-line";
const PAGE_EXTENT: f64 = 1000.0;
const PAGE_PAD: f64 = 32.0;
const COLUMNS: [&str; 4] = ["family", "id", "wkt_crs84", "properties"];
const FAMILIES: [&str; 3] = ["position", "route", "region"];

/// 🪆️ A semio hub dialect.
pub const fn hub_dialect(subset: &'static str) -> Dialect {
    Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId(subset) }
}

/// ⚠️ One typed report of information an edge dropped or assumed.
pub fn warning(code: &'static str, message: impl Into<String>) -> Diagnostic {
    Diagnostic { severity: Severity::Warning, ..Diagnostic::error(code, TextSpan::at(1, 1), message) }
}

/// 🚫️ A refused hop.
pub fn invalid(message: impl Into<String>) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message.into()))
}

/// 📦️ The hub snapshot a payload packs.
pub fn unpack<S: pack::snapshot::ArtifactPack>(payload: &IoPayload) -> Result<S, IoError> {
    let IoPayload::Binary(bytes) = payload else { return Err(invalid("a hub payload is a binary snapshot pack")) };
    S::decode_pack(bytes).map_err(|error| invalid(error.to_string()))
}

fn members(feature: &MapFeature) -> Map<String, Value> {
    match Value::from(&feature.data) {
        Value::Object(members) => members,
        other => Map::from_iter([("value".to_string(), other)]),
    }
}

fn vertex(value: &Value) -> Option<Vec<f64>> {
    let items = value.as_array()?;
    let numbers: Vec<f64> = items.iter().filter_map(Value::as_f64).filter(|number| number.is_finite()).collect();
    (numbers.len() == items.len() && (2..=3).contains(&numbers.len())).then_some(numbers)
}

fn chain(value: &Value) -> Option<Vec<Vec<f64>>> {
    let points: Vec<Vec<f64>> = value.as_array()?.iter().map(vertex).collect::<Option<_>>()?;
    let dimension = points.first()?.len();
    points.iter().all(|point| point.len() == dimension).then_some(points)
}

/// 📐️ A feature's geometry: the vertex chains of a position (one vertex), a route (one chain) or a region (ring, holes),
/// with the payload members they were read from.
struct Shape {
    chains: Vec<Vec<Vec<f64>>>,
    consumed: Vec<&'static str>,
}

fn shape(family: usize, payload: &Map<String, Value>) -> Option<Shape> {
    if family == 0 {
        let mut point = vec![payload.get("lon")?.as_f64()?, payload.get("lat")?.as_f64()?];
        let mut consumed = vec!["lon", "lat"];
        if let Some(alt) = payload.get("alt").and_then(Value::as_f64) {
            point.push(alt);
            consumed.push("alt");
        }
        return Some(Shape { chains: vec![vec![point]], consumed });
    }
    let key = if family == 2 && payload.contains_key("ring") { "ring" } else { "points" };
    let mut chains = vec![chain(payload.get(key)?)?];
    let mut consumed = vec![key];
    if family == 2 {
        let holes = payload.get("holes").and_then(Value::as_array).and_then(|holes| holes.iter().map(chain).collect::<Option<Vec<_>>>());
        if let Some(holes) = holes.filter(|holes| !holes.is_empty() && holes.iter().all(|hole| hole[0].len() == chains[0][0].len())) {
            chains.extend(holes);
            consumed.push("holes");
        }
    }
    Some(Shape { chains, consumed })
}

fn features(snapshot: &GisMapSnapshot) -> [&[MapFeature]; 3] {
    [&snapshot.positions, &snapshot.routes, &snapshot.regions]
}

fn family_mut(snapshot: &mut GisMapSnapshot, family: usize) -> &mut Vec<MapFeature> {
    match family {
        0 => &mut snapshot.positions,
        1 => &mut snapshot.routes,
        _ => &mut snapshot.regions,
    }
}

fn map_feature(id: String, mut payload: Map<String, Value>) -> MapFeature {
    payload.entry("id").or_insert_with(|| Value::String(id.clone()));
    MapFeature { id, data: DslValue::from(Value::Object(payload)) }
}

//#region 🖊️Drawing
/// 🖊️ The map as a north-up page drawing that keeps its CRS84 coordinates. Feature ids, properties and altitudes have no
/// place in a drawing and are reported.
pub fn map_to_drawing(snapshot: &GisMapSnapshot) -> IoOutcome<SemioDrawingSnapshot> {
    let mut diagnostics = Vec::new();
    let mut shapes: Vec<(usize, Shape)> = Vec::new();
    let (mut properties, mut altitudes, mut without) = (0usize, 0usize, 0usize);
    for (family, list) in features(snapshot).into_iter().enumerate() {
        for feature in list {
            let payload = members(feature);
            let Some(shape) = shape(family, &payload) else {
                without += 1;
                continue;
            };
            properties += usize::from(payload.keys().any(|key| key != "id" && !shape.consumed.contains(&key.as_str())));
            altitudes += usize::from(shape.chains.iter().flatten().any(|point| point.len() == 3));
            shapes.push((family, shape));
        }
    }
    let count = features(snapshot).iter().map(|list| list.len()).sum::<usize>();
    if count > 0 {
        diagnostics.push(warning("gis.drawing.identity", format!("a drawing carries no feature ids; {count} ids dropped")));
    }
    for (number, code, what) in [(properties, "gis.drawing.properties", "features lost their properties"), (altitudes, "gis.drawing.altitude", "features lost their altitude"), (without, "gis.drawing.geometry", "features without geometry were dropped")] {
        if number > 0 {
            diagnostics.push(warning(code, format!("{number} {what}")));
        }
    }
    if snapshot.image.is_some() {
        diagnostics.push(warning("gis.drawing.image", "the map image child was dropped"));
    }
    let points = || shapes.iter().flat_map(|(_, shape)| shape.chains.iter().flatten());
    let low = |axis: usize| points().map(|point| point[axis]).fold(f64::INFINITY, f64::min);
    let high = |axis: usize| points().map(|point| point[axis]).fold(f64::NEG_INFINITY, f64::max);
    let [west, south, east, north] = if shapes.is_empty() { [0.0; 4] } else { [low(0), low(1), high(0), high(1)] };
    let extent = (east - west).max(north - south);
    let scale = if extent > 0.0 { PAGE_EXTENT / extent } else { 1.0e5 };
    let local = |point: &[f64]| SemioPoint2 { x: point[0] - west, y: point[1] - south };
    let path = |points: &[Vec<f64>], closed: bool| {
        let mut segments: Vec<PathSegment> = points.iter().enumerate().map(|(index, point)| if index == 0 { PathSegment::MoveTo { to: local(point) } } else { PathSegment::LineTo { to: local(point) } }).collect();
        if closed {
            segments.push(PathSegment::Close);
        }
        segments
    };
    let radius = 6.0 / scale;
    let children = shapes
        .iter()
        .map(|(family, shape)| {
            if *family == 0 {
                let at = local(&shape.chains[0][0]);
                let arc = |x: f64| PathSegment::ArcTo { rx: radius, ry: radius, x_rotation: 0.0, large_arc: false, sweep: true, to: SemioPoint2 { x, y: 0.0 } };
                let marker = DrawNode::Path { segments: vec![PathSegment::MoveTo { to: SemioPoint2 { x: radius, y: 0.0 } }, arc(-radius), arc(radius), PathSegment::Close], style: Some(POINT_STYLE.into()) };
                DrawNode::Group { transform: SemioTransform { translation: SemioPoint3 { x: at.x, y: at.y, z: 0.0 }, ..SemioTransform::identity() }, children: vec![marker] }
            } else {
                DrawNode::Path { segments: shape.chains.iter().flat_map(|chain| path(chain, *family == 2)).collect(), style: Some(LINE_STYLE.into()) }
            }
        })
        .collect();
    let page = SemioTransform { translation: SemioPoint3 { x: PAGE_PAD, y: PAGE_PAD + (north - south) * scale, z: 0.0 }, scale: SemioPoint3 { x: scale, y: -scale, z: 1.0 }, ..SemioTransform::identity() };
    let drawing = SemioDrawingSnapshot {
        canvas: DrawCanvas { width: (east - west) * scale + 2.0 * PAGE_PAD, height: (north - south) * scale + 2.0 * PAGE_PAD, background: None },
        styles: vec![
            DrawStyle { name: POINT_STYLE.into(), fill: Some(SemioRgba { r: 0.145, g: 0.388, b: 0.922, a: 1.0 }), stroke: None, stroke_width: None, opacity: None, paint: None },
            DrawStyle { name: LINE_STYLE.into(), fill: None, stroke: Some(SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }), stroke_width: Some(1.0 / scale), opacity: None, paint: None },
        ],
        layers: vec![DrawLayer { id: GIS_LAYER.into(), name: format!("{LAYER_NAME}{west},{south}"), visible: true, root: DrawNode::Group { transform: page, children } }],
        ..SemioDrawingSnapshot::default()
    };
    IoOutcome { value: drawing, diagnostics }
}

#[derive(Default)]
struct Reading {
    map: GisMapSnapshot,
    ignored: usize,
    curves: usize,
}

impl Reading {
    fn push(&mut self, family: usize, payload: Map<String, Value>) {
        let list = family_mut(&mut self.map, family);
        let id = format!("{}-{}", FAMILIES[family], list.len());
        list.push(map_feature(id, payload));
    }

    fn walk(&mut self, node: &DrawNode, matrix: [f64; 6]) {
        let apply = |p: [f64; 2]| [matrix[0] * p[0] + matrix[2] * p[1] + matrix[4], matrix[1] * p[0] + matrix[3] * p[1] + matrix[5]];
        match node {
            DrawNode::Group { transform, children } => {
                let inner = compose_affine(&matrix, &semio_transform_affine(transform));
                children.iter().for_each(|child| self.walk(child, inner));
            }
            DrawNode::Path { segments, .. } => {
                if let Some((centre, _)) = circle_normal_form(segments) {
                    let [lon, lat] = apply(centre);
                    self.push(0, Map::from_iter([("lon".to_string(), Value::from(lon)), ("lat".to_string(), Value::from(lat))]));
                    return;
                }
                self.curves += usize::from(segments.iter().any(|segment| !matches!(segment, PathSegment::MoveTo { .. } | PathSegment::LineTo { .. } | PathSegment::Close)));
                let mut rings = Vec::new();
                for (points, closed) in flatten_segments(segments, 1.0) {
                    let mut points: Vec<[f64; 2]> = points.into_iter().map(apply).collect();
                    if closed {
                        if points.len() > 1 && points.first() == points.last() {
                            points.pop();
                        }
                        rings.push(Value::from(points.into_iter().map(|p| p.to_vec()).collect::<Vec<_>>()));
                    } else {
                        self.push(1, Map::from_iter([("points".to_string(), Value::from(points.into_iter().map(|p| p.to_vec()).collect::<Vec<_>>()))]));
                    }
                }
                if !rings.is_empty() {
                    let ring = rings.remove(0);
                    let mut payload = Map::from_iter([("ring".to_string(), ring)]);
                    if !rings.is_empty() {
                        payload.insert("holes".into(), Value::Array(rings));
                    }
                    self.push(2, payload);
                }
            }
            DrawNode::Text { .. } | DrawNode::Image { .. } => self.ignored += 1,
        }
    }
}

/// 📥️ The map a drawing shows. A `gis-features` layer is read in its own CRS84 coordinates; any other geometry has no
/// georeference, so its page units are read as `lon = x`, `lat = canvas height - y`, and refused outside the CRS84 range.
pub fn drawing_to_map(drawing: &SemioDrawingSnapshot) -> Result<IoOutcome<GisMapSnapshot>, IoError> {
    let mut reading = Reading::default();
    let mut foreign = false;
    for layer in &drawing.layers {
        let origin = (layer.id == GIS_LAYER)
            .then(|| layer.name.strip_prefix(LAYER_NAME)?.split_once(','))
            .flatten()
            .and_then(|(west, south)| Some([west.parse::<f64>().ok()?, south.parse::<f64>().ok()?]));
        match (origin, &layer.root) {
            (Some([west, south]), DrawNode::Group { children, .. }) => children.iter().for_each(|child| reading.walk(child, [1.0, 0.0, 0.0, 1.0, west, south])),
            _ => {
                foreign = true;
                reading.walk(&layer.root, [1.0, 0.0, 0.0, -1.0, 0.0, drawing.canvas.height]);
            }
        }
    }
    let outside = features(&reading.map).iter().enumerate().flat_map(|(family, list)| list.iter().map(move |feature| shape(family, &members(feature)))).flatten().any(|shape| shape.chains.iter().flatten().any(|point| !(-180.0..=180.0).contains(&point[0]) || !(-90.0..=90.0).contains(&point[1])));
    if outside {
        return Err(invalid("the drawing has coordinates outside CRS84 and no georeference; a gismap cannot be made from it without one"));
    }
    let mut diagnostics = vec![warning("gis.drawing.identity", "a drawing carries no feature ids or properties; ids were numbered")];
    if foreign {
        diagnostics.push(warning("gis.drawing.crs", "the drawing names no coordinate reference system; page units were read as CRS84 degrees with north up"));
    }
    if reading.ignored > 0 {
        diagnostics.push(warning("gis.drawing.content", format!("{} text or image nodes carry no map feature and were dropped", reading.ignored)));
    }
    if reading.curves > 0 {
        diagnostics.push(warning("gis.drawing.curves", format!("{} curved paths were approximated by straight segments", reading.curves)));
    }
    Ok(IoOutcome { value: gis_map_snapshot_with_derived_children(reading.map), diagnostics })
}
//#endregion 🖊️Drawing

//#region 📊️Table
fn wkt_points(points: &[Vec<f64>], close: bool) -> String {
    let closing = points.first().filter(|first| close && points.last() != Some(first));
    points.iter().chain(closing).map(|point| point.iter().map(f64::to_string).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(", ")
}

fn wkt(family: usize, shape: &Shape) -> String {
    let z = if shape.chains[0][0].len() == 3 { " Z" } else { "" };
    match family {
        0 => format!("POINT{z} ({})", wkt_points(&shape.chains[0], false)),
        1 => format!("LINESTRING{z} ({})", wkt_points(&shape.chains[0], false)),
        _ => format!("POLYGON{z} ({})", shape.chains.iter().map(|ring| format!("({})", wkt_points(ring, true))).collect::<Vec<_>>().join(", ")),
    }
}

/// 📊️ One row per feature: family, id, WKT geometry in CRS84 and the remaining payload as JSON.
pub fn map_to_table(snapshot: &GisMapSnapshot) -> IoOutcome<SemioTableSnapshot> {
    let text = |value: String| SemioValue::Str { value };
    let mut rows = Vec::new();
    for (family, list) in features(snapshot).into_iter().enumerate() {
        for feature in list {
            let mut payload = members(feature);
            let geometry = shape(family, &payload).map(|shape| {
                shape.consumed.iter().for_each(|key| {
                    payload.remove(*key);
                });
                wkt(family, &shape)
            });
            if payload.get("id").and_then(Value::as_str) == Some(feature.id.as_str()) {
                payload.remove("id");
            }
            rows.push(SemioTableRow { cells: vec![text(FAMILIES[family].into()), text(feature.id.clone()), text(geometry.unwrap_or_default()), text(Value::Object(payload).to_string())] });
        }
    }
    let columns = COLUMNS.iter().map(|name| SemioTableColumn { name: (*name).into(), kind: SemioTableCellKind::Str }).collect();
    let diagnostics = snapshot.image.iter().map(|_| warning("gis.table.image", "the map image child was dropped")).collect();
    IoOutcome { value: SemioTableSnapshot { columns, rows, ..SemioTableSnapshot::default() }, diagnostics }
}

fn wkt_chain(text: &str) -> Option<Vec<Vec<f64>>> {
    text.split(',').map(|point| point.split_whitespace().map(|number| number.parse::<f64>().ok().filter(|number| number.is_finite())).collect::<Option<Vec<_>>>().filter(|numbers| (2..=3).contains(&numbers.len()))).collect()
}

/// 📐️ The family and payload members of one `POINT`, `LINESTRING` or `POLYGON` text.
fn parse_wkt(text: &str) -> Option<(usize, Map<String, Value>)> {
    let text = text.trim();
    let open = text.find('(')?;
    let mut head = text[..open].split_whitespace();
    let family = match head.next()?.to_ascii_uppercase().as_str() {
        "POINT" => 0,
        "LINESTRING" => 1,
        "POLYGON" => 2,
        _ => return None,
    };
    let body = text[open + 1..].strip_suffix(')')?.trim();
    let mut payload = Map::new();
    match family {
        0 => {
            let point = wkt_chain(body)?;
            let [point] = point.as_slice() else { return None };
            for (name, number) in ["lon", "lat", "alt"].iter().zip(point) {
                payload.insert((*name).into(), Value::from(*number));
            }
        }
        1 => {
            payload.insert("points".into(), Value::from(wkt_chain(body)?));
        }
        _ => {
            let mut rings = Vec::new();
            for part in body.split(')').map(|part| part.trim_start_matches([',', ' '])).filter(|part| !part.is_empty()) {
                let mut ring = wkt_chain(part.strip_prefix('(')?)?;
                if ring.len() > 1 && ring.first() == ring.last() {
                    ring.pop();
                }
                rings.push(Value::from(ring));
            }
            if rings.is_empty() {
                return None;
            }
            payload.insert("ring".into(), rings.remove(0));
            if !rings.is_empty() {
                payload.insert("holes".into(), Value::Array(rings));
            }
        }
    }
    Some((family, payload))
}

fn cell_value(cell: &SemioValue) -> Value {
    match cell {
        SemioValue::Bool { value } => Value::Bool(*value),
        SemioValue::Int { lexeme } | SemioValue::Float { lexeme } => serde_json::from_str(lexeme).unwrap_or_else(|_| Value::String(lexeme.clone())),
        SemioValue::Str { value } => Value::String(value.clone()),
        _ => Value::Null,
    }
}

/// 📥️ The map a table lists: rows with a `wkt_crs84` geometry, or with `lon` and `lat` columns as positions. Other columns
/// become feature properties.
pub fn table_to_map(table: &SemioTableSnapshot) -> Result<IoOutcome<GisMapSnapshot>, IoError> {
    let column = |name: &str| table.columns.iter().position(|column| column.name == name);
    let (geometry, family, id, properties) = (column(COLUMNS[2]), column(COLUMNS[0]), column(COLUMNS[1]), column(COLUMNS[3]));
    let coordinates = column("lon").zip(column("lat"));
    if geometry.is_none() && coordinates.is_none() {
        return Err(invalid("a gismap table needs a `wkt_crs84` column or `lon` and `lat` columns"));
    }
    let mut map = GisMapSnapshot::default();
    let mut diagnostics = Vec::new();
    if geometry.is_none() {
        diagnostics.push(warning("gis.table.crs", "the table names no coordinate reference system; `lon` and `lat` were read as CRS84"));
    }
    for (index, row) in table.rows.iter().enumerate() {
        let cell = |at: Option<usize>| at.and_then(|at| row.cells.get(at)).map(cell_value).unwrap_or(Value::Null);
        let refused = |what: &str| invalid(format!("row {}: {what}", index + 1));
        let mut payload = match properties {
            Some(_) => serde_json::from_str::<Map<String, Value>>(cell(properties).as_str().unwrap_or("{}")).map_err(|_| refused("`properties` is not a JSON object"))?,
            None => Map::new(),
        };
        for (at, declared) in table.columns.iter().enumerate() {
            let taken = [geometry, family, id, properties].contains(&Some(at)) || geometry.is_none() && ["lon", "lat", "alt"].contains(&declared.name.as_str());
            let value = cell(Some(at));
            if !taken && !value.is_null() {
                payload.insert(declared.name.clone(), value);
            }
        }
        let declared = cell(family).as_str().map(|name| FAMILIES.iter().position(|known| *known == name).ok_or_else(|| refused("unknown `family`"))).transpose()?;
        let kind = match geometry {
            Some(_) => match cell(geometry).as_str().filter(|text| !text.is_empty()) {
                Some(text) => {
                    let (kind, members) = parse_wkt(text).ok_or_else(|| refused("`wkt_crs84` is not a POINT, LINESTRING or POLYGON"))?;
                    if declared.is_some_and(|declared| declared != kind) {
                        return Err(refused("`family` does not match the geometry"));
                    }
                    payload.extend(members);
                    kind
                }
                None => declared.ok_or_else(|| refused("neither geometry nor `family`"))?,
            },
            None => {
                let (lon, lat) = coordinates.ok_or_else(|| refused("no coordinates"))?;
                for (name, at) in [("lon", Some(lon)), ("lat", Some(lat)), ("alt", column("alt"))] {
                    let value = cell(at);
                    let number = value.as_f64().or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()));
                    match number {
                        Some(number) => {
                            payload.insert(name.into(), Value::from(number));
                        }
                        None if name != "alt" => return Err(refused("`lon` and `lat` must be numbers")),
                        None => {}
                    }
                }
                0
            }
        };
        let id = cell(id).as_str().map(str::to_owned).unwrap_or_else(|| format!("{}-{}", FAMILIES[kind], family_mut(&mut map, kind).len()));
        family_mut(&mut map, kind).push(map_feature(id, payload));
    }
    Ok(IoOutcome { value: gis_map_snapshot_with_derived_children(map), diagnostics })
}
//#endregion 📊️Table

//#region 🛤️Entries
/// 🖊️ The drawing edges.
pub struct DrawingHub;
impl Serializer<GisMapSnapshot> for DrawingHub {
    const INTO: Dialect = DRAWING;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &GisMapSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let outcome = map_to_drawing(from);
        Ok(IoOutcome { value: IoPayload::Binary(<SemioDrawingSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&outcome.value)), diagnostics: outcome.diagnostics })
    }
}
impl Deserializer<GisMapSnapshot> for DrawingHub {
    const FROM: Dialect = DRAWING;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<GisMapSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        drawing_to_map(&unpack(payload)?)
    }
}

/// 📊️ The table edges.
pub struct TableHub;
impl Serializer<GisMapSnapshot> for TableHub {
    const INTO: Dialect = TABLE;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &GisMapSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let outcome = map_to_table(from);
        Ok(IoOutcome { value: IoPayload::Binary(<SemioTableSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&outcome.value)), diagnostics: outcome.diagnostics })
    }
}
impl Deserializer<GisMapSnapshot> for TableHub {
    const FROM: Dialect = TABLE;
    const FIDELITY: IoFidelity = IoFidelity::Semantic;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<GisMapSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        table_to_map(&unpack(payload)?)
    }
}

/// 🧾️ The gismap hub edges, built once.
pub fn entries() -> &'static [IoEntry] {
    static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| vec![deserializer_entry::<GisMapSnapshot, DrawingHub>(NATIVE), deserializer_entry::<GisMapSnapshot, TableHub>(NATIVE), serializer_entry::<GisMapSnapshot, DrawingHub>(NATIVE), serializer_entry::<GisMapSnapshot, TableHub>(NATIVE)]).as_slice()
}
//#endregion 🛤️Entries

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
