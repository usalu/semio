//! 📥️ ASCII DXF (R12 and later) → parts and stock: LINE, ARC, CIRCLE, LWPOLYLINE, POLYLINE, ELLIPSE, SPLINE and
//! INSERT. Layer names give the role; a block of part geometry is one part whose quantity is its insert count.
//! 📎 https://help.autodesk.com/view/OARX/2023/ENU/?guid=GUID-235B22E0-A567-4CF6-92D3-38A2306D73F3

use super::assembly::{assemble, checked_part, finish, outlines, role_of, Drawing, Ids, ImportOptions, Imported, Role};
use super::error::{advance, InterchangeError, Refusal, Warning, Watch};
use super::geometry::{arc, cubic, distance, ellipse_cubics, join, line, map_contour, parse_number, Affine, Chain, JOIN_TOLERANCE};
use crate::schema::snapshot::{Nest2dContour, Nest2dPart, Nest2dPoint};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

struct Pair<'a> {
    code: i32,
    value: &'a str,
    line: usize,
}

struct Entity<'a> {
    kind: &'a str,
    pairs: Vec<Pair<'a>>,
    vertices: Vec<Entity<'a>>,
    line: usize,
}

impl Entity<'_> {
    fn text(&self, code: i32) -> Option<&str> {
        self.pairs.iter().find(|p| p.code == code).map(|p| p.value)
    }

    fn number_or(&self, code: i32, default: f64) -> Result<f64, InterchangeError> {
        self.pairs.iter().find(|p| p.code == code).map_or(Ok(default), |p| parse_number(p.value).map_err(|e| e.at(p.line)))
    }

    fn number(&self, code: i32) -> Result<f64, InterchangeError> {
        let pair = self.pairs.iter().find(|p| p.code == code).ok_or_else(|| InterchangeError::new(Refusal::Malformed, format!("{} without group {code}", self.kind)).at(self.line))?;
        parse_number(pair.value).map_err(|e| e.at(pair.line))
    }

    fn integer(&self, code: i32) -> Result<i64, InterchangeError> {
        Ok(self.number_or(code, 0.0)? as i64)
    }

    fn point(&self, code: i32) -> Result<Nest2dPoint, InterchangeError> {
        Ok([self.number(code)?, self.number(code + 10)?])
    }

    fn layer(&self) -> &str {
        self.text(8).unwrap_or("0")
    }
}

struct Block<'a> {
    base: Nest2dPoint,
    entities: Vec<Entity<'a>>,
}

struct File<'a> {
    units: Option<i64>,
    blocks: BTreeMap<String, Block<'a>>,
    entities: Vec<Entity<'a>>,
}

fn pairs(text: &str) -> Result<Vec<Pair<'_>>, InterchangeError> {
    let mut lines = text.lines().enumerate();
    let mut out = Vec::new();
    while let Some((at, code)) = lines.next() {
        if code.trim().is_empty() && lines.clone().all(|l| l.1.trim().is_empty()) {
            break;
        }
        let code = code.trim().parse().map_err(|_| InterchangeError::new(Refusal::Malformed, format!("group code {}", code.trim())).at(at + 1))?;
        let (_, value) = lines.next().ok_or_else(|| InterchangeError::new(Refusal::Malformed, "group code without value").at(at + 1))?;
        out.push(Pair { code, value: value.trim(), line: at + 2 });
    }
    Ok(out)
}

fn entities(pairs: Vec<Pair<'_>>) -> Result<Vec<Entity<'_>>, InterchangeError> {
    let mut flat: Vec<Entity<'_>> = Vec::new();
    for pair in pairs {
        if pair.code == 0 {
            flat.push(Entity { kind: pair.value, pairs: Vec::new(), vertices: Vec::new(), line: pair.line });
        } else if let Some(entity) = flat.last_mut() {
            entity.pairs.push(pair);
        }
    }
    let mut out: Vec<Entity<'_>> = Vec::new();
    let mut open = false;
    for entity in flat {
        match entity.kind {
            "VERTEX" if open => out.last_mut().map(|p| p.vertices.push(entity)).unwrap_or_default(),
            "SEQEND" => open = false,
            _ => {
                if open {
                    return Err(InterchangeError::new(Refusal::Malformed, "POLYLINE without SEQEND").at(entity.line));
                }
                open = entity.kind == "POLYLINE";
                out.push(entity);
            }
        }
    }
    if open {
        return Err(InterchangeError::new(Refusal::Malformed, "POLYLINE without SEQEND"));
    }
    Ok(out)
}

fn read(text: &str) -> Result<File<'_>, InterchangeError> {
    if text.starts_with("AutoCAD Binary DXF") {
        return Err(InterchangeError::new(Refusal::UnsupportedElement, "binary DXF"));
    }
    let mut all = pairs(text)?.into_iter().filter(|p| p.code != 999);
    let mut file = File { units: None, blocks: BTreeMap::new(), entities: Vec::new() };
    let truncated = |what: &str| InterchangeError::new(Refusal::Malformed, what.to_string());
    loop {
        let start = all.next().ok_or_else(|| truncated("missing EOF"))?;
        match (start.code, start.value) {
            (0, "EOF") => break,
            (0, "SECTION") => {}
            _ => return Err(InterchangeError::new(Refusal::Malformed, format!("expected SECTION, found {}", start.value)).at(start.line)),
        }
        let name = all.next().filter(|p| p.code == 2).ok_or_else(|| truncated("SECTION without name"))?.value;
        let mut body = Vec::new();
        loop {
            let pair = all.next().ok_or_else(|| truncated("missing ENDSEC"))?;
            if pair.code == 0 && pair.value == "ENDSEC" {
                break;
            }
            body.push(pair);
        }
        match name {
            "HEADER" => {
                let at = body.iter().position(|p| p.code == 9 && p.value == "$INSUNITS");
                file.units = at.and_then(|i| body.get(i + 1)).and_then(|p| p.value.parse().ok());
            }
            "ENTITIES" => file.entities = entities(body)?,
            "BLOCKS" => {
                let mut current: Option<(String, Block<'_>)> = None;
                for entity in entities(body)? {
                    match entity.kind {
                        "BLOCK" => {
                            let base = [entity.number_or(10, 0.0)?, entity.number_or(20, 0.0)?];
                            current = Some((entity.text(2).unwrap_or_default().to_string(), Block { base, entities: Vec::new() }));
                        }
                        "ENDBLK" => {
                            if let Some((name, block)) = current.take() {
                                file.blocks.insert(name, block);
                            }
                        }
                        _ => current.as_mut().ok_or_else(|| truncated("entity outside BLOCK"))?.1.entities.push(entity),
                    }
                }
                if current.is_some() {
                    return Err(truncated("BLOCK without ENDBLK"));
                }
            }
            _ => {}
        }
    }
    Ok(file)
}

fn bulged(vertices: &[(Nest2dPoint, f64)], closed: bool) -> Option<(Chain, bool)> {
    let (&(start, _), _) = vertices.split_first()?;
    let count = if closed { vertices.len() } else { vertices.len() - 1 };
    let segments = (0..count)
        .filter_map(|i| {
            let (from, bulge) = vertices[i];
            let to = vertices[(i + 1) % vertices.len()].0;
            (distance(from, to) > 1e-12).then(|| arc(to, bulge))
        })
        .collect::<Vec<_>>();
    (!segments.is_empty()).then(|| {
        let ends = segments.last().is_some_and(|s| distance(s.to(), start) <= JOIN_TOLERANCE);
        (Chain { start, segments }, closed || ends)
    })
}

fn circular(center: Nest2dPoint, radius: f64, start: f64, sweep: f64) -> Chain {
    let at = |t: f64| [center[0] + radius * t.cos(), center[1] + radius * t.sin()];
    let pieces = if sweep > 1.5 * PI { 2 } else { 1 };
    let step = sweep / f64::from(pieces);
    let segments = (1..=pieces).map(|i| arc(at(start + step * f64::from(i)), (step / 4.0).tan())).collect();
    Chain { start: at(start), segments }
}

fn blossom(degree: usize, knots: &[f64], controls: &[[f64; 3]], span: usize, arguments: &[f64]) -> [f64; 3] {
    let mut d: Vec<[f64; 3]> = controls[span - degree..=span].to_vec();
    for (round, &u) in arguments.iter().enumerate().map(|(r, u)| (r + 1, u)) {
        for j in (round..=degree).rev() {
            let low = knots[j + span - degree];
            let high = knots[j + 1 + span - round];
            let t = if high == low { 0.0 } else { (u - low) / (high - low) };
            for k in 0..3 {
                d[j][k] = (1.0 - t) * d[j - 1][k] + t * d[j][k];
            }
        }
    }
    d[degree]
}

fn spline(entity: &Entity<'_>, imported: &mut Imported) -> Result<Option<(Chain, bool)>, InterchangeError> {
    let degree = entity.integer(71)? as usize;
    let numbers = |code: i32| entity.pairs.iter().filter(|p| p.code == code).map(|p| parse_number(p.value).map_err(|e| e.at(p.line))).collect::<Result<Vec<f64>, _>>();
    let (knots, xs, ys, weights) = (numbers(40)?, numbers(10)?, numbers(20)?, numbers(41)?);
    let n = xs.len();
    let bad = || InterchangeError::new(Refusal::Malformed, "SPLINE knots and control points").at(entity.line);
    if degree == 0 || degree > 11 || n <= degree || ys.len() != n || knots.len() != n + degree + 1 || knots.windows(2).any(|w| w[1] < w[0]) {
        return Err(bad());
    }
    let rational = weights.len() == n && weights.iter().any(|w| (w - weights[0]).abs() > 1e-12);
    if weights.iter().any(|w| *w <= 0.0) {
        return Err(bad());
    }
    let controls: Vec<[f64; 3]> = (0..n).map(|i| { let w = if rational { weights[i] } else { 1.0 }; [xs[i] * w, ys[i] * w, w] }).collect();
    let spans: Vec<usize> = (degree..n).filter(|&k| knots[k + 1] > knots[k]).collect();
    let flat = |p: [f64; 3]| [p[0] / p[2], p[1] / p[2]];
    let mut start = None;
    let mut segments = Vec::new();
    for span in spans {
        let (a, b) = (knots[span], knots[span + 1]);
        let bezier: Vec<Nest2dPoint> = (0..=degree).map(|i| { let mut args = vec![a; degree - i]; args.resize(degree, b); flat(blossom(degree, &knots, &controls, span, &args)) }).collect();
        if rational || degree > 3 {
            imported.warn(Warning::Approximated("SPLINE".into()));
            let pieces = 64;
            start.get_or_insert(bezier[0]);
            for i in 1..=pieces {
                let u = a + (b - a) * f64::from(i) / f64::from(pieces);
                segments.push(line(flat(blossom(degree, &knots, &controls, span, &vec![u; degree]))));
            }
            continue;
        }
        start.get_or_insert(bezier[0]);
        let mix = |p: Nest2dPoint, q: Nest2dPoint, t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
        segments.push(match degree {
            1 => line(bezier[1]),
            2 => cubic(mix(bezier[0], bezier[1], 2.0 / 3.0), mix(bezier[2], bezier[1], 2.0 / 3.0), bezier[2]),
            _ => cubic(bezier[1], bezier[2], bezier[3]),
        });
    }
    let Some(start) = start else { return Ok(None) };
    let closed = entity.integer(70)? & 1 != 0 || segments.last().is_some_and(|s| distance(s.to(), start) <= JOIN_TOLERANCE);
    Ok(Some((Chain { start, segments }, closed)))
}

fn extrusion(entity: &Entity<'_>) -> Result<Affine, InterchangeError> {
    let (x, y, z) = (entity.number_or(210, 0.0)?, entity.number_or(220, 0.0)?, entity.number_or(230, 1.0)?);
    if x.abs() > 1e-9 || y.abs() > 1e-9 || z == 0.0 {
        return Err(InterchangeError::new(Refusal::UnsupportedTransform, "tilted extrusion").at(entity.line));
    }
    Ok(if z < 0.0 { Affine::scale(-1.0, 1.0) } else { Affine::IDENTITY })
}

fn geometry(entity: &Entity<'_>, imported: &mut Imported) -> Result<Option<(Chain, bool)>, InterchangeError> {
    let radius = || -> Result<f64, InterchangeError> {
        let r = entity.number(40)?;
        if r > 0.0 { Ok(r) } else { Err(InterchangeError::new(Refusal::InvalidValue, "radius").at(entity.line)) }
    };
    let mut object = true;
    let found = match entity.kind {
        "LINE" => {
            object = false;
            let (a, b) = (entity.point(10)?, entity.point(11)?);
            (distance(a, b) > 1e-12).then(|| (Chain { start: a, segments: vec![line(b)] }, false))
        }
        "CIRCLE" => Some((circular(entity.point(10)?, radius()?, 0.0, TAU), true)),
        "ARC" => {
            let (a, b) = (entity.number(50)?.to_radians(), entity.number(51)?.to_radians());
            let sweep = (b - a).rem_euclid(TAU);
            let sweep = if sweep < 1e-9 { TAU } else { sweep };
            Some((circular(entity.point(10)?, radius()?, a, sweep), sweep == TAU))
        }
        "LWPOLYLINE" => {
            let mut vertices: Vec<(Nest2dPoint, f64)> = Vec::new();
            for pair in &entity.pairs {
                let value = || parse_number(pair.value).map_err(|e| e.at(pair.line));
                match pair.code {
                    10 => vertices.push(([value()?, 0.0], 0.0)),
                    20 => vertices.last_mut().ok_or_else(|| InterchangeError::new(Refusal::Malformed, "y before x").at(pair.line))?.0[1] = value()?,
                    42 => vertices.last_mut().ok_or_else(|| InterchangeError::new(Refusal::Malformed, "bulge before x").at(pair.line))?.1 = value()?,
                    _ => {}
                }
            }
            bulged(&vertices, entity.integer(70)? & 1 != 0)
        }
        "POLYLINE" => {
            let flags = entity.integer(70)?;
            if flags & (8 | 16 | 64) != 0 {
                return Err(InterchangeError::new(Refusal::UnsupportedEntity, "3D polyline or mesh").at(entity.line));
            }
            let mut vertices = Vec::new();
            for vertex in &entity.vertices {
                if vertex.integer(70)? & 16 == 0 {
                    vertices.push((vertex.point(10)?, vertex.number_or(42, 0.0)?));
                }
            }
            bulged(&vertices, flags & 1 != 0)
        }
        "ELLIPSE" => {
            object = false;
            let (center, major, ratio) = (entity.point(10)?, entity.point(11)?, entity.number(40)?);
            let (from, to) = (entity.number_or(41, 0.0)?, entity.number_or(42, TAU)?);
            let flip = if entity.number_or(230, 1.0)? < 0.0 { -1.0 } else { 1.0 };
            let minor = [-major[1] * ratio * flip, major[0] * ratio * flip];
            let sweep = if (to - from).rem_euclid(TAU) < 1e-9 { TAU } else { (to - from).rem_euclid(TAU) };
            let start = [center[0] + major[0] * from.cos() + minor[0] * from.sin(), center[1] + major[1] * from.cos() + minor[1] * from.sin()];
            Some((Chain { start, segments: ellipse_cubics(center, major, minor, from, sweep) }, sweep == TAU))
        }
        "SPLINE" => {
            object = false;
            spline(entity, imported)?
        }
        "3DSOLID" | "BODY" | "REGION" | "SURFACE" | "MESH" => return Err(InterchangeError::new(Refusal::UnsupportedEntity, entity.kind).at(entity.line)),
        other => {
            imported.warn(Warning::Ignored(other.to_string()));
            None
        }
    };
    let flip = if object { extrusion(entity)? } else { Affine::IDENTITY };
    Ok(found.map(|(chain, closed)| (mapped(&flip, chain), closed)))
}

fn mapped(map: &Affine, chain: Chain) -> Chain {
    let contour = map_contour(map, &Nest2dContour { start: chain.start, segments: chain.segments });
    Chain { start: contour.start, segments: contour.segments }
}

type Piece = (Role, Chain, bool);

struct Insert {
    name: String,
    map: Affine,
    scale: [f64; 2],
    count: [u32; 2],
    step: [f64; 2],
}

fn insert(entity: &Entity<'_>) -> Result<Insert, InterchangeError> {
    let scale = [entity.number_or(41, 1.0)?, entity.number_or(42, 1.0)?];
    if scale[0] == 0.0 || scale[1] == 0.0 {
        return Err(InterchangeError::new(Refusal::UnsupportedTransform, "zero insert scale").at(entity.line));
    }
    let at = entity.point(10)?;
    let angle = entity.number_or(50, 0.0)?;
    let map = extrusion(entity)?.after(&Affine::translate(at[0], at[1]).after(&Affine::rotate(angle).after(&Affine::scale(scale[0], scale[1]))));
    let count = [entity.number_or(70, 1.0)?.max(1.0) as u32, entity.number_or(71, 1.0)?.max(1.0) as u32];
    let step = [entity.number_or(44, 0.0)?, entity.number_or(45, 0.0)?];
    if u64::from(count[0]) * u64::from(count[1]) > 100_000 {
        return Err(InterchangeError::new(Refusal::InvalidValue, "insert array too large").at(entity.line));
    }
    Ok(Insert { name: entity.text(2).unwrap_or_default().to_string(), map, scale, count, step })
}

struct Reader<'a> {
    file: &'a File<'a>,
    pieces: BTreeMap<String, Vec<Piece>>,
    imported: Imported,
    budget: usize,
}

impl Reader<'_> {
    fn block(&mut self, name: &str, depth: usize) -> Result<Vec<Piece>, InterchangeError> {
        if let Some(found) = self.pieces.get(name) {
            return Ok(found.clone());
        }
        let file = self.file;
        let block = file.blocks.get(name).ok_or_else(|| InterchangeError::new(Refusal::MissingBlock, name))?;
        if depth > 8 {
            return Err(InterchangeError::new(Refusal::Malformed, format!("block {name} nests too deep")));
        }
        let base = Affine::translate(-block.base[0], -block.base[1]);
        let mut out = Vec::new();
        for entity in &block.entities {
            if entity.kind == "INSERT" {
                let inner = insert(entity)?;
                let inherited = role_of(entity.layer());
                for (role, chain, closed) in self.block(&inner.name, depth + 1)? {
                    self.budget = self.budget.checked_sub(1).ok_or_else(|| InterchangeError::new(Refusal::InvalidValue, "too many entities after expansion"))?;
                    let role = if role == Role::Part { inherited } else { role };
                    out.push((role, mapped(&base.after(&inner.map), chain), closed));
                }
            } else if let Some((chain, closed)) = geometry(entity, &mut self.imported)? {
                out.push((role_of(entity.layer()), mapped(&base, chain), closed));
            }
        }
        self.pieces.insert(name.to_string(), out.clone());
        Ok(out)
    }
}

fn unit_factor(units: Option<i64>, imported: &mut Imported) -> Result<f64, InterchangeError> {
    Ok(match units {
        None | Some(0) => {
            imported.warn(Warning::UnitAssumed);
            1.0
        }
        Some(1) => 25.4,
        Some(2) => 304.8,
        Some(4) => 1.0,
        Some(5) => 10.0,
        Some(6) => 1000.0,
        Some(10) => 914.4,
        Some(13) => 0.001,
        Some(14) => 100.0,
        Some(other) => return Err(InterchangeError::new(Refusal::UnsupportedUnit, format!("$INSUNITS {other}"))),
    })
}

/// 🛬️ Reads a DXF drawing; lengths follow `$INSUNITS`.
pub fn deserialize(text: &str, options: &ImportOptions, watch: Watch<'_>) -> Result<Imported, InterchangeError> {
    let file = read(text.strip_prefix('\u{feff}').unwrap_or(text))?;
    let mut reader = Reader { file: &file, pieces: BTreeMap::new(), imported: Imported::default(), budget: 1_000_000 };
    let factor = match options.millimetres_per_unit {
        Some(factor) => factor,
        None => unit_factor(file.units, &mut reader.imported)?,
    };
    let units = Affine::scale(factor, factor);
    let mut drawing = Drawing::default();
    let mut copies: BTreeMap<(String, u64, u64), u32> = BTreeMap::new();
    let total = file.entities.len();
    for (index, entity) in file.entities.iter().enumerate() {
        advance(&mut *watch, index, total)?;
        if entity.integer(67)? == 1 {
            continue;
        }
        let role = role_of(entity.layer());
        if entity.kind == "INSERT" {
            let placed = insert(entity)?;
            if placed.name.starts_with('*') {
                reader.imported.warn(Warning::Ignored(placed.name));
                continue;
            }
            let pieces = reader.block(&placed.name, 0)?;
            if role != Role::Stock && !pieces.is_empty() && pieces.iter().all(|p| p.0 == Role::Part) {
                *copies.entry((placed.name, placed.scale[0].abs().to_bits(), placed.scale[1].abs().to_bits())).or_default() += placed.count[0] * placed.count[1];
                continue;
            }
            for column in 0..placed.count[0] {
                for row in 0..placed.count[1] {
                    let offset = Affine::translate(f64::from(column) * placed.step[0], f64::from(row) * placed.step[1]);
                    for (inner, chain, closed) in &pieces {
                        reader.budget = reader.budget.checked_sub(1).ok_or_else(|| InterchangeError::new(Refusal::InvalidValue, "too many entities after expansion"))?;
                        let inner = if *inner == Role::Part { role } else { *inner };
                        drawing.add(inner, mapped(&units.after(&offset.after(&placed.map)), chain.clone()), *closed, None);
                    }
                }
            }
        } else if role != Role::Ignore {
            if let Some((chain, closed)) = geometry(entity, &mut reader.imported)? {
                drawing.add(role, mapped(&units, chain), closed, None);
            }
        }
    }
    let mut ids = Ids::default();
    let mut imported = std::mem::take(&mut reader.imported);
    for ((name, x, y), quantity) in copies {
        let map = units.after(&Affine::scale(f64::from_bits(x), f64::from_bits(y)));
        let mut loops = Vec::new();
        let mut runs = Vec::new();
        for (_, chain, closed) in reader.block(&name, 0)? {
            let chain = mapped(&map, chain);
            if closed {
                loops.push((chain.close(), None));
            } else {
                runs.push(chain);
            }
        }
        loops.extend(join(runs)?.into_iter().map(|c| (c, None)));
        for (outline, holes, _) in outlines(loops) {
            let part = Nest2dPart { id: ids.take(Some(&name), "part"), outline, holes, quantity, ..options.part() };
            imported.parts.push(checked_part(part)?);
        }
    }
    assemble(drawing, options, &mut ids, &mut imported, watch)?;
    finish(imported)
}

/// 🛬️ Reads DXF bytes.
pub fn deserialize_bytes(bytes: &[u8], options: &ImportOptions, watch: Watch<'_>) -> Result<Imported, InterchangeError> {
    let text = std::str::from_utf8(bytes).map_err(|e| InterchangeError::new(Refusal::Encoding, e.to_string()))?;
    deserialize(text, options, watch)
}
