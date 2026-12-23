//! 📐️ A DXF file as a flat line drawing to trace over: polylines per layer in drawing units, with the unit the file states. The file is read incrementally: a chunk may end
//! anywhere, records are turned into points as they arrive and only block definitions are kept as entities.
//!
//! Read: LINE, ARC, CIRCLE, POLYLINE, LWPOLYLINE (with bulges), SOLID, INSERT of blocks (nested; layer "0" takes the layer of the insert), mirrored extrusion
//! (230 = -1) and `$INSUNITS`. Every other entity is counted in [`DxfDrawing::skipped`].
//!
//! @see https://help.autodesk.com/view/OARX/2024/ENU/?guid=GUID-235B22E0-A567-4CF6-92D3-38A2306D73F3 — DXF reference.

use super::{build_entity, build_vertex};
use crate::standards::v_r12::subsets::any::schema::snapshot::{DxfEntity, DxfPolyline, DxfTag, DxfValue, DxfVertex};
use std::collections::BTreeMap;

/// 📏️ The most straight segments a drawing keeps; what follows is dropped and reported by [`DxfDrawing::truncated`].
pub const MAX_SEGMENTS: usize = 500_000;
/// 📏️ The largest angle one straight segment of a flattened arc spans, in degrees.
pub const ARC_STEP_DEGREES: f64 = 5.0;
/// 📏️ The deepest nesting of block inserts that is expanded.
pub const BLOCK_DEPTH: usize = 8;
const RECORD_TAGS: usize = 1_000_000;
const LINE_BYTES: usize = 64 * 1024;

/// 〰️ One open or closed chain of points.
#[derive(Clone, Debug, PartialEq)]
pub struct DxfPath {
    pub closed: bool,
    pub points: Vec<[f64; 2]>,
}

/// 📐️ What a DXF file draws.
#[derive(Debug, Default, PartialEq)]
pub struct DxfDrawing {
    /// 📏️ The metres per drawing unit that `$INSUNITS` states, a proposal for the scale.
    pub unit_metres: Option<f64>,
    pub layers: BTreeMap<String, Vec<DxfPath>>,
    pub segments: usize,
    pub skipped: BTreeMap<String, usize>,
    pub truncated: bool,
}

/// 🧭️ An affine placement `[a c e; b d f]`.
#[derive(Clone, Copy)]
struct Placement([f64; 6]);

impl Placement {
    const IDENTITY: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    fn apply(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let [a, b, c, d, e, f] = self.0;
        [a * x + c * y + e, b * x + d * y + f]
    }

    fn then(&self, inner: [f64; 6]) -> Self {
        let [a, b, c, d, e, f] = self.0;
        let [p, q, r, s, t, u] = inner;
        Self([a * p + c * q, b * p + d * q, a * r + c * s, b * r + d * s, a * t + c * u + e, b * t + d * u + f])
    }
}

#[derive(Default)]
struct Block {
    base: [f64; 2],
    entities: Vec<DxfEntity>,
}

/// 🌊️ The state of one reading between two chunks.
#[derive(Default)]
pub struct DxfDrawingCursor {
    line: Vec<u8>,
    code: Option<i32>,
    kind: String,
    body: Vec<DxfTag>,
    section: String,
    block: Option<(String, Block)>,
    blocks: BTreeMap<String, Block>,
    polyline: Option<DxfPolyline>,
    drawing: DxfDrawing,
    started: bool,
    done: bool,
}

/// 📏️ The metres per unit of an `$INSUNITS` value.
fn unit_metres(code: i64) -> Option<f64> {
    Some(match code {
        1 => 0.0254,
        2 => 0.3048,
        3 => 1609.344,
        4 => 0.001,
        5 => 0.01,
        6 => 1.0,
        7 => 1000.0,
        8 => 2.54e-8,
        9 => 2.54e-5,
        10 => 0.9144,
        11 => 1e-10,
        12 => 1e-9,
        13 => 1e-6,
        14 => 0.1,
        15 => 10.0,
        16 => 100.0,
        _ => return None,
    })
}

fn number(tags: &[DxfTag], code: i32) -> Option<f64> {
    tags.iter().find(|tag| tag.code == code).and_then(|tag| tag.value.parse().ok()).filter(|value: &f64| value.is_finite())
}

fn text(tags: &[DxfTag], code: i32) -> &str {
    tags.iter().find(|tag| tag.code == code).map_or("", |tag| tag.value.as_str())
}

/// 🪞️ Whether the entity lies in a mirrored plane (extrusion direction straight down), which negates its x.
fn mirrored(codes: &[(i32, DxfValue)]) -> bool {
    codes.iter().any(|(code, value)| {
        *code == 230
            && match value {
                DxfValue::Double { value } => *value < 0.0,
                DxfValue::Int { value } => *value < 0,
                DxfValue::Str { value } => value.starts_with('-'),
                DxfValue::Point { .. } => false,
            }
    })
}

/// 🌀️ The points of an arc from `start` over `sweep` degrees, both ends included.
fn arc(center: [f64; 2], radius: f64, start: f64, sweep: f64) -> Vec<[f64; 2]> {
    let steps = ((sweep.abs() / ARC_STEP_DEGREES).ceil() as usize).clamp(1, 360);
    (0..=steps).map(|step| (start + sweep * step as f64 / steps as f64).to_radians()).map(|angle| [center[0] + radius * angle.cos(), center[1] + radius * angle.sin()]).collect()
}

/// 🌜️ The points after `from` up to and including `to` of a polyline segment with `bulge`, the tangent of a quarter of its sweep.
fn bulged(from: [f64; 2], to: [f64; 2], bulge: f64) -> Vec<[f64; 2]> {
    let chord = [to[0] - from[0], to[1] - from[1]];
    if bulge == 0.0 || !bulge.is_finite() || chord == [0.0, 0.0] {
        return vec![to];
    }
    let offset = (1.0 / bulge - bulge) / 4.0;
    let center = [(from[0] + to[0]) / 2.0 - offset * chord[1], (from[1] + to[1]) / 2.0 + offset * chord[0]];
    let radius = (from[0] - center[0]).hypot(from[1] - center[1]);
    let start = (from[1] - center[1]).atan2(from[0] - center[0]).to_degrees();
    let mut points = arc(center, radius, start, 4.0 * bulge.atan().to_degrees());
    points.remove(0);
    if let Some(last) = points.last_mut() {
        *last = to;
    }
    points
}

/// 📈️ The light polyline of an `LWPOLYLINE` record as the polyline the entity walk reads.
fn light_polyline(tags: &[DxfTag]) -> DxfPolyline {
    let mut polyline = DxfPolyline { vertices: Vec::new(), closed: false, layer: text(tags, 8).to_string(), unknown_group_codes: Vec::new() };
    for tag in tags {
        let value: f64 = tag.value.parse().unwrap_or(0.0);
        match tag.code {
            10 => polyline.vertices.push(DxfVertex { x: value, ..DxfVertex::default() }),
            20 => polyline.vertices.last_mut().into_iter().for_each(|vertex| vertex.y = value),
            42 => polyline.vertices.last_mut().into_iter().for_each(|vertex| vertex.bulge = value),
            70 => polyline.closed = value as i64 & 1 == 1,
            230 => polyline.unknown_group_codes.push((230, DxfValue::Double { value })),
            _ => {}
        }
    }
    polyline
}

impl DxfDrawing {
    fn add(&mut self, layer: &str, placement: Placement, mirror: bool, closed: bool, points: Vec<[f64; 2]>) {
        let segments = points.len().saturating_sub(1) + usize::from(closed);
        if segments == 0 {
            return;
        }
        if self.segments + segments > MAX_SEGMENTS {
            self.truncated = true;
            return;
        }
        self.segments += segments;
        let sign = if mirror { -1.0 } else { 1.0 };
        let points = points.into_iter().map(|[x, y]| placement.apply([sign * x, y])).collect();
        self.layers.entry(layer.to_string()).or_default().push(DxfPath { closed, points });
    }

    fn skip(&mut self, kind: &str) {
        *self.skipped.entry(kind.to_string()).or_default() += 1;
    }

    fn draw(&mut self, entity: &DxfEntity, blocks: &BTreeMap<String, Block>, placement: Placement, inherited: Option<&str>, depth: usize) {
        if self.truncated {
            return;
        }
        let on = |layer: &str| if layer == "0" { inherited.unwrap_or(layer).to_string() } else { layer.to_string() };
        match entity {
            DxfEntity::Line(line) => self.add(&on(&line.layer), placement, false, false, vec![[line.start[0], line.start[1]], [line.end[0], line.end[1]]]),
            DxfEntity::Circle(circle) => {
                let mut points = arc([circle.center[0], circle.center[1]], circle.radius.abs(), 0.0, 360.0);
                points.pop();
                self.add(&on(&circle.layer), placement, mirrored(&circle.unknown_group_codes), true, points);
            }
            DxfEntity::Arc(curve) => {
                let sweep = (curve.end_angle - curve.start_angle).rem_euclid(360.0);
                let points = arc([curve.center[0], curve.center[1]], curve.radius.abs(), curve.start_angle, if sweep == 0.0 { 360.0 } else { sweep });
                self.add(&on(&curve.layer), placement, mirrored(&curve.unknown_group_codes), false, points);
            }
            DxfEntity::Polyline(polyline) => {
                let Some(first) = polyline.vertices.first() else { return };
                let mut points = vec![[first.x, first.y]];
                for pair in polyline.vertices.windows(2) {
                    points.extend(bulged([pair[0].x, pair[0].y], [pair[1].x, pair[1].y], pair[0].bulge));
                }
                if let Some(last) = polyline.vertices.last().filter(|_| polyline.closed) {
                    points.extend(bulged([last.x, last.y], [first.x, first.y], last.bulge));
                    points.pop();
                }
                self.add(&on(&polyline.layer), placement, mirrored(&polyline.unknown_group_codes), polyline.closed, points);
            }
            DxfEntity::Solid(solid) => {
                let corners = [0, 1, 3, 2].map(|at| [solid.points[at][0], solid.points[at][1]]);
                self.add(&on(&solid.layer), placement, mirrored(&solid.unknown_group_codes), true, corners.to_vec());
            }
            DxfEntity::Insert(insert) => {
                let Some(block) = blocks.get(&insert.block_name).filter(|_| depth < BLOCK_DEPTH) else { return self.skip("INSERT") };
                let (sine, cosine) = insert.rotation.to_radians().sin_cos();
                let [sx, sy] = [insert.scale[0], insert.scale[1]];
                let [bx, by] = block.base;
                let linear = [cosine * sx, sine * sx, -sine * sy, cosine * sy];
                let sign = if mirrored(&insert.unknown_group_codes) { -1.0 } else { 1.0 };
                let shift = [insert.position[0] - linear[0] * bx - linear[2] * by, insert.position[1] - linear[1] * bx - linear[3] * by];
                let inner = placement.then([sign * linear[0], linear[1], sign * linear[2], linear[3], sign * shift[0], shift[1]]);
                let layer = on(&insert.layer);
                for child in &block.entities {
                    self.draw(child, blocks, inner, Some(&layer), depth + 1);
                }
            }
            DxfEntity::Text(_) => self.skip("TEXT"),
            DxfEntity::Other(other) => self.skip(&other.kind),
        }
    }
}

impl DxfDrawingCursor {
    /// 📊️ The segments drawn so far.
    pub fn segments(&self) -> usize {
        self.drawing.segments
    }

    /// 📥️ Takes the next chunk of the file.
    pub fn push(&mut self, chunk: &[u8]) -> Result<(), String> {
        for &byte in chunk {
            if byte == b'\n' {
                self.line_ends()?;
            } else if self.line.len() < LINE_BYTES {
                self.line.push(byte);
            } else {
                return Err("dxf: a line is longer than 64 KiB; this is not an ASCII DXF file".to_string());
            }
        }
        Ok(())
    }

    fn line_ends(&mut self) -> Result<(), String> {
        let bytes = std::mem::take(&mut self.line);
        let line = String::from_utf8_lossy(&bytes);
        let line = line.trim_start_matches('\u{feff}').trim();
        if !self.started {
            if line.starts_with("AC10") {
                return Err("DWG is a closed format and is not read: save the drawing as DXF".to_string());
            }
            if line.starts_with("AutoCAD Binary DXF") {
                return Err("binary DXF is not read: save the drawing as ASCII DXF".to_string());
            }
            self.started = !line.is_empty();
        }
        if self.done {
            return Ok(());
        }
        let Some(code) = self.code.take() else {
            if !line.is_empty() {
                self.code = Some(line.parse().map_err(|_| format!("dxf: not a group code: {}", line.chars().take(40).collect::<String>()))?);
            }
            return Ok(());
        };
        if code == 0 {
            self.record_ends();
            self.kind = line.to_string();
        } else if self.body.len() < RECORD_TAGS {
            self.body.push(DxfTag { code, value: line.to_string() });
        }
        Ok(())
    }

    fn record_ends(&mut self) {
        let kind = std::mem::take(&mut self.kind);
        let body = std::mem::take(&mut self.body);
        match kind.as_str() {
            "" => {}
            "SECTION" => {
                self.section = text(&body, 2).to_string();
                if let Some(at) = body.iter().position(|tag| tag.code == 9 && tag.value == "$INSUNITS") {
                    self.drawing.unit_metres = number(&body[at + 1..], 70).and_then(|value| unit_metres(value as i64));
                }
            }
            "ENDSEC" => self.section.clear(),
            "EOF" => self.done = true,
            "BLOCK" if self.section == "BLOCKS" => {
                let base = [number(&body, 10).unwrap_or(0.0), number(&body, 20).unwrap_or(0.0)];
                self.block = Some((text(&body, 2).to_string(), Block { base, entities: Vec::new() }));
            }
            "ENDBLK" => self.blocks.extend(self.block.take()),
            _ if self.section == "ENTITIES" || self.block.is_some() => match kind.as_str() {
                "POLYLINE" => {
                    let mut polyline = light_polyline(&[]);
                    polyline.layer = text(&body, 8).to_string();
                    polyline.closed = number(&body, 70).is_some_and(|flags| flags as i64 & 1 == 1);
                    polyline.unknown_group_codes = number(&body, 230).map(|value| (230, DxfValue::Double { value })).into_iter().collect();
                    self.polyline = Some(polyline);
                }
                "VERTEX" => self.polyline.iter_mut().for_each(|polyline| polyline.vertices.push(build_vertex(&body))),
                "SEQEND" => {
                    if let Some(polyline) = self.polyline.take() {
                        self.entity(DxfEntity::Polyline(polyline));
                    }
                }
                "LWPOLYLINE" => self.entity(DxfEntity::Polyline(light_polyline(&body))),
                _ => self.entity(build_entity(&kind, &body)),
            },
            _ => {}
        }
    }

    fn entity(&mut self, entity: DxfEntity) {
        match &mut self.block {
            Some((_, block)) => block.entities.push(entity),
            None => self.drawing.draw(&entity, &self.blocks, Placement::IDENTITY, None, 0),
        }
    }

    /// 🏁️ The drawing of the whole file.
    pub fn finish(mut self) -> Result<DxfDrawing, String> {
        if !self.line.is_empty() {
            self.line_ends()?;
        }
        self.record_ends();
        if !self.done {
            return Err("dxf: the file is cut off before EOF".to_string());
        }
        Ok(self.drawing)
    }
}

/// 📐️ The drawing of a whole file held in memory.
pub fn dxf_drawing(bytes: &[u8]) -> Result<DxfDrawing, String> {
    let mut cursor = DxfDrawingCursor::default();
    cursor.push(bytes)?;
    cursor.finish()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
