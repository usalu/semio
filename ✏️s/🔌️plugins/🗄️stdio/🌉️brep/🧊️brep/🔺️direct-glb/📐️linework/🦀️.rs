//! 📐️ Source-bound display linework for bounded exact straight edges.

use std::io::{Cursor, Write};

use super::{BrepCurve, SemioBrepSnapshot, finite, sub};

pub(super) const TOPOLOGY_EXTENSION: &str = "SEMIO_brep_topology";
pub(in super::super) const LINEWORK_LIMIT: usize = 1536;

pub(super) fn gltf_coordinates([x, y, z]: [f64; 3], unit: u8, frame: u8) -> [f64; 3] {
    let scale = if unit == 1 { 1.0 } else { 0.001 };
    let point = if frame == 1 { [x, y, z] } else { [x, z, -y] };
    point.map(|value| value * scale)
}

pub(in super::super) struct ExactLines { lines: [([f64; 3], [f64; 3]); 6], count: usize }

pub(super) const STAGED_LINEWORK_LIMIT: usize = 3072;
pub(in super::super) const MAX_STAGED_EDGES: usize = 24;
pub(super) const LINE_BYTES: usize = 256;

pub(super) fn line_at(source: &SemioBrepSnapshot, index: usize, unit: u8, frame: u8) -> Option<([f64; 3], [f64; 3])> {
    if source.vertices.len() > 64 { return None; }
    let edge = source.edges.get(index)?;
    let point = |id: &str| {
        let point = &source.vertices.iter().find(|vertex| vertex.id == id)?.point;
        Some([point.x, point.y, point.z])
    };
    let BrepCurve::Line { origin, direction } = &edge.curve else { return None; };
    let start = point(&edge.start_vertex)?;
    let end = point(&edge.end_vertex)?;
    let origin = [origin.x, origin.y, origin.z];
    let direction = [direction.x, direction.y, direction.z];
    if !finite(start) || !finite(end) || !finite(origin) || !finite(direction) { return None; }
    let (origin, direction) = if start == origin && sub(end, start) == direction {
        (origin, direction)
    } else {
        let axis = direction.iter().position(|value| *value != 0.0)?;
        if (0..3).any(|i| i != axis && (direction[i] != 0.0 || start[i] != origin[i] || end[i] != origin[i])) {
            return None;
        }
        let difference = end[axis] - start[axis];
        let virtual_start = end[axis] - difference;
        let virtual_end = difference + virtual_start;
        let residual = (end[axis] - virtual_end) + (virtual_start - start[axis]);
        if !difference.is_finite() || !virtual_start.is_finite() || !virtual_end.is_finite() || residual != 0.0 || difference == 0.0 {
            return None;
        }
        let mut segment = [0.0; 3];
        segment[axis] = difference;
        (start, segment)
    };
    let point = gltf_coordinates(origin, unit, frame);
    let vector = gltf_coordinates(direction, unit, frame);
    if vector == [0.0; 3] || !finite(point) || !finite(vector) { return None; }
    Some((point, vector))
}

pub(super) fn encode_line(index: usize, line: ([f64; 3], [f64; 3]), target: &mut [u8; LINE_BYTES]) -> Option<usize> {
    let ([x, y, z], [u, v, w]) = line;
    let mut out = Cursor::new(target.as_mut_slice());
    if index != 0 { out.write_all(b",").ok()?; }
    write!(out, r#"{{"id":"edge-{index}","curve":{{"kind":"line","origin":[{x:e},{y:e},{z:e}],"direction":[{u:e},{v:e},{w:e}],"range":[0,1]}}}}"#).ok()?;
    Some(out.position() as usize)
}

impl ExactLines {
    /// 🔎️ Certifies endpoint-exact and axis-aligned straight edges without tolerance snapping.
    pub(in super::super) fn from_snapshot(source: &SemioBrepSnapshot, unit: u8, frame: u8) -> Option<Self> {
        if source.vertices.len() > 64 || source.edges.is_empty() || source.edges.len() > 6 { return None; }
        let mut lines = [([0.0; 3], [0.0; 3]); 6];
        for (index, line) in lines[..source.edges.len()].iter_mut().enumerate() {
            *line = line_at(source, index, unit, frame)?;
        }
        Some(Self { lines, count: source.edges.len() })
    }

    /// 🧾️ Serializes exact line segments to the shared v1 display payload.
    pub(super) fn encode<'a>(&self, target: &'a mut [u8; LINEWORK_LIMIT]) -> Option<&'a [u8]> {
        let mut out = Cursor::new(target.as_mut_slice());
        out.write_all(br#"{"version":1,"edges":["#).ok()?;
        for (index, ([x, y, z], [u, v, w])) in self.lines[..self.count].iter().enumerate() {
            if index != 0 { out.write_all(b",").ok()?; }
            write!(out, r#"{{"id":"edge-{index}","curve":{{"kind":"line","origin":[{x:e},{y:e},{z:e}],"direction":[{u:e},{v:e},{w:e}],"range":[0,1]}}}}"#).ok()?;
        }
        out.write_all(b"]}").ok()?;
        let length = out.position() as usize;
        Some(&target[..length])
    }
}
