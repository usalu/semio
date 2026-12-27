//! 🧬️ The entities added by R13 and later, and what reading and writing R13+ files needs around them: the canonical group codes of each new
//! entity (one form shared by the file, diff, mutation and SQLite codecs), subclass markers, record order and `\U+XXXX` characters.
//! [DXF reference](https://help.autodesk.com/view/OARX/2024/ENU/?guid=GUID-235B22E0-A567-4CF6-92D3-38A2306D73F3)

use crate::standards::v_r12::subsets::any::schema::snapshot::*;

pub(crate) type Codes = Vec<(i32, DxfValue)>;

fn double(value: f64) -> DxfValue {
    DxfValue::Double { value }
}

fn integer(value: i64) -> DxfValue {
    DxfValue::Int { value }
}

fn string(value: impl Into<String>) -> DxfValue {
    DxfValue::Str { value: value.into() }
}

fn marker(name: &str) -> (i32, DxfValue) {
    (100, string(name))
}

pub(crate) fn number(value: &DxfValue) -> f64 {
    match value {
        DxfValue::Double { value } => *value,
        DxfValue::Int { value } => *value as f64,
        DxfValue::Str { value } => value.trim().parse().unwrap_or(0.0),
        DxfValue::Point { value } => value[0],
    }
}

fn whole(value: &DxfValue) -> i64 {
    number(value) as i64
}

fn words(value: &DxfValue) -> String {
    match value {
        DxfValue::Str { value } => value.clone(),
        DxfValue::Int { value } => value.to_string(),
        other => number(other).to_string(),
    }
}

fn point(codes: &mut Codes, at: usize, [x, y, z]: [f64; 3]) {
    let at = at as i32;
    codes.extend([(10 + at, double(x)), (20 + at, double(y)), (30 + at, double(z))]);
}

//#region 🔖️RecordOrder
const COMMON: [i32; 13] = [6, 8, 48, 60, 62, 67, 347, 370, 390, 410, 420, 430, 440];

/// 🗃️ The retained codes of one record, split into handle and owner codes, common entity codes, subclass codes and extended data.
pub(crate) fn split_record(codes: &[(i32, DxfValue)]) -> [Codes; 4] {
    let mut parts: [Codes; 4] = Default::default();
    let mut group = false;
    for (code, value) in codes {
        let part = if *code >= 1000 || !parts[3].is_empty() {
            3
        } else if *code == 102 {
            group = words(value).starts_with('{');
            0
        } else if group || matches!(*code, 5 | 105 | 330 | 360) {
            0
        } else if COMMON.contains(code) {
            1
        } else {
            2
        };
        parts[part].push((*code, value.clone()));
    }
    parts
}

/// 🧹️ Brings the retained codes of a typed record into record order without its subclass markers, which the writer derives again.
/// A record without markers is kept as it is.
pub(crate) fn normalized(codes: Codes) -> Codes {
    let embedded = codes.iter().position(|(code, _)| *code == 101).unwrap_or(codes.len());
    if !codes[..embedded].iter().any(|(code, _)| *code == 100) {
        return codes;
    }
    let mut head = codes;
    let tail = head.split_off(embedded);
    head.retain(|(code, _)| *code != 100);
    let mut out: Codes = split_record(&head).into_iter().flatten().collect();
    out.extend(tail);
    out
}
//#endregion 🔖️RecordOrder

//#region 🔖️Geometry
/// 📐️ The DXF name, layer, geometry codes (with the subclass markers at their places) and retained codes of a single-record entity;
/// `None` for the multi-record polylines and for [`DxfEntity::Other`].
pub(crate) fn record_parts(entity: &DxfEntity) -> Option<(&'static str, &str, Codes, &[(i32, DxfValue)])> {
    let mut g = Codes::new();
    let (kind, layer, unknown): (&'static str, &String, &Codes) = match entity {
        DxfEntity::Line(e) => {
            g.push(marker("AcDbLine"));
            point(&mut g, 0, e.start);
            point(&mut g, 1, e.end);
            ("LINE", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::Circle(e) => {
            g.push(marker("AcDbCircle"));
            point(&mut g, 0, e.center);
            g.push((40, double(e.radius)));
            ("CIRCLE", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::Arc(e) => {
            g.push(marker("AcDbCircle"));
            point(&mut g, 0, e.center);
            g.extend([(40, double(e.radius)), marker("AcDbArc"), (50, double(e.start_angle)), (51, double(e.end_angle))]);
            ("ARC", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::Text(e) => {
            g.push(marker("AcDbText"));
            point(&mut g, 0, e.position);
            g.extend([(40, double(e.height)), (1, string(&e.value))]);
            ("TEXT", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::Solid(e) => {
            g.push(marker("AcDbTrace"));
            for (at, corner) in e.points.iter().enumerate() {
                point(&mut g, at, *corner);
            }
            ("SOLID", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::Insert(e) => {
            g.extend([marker("AcDbBlockReference"), (2, string(&e.block_name))]);
            point(&mut g, 0, e.position);
            g.extend([(41, double(e.scale[0])), (42, double(e.scale[1])), (43, double(e.scale[2])), (50, double(e.rotation))]);
            ("INSERT", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::LwPolyline(e) => {
            let flags = e.unknown_group_codes.iter().find(|(code, _)| *code == 70).map_or(0, |(_, value)| whole(value));
            g.extend([marker("AcDbPolyline"), (90, integer(e.vertices.len() as i64)), (70, integer(flags & !1 | i64::from(e.closed)))]);
            if e.elevation != 0.0 {
                g.push((38, double(e.elevation)));
            }
            for vertex in &e.vertices {
                g.extend([(10, double(vertex.x)), (20, double(vertex.y))]);
                g.extend(vertex.unknown_group_codes.iter().cloned());
                if vertex.bulge != 0.0 {
                    g.push((42, double(vertex.bulge)));
                }
            }
            ("LWPOLYLINE", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::Ellipse(e) => {
            g.push(marker("AcDbEllipse"));
            point(&mut g, 0, e.center);
            point(&mut g, 1, e.major_axis);
            if e.normal != [0.0, 0.0, 1.0] {
                g.extend([(210, double(e.normal[0])), (220, double(e.normal[1])), (230, double(e.normal[2]))]);
            }
            g.extend([(40, double(e.ratio)), (41, double(e.start_param)), (42, double(e.end_param))]);
            ("ELLIPSE", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::Spline(e) => {
            g.extend([marker("AcDbSpline"), (70, integer(e.flags)), (71, integer(e.degree)), (72, integer(e.knots.len() as i64)), (73, integer(e.control_points.len() as i64)), (74, integer(e.fit_points.len() as i64))]);
            g.extend(e.knots.iter().map(|knot| (40, double(*knot))));
            g.extend(e.weights.iter().map(|weight| (41, double(*weight))));
            for control in &e.control_points {
                point(&mut g, 0, *control);
            }
            for fit in &e.fit_points {
                point(&mut g, 1, *fit);
            }
            ("SPLINE", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::MText(e) => {
            g.push(marker("AcDbMText"));
            point(&mut g, 0, e.position);
            g.extend([(40, double(e.height)), (41, double(e.width))]);
            let text = e.value.replace("\r\n", "\\P").replace(['\n', '\r'], "\\P");
            let mut rest = text.as_str();
            while rest.len() > 250 {
                let cut = (1..=250).rev().find(|at| rest.is_char_boundary(*at)).unwrap_or(rest.len());
                g.push((3, string(&rest[..cut])));
                rest = &rest[cut..];
            }
            g.push((1, string(rest)));
            if e.rotation != 0.0 {
                g.push((50, double(e.rotation)));
            }
            ("MTEXT", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::Face3d(e) => {
            g.push(marker("AcDbFace"));
            for (at, corner) in e.points.iter().enumerate() {
                point(&mut g, at, *corner);
            }
            if e.invisible_edges != 0 {
                g.push((70, integer(e.invisible_edges)));
            }
            ("3DFACE", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::Point(e) => {
            g.push(marker("AcDbPoint"));
            point(&mut g, 0, e.position);
            ("POINT", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::Mesh(e) => {
            g.push(marker("AcDbSubDMesh"));
            let stated = |wanted: i32| e.unknown_group_codes.iter().any(|(code, _)| *code == wanted);
            if !stated(71) {
                g.push((71, integer(2)));
            }
            if !stated(72) {
                g.push((72, integer(0)));
            }
            g.extend([(91, integer(e.subdivision_level)), (92, integer(e.vertices.len() as i64))]);
            for vertex in &e.vertices {
                point(&mut g, 0, *vertex);
            }
            g.push((93, integer(e.faces.iter().map(|face| face.len() as i64 + 1).sum())));
            for face in &e.faces {
                g.push((90, integer(face.len() as i64)));
                g.extend(face.iter().map(|index| (90, integer(*index as i64))));
            }
            g.push((94, integer(e.edges.len() as i64)));
            g.extend(e.edges.iter().flatten().map(|index| (90, integer(*index as i64))));
            g.push((95, integer(e.creases.len() as i64)));
            g.extend(e.creases.iter().map(|crease| (140, double(*crease))));
            g.push((90, integer(0)));
            ("MESH", &e.layer, &e.unknown_group_codes)
        }
        DxfEntity::Polyline(_) | DxfEntity::PolyfaceMesh(_) | DxfEntity::Other(_) => return None,
    };
    Some((kind, layer.as_str(), g, unknown.as_slice()))
}

/// 🧷️ The canonical group codes of an entity added after R12: the layer (8), the retained codes and the geometry. The DXF name is the
/// first part; a polyface mesh is named `POLYFACE`. `None` for the R12 entities and [`DxfEntity::Other`].
pub fn modern_entity_codes(entity: &DxfEntity) -> Option<(&'static str, Codes)> {
    let (kind, geometry, unknown) = match entity {
        DxfEntity::PolyfaceMesh(mesh) => {
            let mut g = Codes::new();
            for vertex in &mesh.vertices {
                g.push((0, string("VERTEX")));
                point(&mut g, 0, *vertex);
            }
            for (at, face) in mesh.faces.iter().enumerate() {
                let hidden = mesh.hidden_edges.get(at).copied().unwrap_or(0);
                g.push((0, string("FACE")));
                g.extend(face.iter().take(4).enumerate().map(|(edge, index)| (71 + edge as i32, integer((*index as i64 + 1) * if hidden >> edge & 1 == 1 { -1 } else { 1 }))));
            }
            ("POLYFACE", g, mesh.unknown_group_codes.as_slice())
        }
        DxfEntity::LwPolyline(_) | DxfEntity::Ellipse(_) | DxfEntity::Spline(_) | DxfEntity::MText(_) | DxfEntity::Face3d(_) | DxfEntity::Point(_) | DxfEntity::Mesh(_) => {
            let (kind, _, mut g, unknown) = record_parts(entity)?;
            g.retain(|(code, _)| *code != 100);
            (kind, g, unknown)
        }
        _ => return None,
    };
    let embedded = unknown.iter().position(|(code, _)| *code == 101).unwrap_or(unknown.len());
    let mut codes = vec![(8, string(entity.layer()))];
    codes.extend_from_slice(&unknown[..embedded]);
    codes.retain(|(code, _)| *code != 70 || kind != "LWPOLYLINE");
    codes.extend(geometry);
    if kind == "LWPOLYLINE" {
        codes.extend(unknown[..embedded].iter().filter(|(code, _)| *code == 70).cloned());
    }
    codes.extend_from_slice(&unknown[embedded..]);
    Some((kind, codes))
}
//#endregion 🔖️Geometry

//#region 🔖️Reading
struct Record {
    layer: String,
    codes: Codes,
    embedded: Codes,
}

fn record(codes: &[(i32, DxfValue)]) -> Record {
    let embedded = codes.iter().position(|(code, _)| *code == 101).unwrap_or(codes.len());
    let mut layer = String::new();
    let mut head = Codes::new();
    for (code, value) in &codes[..embedded] {
        match code {
            8 => layer = words(value),
            100 => {}
            _ => head.push((*code, value.clone())),
        }
    }
    Record { layer, codes: head, embedded: codes[embedded..].to_vec() }
}

fn finish(mut unknown: Codes, embedded: Codes) -> Codes {
    unknown.extend(embedded);
    unknown
}

/// 📍️ Writes `value` into the coordinate `code` names among the points `base`, `base + 1`, … of `points`.
fn coordinate(points: &mut [[f64; 3]], base: i32, code: i32, value: &DxfValue) -> bool {
    let (axis, at) = match code {
        10..=19 => (0, code - 10 - base),
        20..=29 => (1, code - 20 - base),
        30..=39 => (2, code - 30 - base),
        _ => return false,
    };
    let Some(point) = usize::try_from(at).ok().and_then(|at| points.get_mut(at)) else { return false };
    point[axis] = number(value);
    true
}

fn lw_polyline(record: Record) -> DxfEntity {
    let mut e = DxfLwPolyline { layer: record.layer, ..DxfLwPolyline::default() };
    let mut unknown = Codes::new();
    for (code, value) in record.codes {
        match (code, e.vertices.last_mut()) {
            (90, _) => {}
            (70, _) => {
                let flags = whole(&value);
                e.closed = flags & 1 == 1;
                if flags & !1 != 0 {
                    unknown.push((70, integer(flags)));
                }
            }
            (38, _) => e.elevation = number(&value),
            (10, _) => e.vertices.push(DxfLwVertex { x: number(&value), ..DxfLwVertex::default() }),
            (20, Some(vertex)) => vertex.y = number(&value),
            (42, Some(vertex)) => vertex.bulge = number(&value),
            (40 | 41 | 91, Some(vertex)) => vertex.unknown_group_codes.push((code, value)),
            _ => unknown.push((code, value)),
        }
    }
    e.unknown_group_codes = finish(unknown, record.embedded);
    DxfEntity::LwPolyline(e)
}

fn ellipse(record: Record) -> DxfEntity {
    let mut e = DxfEllipse { layer: record.layer, ratio: 1.0, end_param: std::f64::consts::TAU, normal: [0.0, 0.0, 1.0], ..DxfEllipse::default() };
    let mut unknown = Codes::new();
    for (code, value) in record.codes {
        match code {
            10 | 20 | 30 => {
                coordinate(std::slice::from_mut(&mut e.center), 0, code, &value);
            }
            11 | 21 | 31 => {
                coordinate(std::slice::from_mut(&mut e.major_axis), 1, code, &value);
            }
            210 => e.normal[0] = number(&value),
            220 => e.normal[1] = number(&value),
            230 => e.normal[2] = number(&value),
            40 => e.ratio = number(&value),
            41 => e.start_param = number(&value),
            42 => e.end_param = number(&value),
            _ => unknown.push((code, value)),
        }
    }
    e.unknown_group_codes = finish(unknown, record.embedded);
    DxfEntity::Ellipse(e)
}

fn spline(record: Record) -> DxfEntity {
    let mut e = DxfSpline { layer: record.layer, degree: 3, ..DxfSpline::default() };
    let mut unknown = Codes::new();
    for (code, value) in record.codes {
        match code {
            70 => e.flags = whole(&value),
            71 => e.degree = whole(&value),
            72..=74 => {}
            40 => e.knots.push(number(&value)),
            41 => e.weights.push(number(&value)),
            10 => e.control_points.push([number(&value), 0.0, 0.0]),
            11 => e.fit_points.push([number(&value), 0.0, 0.0]),
            20 if !e.control_points.is_empty() => e.control_points.iter_mut().last().into_iter().for_each(|p| p[1] = number(&value)),
            30 if !e.control_points.is_empty() => e.control_points.iter_mut().last().into_iter().for_each(|p| p[2] = number(&value)),
            21 if !e.fit_points.is_empty() => e.fit_points.iter_mut().last().into_iter().for_each(|p| p[1] = number(&value)),
            31 if !e.fit_points.is_empty() => e.fit_points.iter_mut().last().into_iter().for_each(|p| p[2] = number(&value)),
            _ => unknown.push((code, value)),
        }
    }
    e.unknown_group_codes = finish(unknown, record.embedded);
    DxfEntity::Spline(e)
}

fn mtext(record: Record) -> DxfEntity {
    let mut e = DxfMText { layer: record.layer, ..DxfMText::default() };
    let mut unknown = Codes::new();
    for (code, value) in record.codes {
        match code {
            10 | 20 | 30 => {
                coordinate(std::slice::from_mut(&mut e.position), 0, code, &value);
            }
            40 => e.height = number(&value),
            41 => e.width = number(&value),
            50 => e.rotation = number(&value),
            1 | 3 => e.value.push_str(&words(&value)),
            _ => unknown.push((code, value)),
        }
    }
    e.unknown_group_codes = finish(unknown, record.embedded);
    DxfEntity::MText(e)
}

fn face3d(record: Record) -> DxfEntity {
    let mut e = DxfFace3d { layer: record.layer, ..DxfFace3d::default() };
    let mut unknown = Codes::new();
    let mut fourth = false;
    for (code, value) in record.codes {
        fourth |= code == 13;
        match code {
            70 => e.invisible_edges = whole(&value),
            _ if coordinate(&mut e.points, 0, code, &value) => {}
            _ => unknown.push((code, value)),
        }
    }
    if !fourth {
        e.points[3] = e.points[2];
    }
    e.unknown_group_codes = finish(unknown, record.embedded);
    DxfEntity::Face3d(e)
}

fn single_point(record: Record) -> DxfEntity {
    let mut e = DxfPoint { layer: record.layer, ..DxfPoint::default() };
    let mut unknown = Codes::new();
    for (code, value) in record.codes {
        if !coordinate(std::slice::from_mut(&mut e.position), 0, code, &value) {
            unknown.push((code, value));
        }
    }
    e.unknown_group_codes = finish(unknown, record.embedded);
    DxfEntity::Point(e)
}

fn mesh(record: Record) -> DxfEntity {
    let mut e = DxfMesh { layer: record.layer, ..DxfMesh::default() };
    let mut unknown = Codes::new();
    let mut codes = record.codes.into_iter().peekable();
    while let Some((code, value)) = codes.next() {
        match code {
            71 if whole(&value) == 2 => {}
            72 if whole(&value) == 0 => {}
            91 => e.subdivision_level = whole(&value),
            92 if codes.peek().is_none_or(|(next, _)| *next != 310) => {
                for _ in 0..whole(&value) {
                    let mut vertex = [0.0; 3];
                    let Some((10, x)) = codes.next_if(|(next, _)| *next == 10) else { break };
                    vertex[0] = number(&x);
                    while let Some((axis, value)) = codes.next_if(|(next, _)| matches!(next, 20 | 30)) {
                        vertex[usize::from(axis == 30) + 1] = number(&value);
                    }
                    e.vertices.push(vertex);
                }
            }
            93 => {
                let mut left = whole(&value);
                while left > 0 {
                    let Some((_, size)) = codes.next_if(|(next, _)| *next == 90) else { break };
                    let size = whole(&size).max(0);
                    let mut face = Vec::new();
                    while (face.len() as i64) < size {
                        let Some((_, index)) = codes.next_if(|(next, _)| *next == 90) else { break };
                        face.push(whole(&index).max(0) as usize);
                    }
                    left -= size + 1;
                    e.faces.push(face);
                }
            }
            94 => {
                for _ in 0..whole(&value) {
                    let (Some((_, a)), Some((_, b))) = (codes.next_if(|(next, _)| *next == 90), codes.next_if(|(next, _)| *next == 90)) else { break };
                    e.edges.push([whole(&a).max(0) as usize, whole(&b).max(0) as usize]);
                }
            }
            95 => {
                for _ in 0..whole(&value) {
                    let Some((_, crease)) = codes.next_if(|(next, _)| *next == 140) else { break };
                    e.creases.push(number(&crease));
                }
                codes.next_if(|(next, value)| *next == 90 && whole(value) == 0);
            }
            _ => unknown.push((code, value)),
        }
    }
    e.unknown_group_codes = finish(unknown, record.embedded);
    DxfEntity::Mesh(e)
}

/// 🪩️ A polyface mesh from its header codes and, after a `(0, VERTEX|FACE)` separator each, its vertex and face records.
fn polyface(record: Record) -> DxfEntity {
    let mut e = DxfPolyfaceMesh { layer: record.layer, ..DxfPolyfaceMesh::default() };
    let mut unknown = Codes::new();
    let mut face = false;
    let mut part = false;
    for (code, value) in record.codes {
        match code {
            0 => {
                part = true;
                face = words(&value) == "FACE";
                if face {
                    e.faces.push(Vec::new());
                    e.hidden_edges.push(0);
                } else {
                    e.vertices.push([0.0; 3]);
                }
            }
            71..=74 if face => {
                let index = whole(&value);
                if let (true, Some(corners), Some(hidden)) = (index != 0, e.faces.last_mut(), e.hidden_edges.last_mut()) {
                    *hidden |= u32::from(index < 0) << corners.len();
                    corners.push(index.unsigned_abs() as usize - 1);
                }
            }
            10 | 20 | 30 if part && !face => {
                e.vertices.last_mut().into_iter().for_each(|vertex| {
                    coordinate(std::slice::from_mut(vertex), 0, code, &value);
                });
            }
            _ if !part => unknown.push((code, value)),
            _ => {}
        }
    }
    if e.hidden_edges.iter().all(|mask| *mask == 0) {
        e.hidden_edges.clear();
    }
    e.unknown_group_codes = finish(unknown, record.embedded);
    DxfEntity::PolyfaceMesh(e)
}

/// 🧩️ The entity added after R12 that `kind` names, from its canonical group codes (see [`modern_entity_codes`]) or from the codes of
/// its file record; `None` for every other name.
pub fn modern_entity(kind: &str, codes: &[(i32, DxfValue)]) -> Option<DxfEntity> {
    let build: fn(Record) -> DxfEntity = match kind {
        "LWPOLYLINE" => lw_polyline,
        "ELLIPSE" => ellipse,
        "SPLINE" => spline,
        "MTEXT" => mtext,
        "3DFACE" => face3d,
        "POINT" => single_point,
        "MESH" => mesh,
        "POLYFACE" => polyface,
        _ => return None,
    };
    Some(build(record(codes)))
}
//#endregion 🔖️Reading

//#region 🔖️Version
/// 🔢️ The `$ACADVER` a header states.
pub(crate) fn version(header: &[DxfHeaderVar]) -> Option<&str> {
    header.iter().find(|var| var.name == "$ACADVER").and_then(|var| match &var.value {
        DxfValue::Str { value } => Some(value.as_str()),
        _ => None,
    })
}

/// 🆕️ Whether `entity` needs a file of R2000 or later.
pub(crate) fn needs_r2000(entity: &DxfEntity) -> bool {
    matches!(entity, DxfEntity::LwPolyline(_) | DxfEntity::Ellipse(_) | DxfEntity::Spline(_) | DxfEntity::MText(_) | DxfEntity::Mesh(_))
}
//#endregion 🔖️Version

//#region 🔖️Characters
/// 🔡️ Resolves the `\U+XXXX` escapes of a text value; two escapes of a surrogate pair make one character.
pub(crate) fn decode_characters(raw: &str) -> String {
    let unit = |text: &str| text.strip_prefix("\\U+").and_then(|tail| tail.get(..4)).filter(|digits| digits.bytes().all(|b| b.is_ascii_hexdigit())).and_then(|digits| u16::from_str_radix(digits, 16).ok());
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(first) = rest.chars().next() {
        let escaped = unit(rest).and_then(|high| {
            let low = rest.get(7..).and_then(unit).filter(|low| (0xd800..0xdc00).contains(&high) && (0xdc00..0xe000).contains(low));
            let units = [Some(high), low].into_iter().flatten();
            let character = char::decode_utf16(units).next()?.ok().filter(|c| !c.is_control())?;
            Some((character, 7 * character.len_utf16()))
        });
        let (character, width) = escaped.unwrap_or((first, first.len_utf8()));
        out.push(character);
        rest = &rest[width..];
    }
    out
}

/// 🔠️ Writes every character outside ASCII as `\U+XXXX`, one escape per UTF-16 unit, for files older than R2007 which are not UTF-8.
pub(crate) fn encode_characters(text: &str) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii() {
            out.push(c);
            continue;
        }
        for unit in c.encode_utf16(&mut [0; 2]) {
            let _ = write!(out, "\\U+{unit:04X}");
        }
    }
    out
}
//#endregion 🔖️Characters

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
