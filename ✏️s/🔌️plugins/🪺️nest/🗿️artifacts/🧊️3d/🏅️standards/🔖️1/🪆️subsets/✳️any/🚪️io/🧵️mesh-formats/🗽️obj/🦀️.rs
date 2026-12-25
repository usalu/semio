//! 🗽️ Wavefront OBJ geometry import and export. <https://paulbourke.net/dataformats/obj/>

use super::{cross, point, sub, CodecError, Mesh};
use std::fmt::Write;

/// 📥️ Reads `v` and `f` statements, triangulating polygons; all other statements are ignored.
pub fn import_obj(bytes: &[u8]) -> Result<Mesh, CodecError> {
    let text = std::str::from_utf8(bytes).map_err(|_| CodecError::NotUtf8)?;
    let mut positions = Vec::new();
    let mut faces: Vec<Vec<i64>> = Vec::new();
    let mut joined = String::new();
    for (i, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = i + 1;
        let raw = raw.trim_ascii_end();
        if let Some(head) = raw.strip_suffix('\\') {
            joined.push_str(head);
            joined.push(' ');
            continue;
        }
        joined.push_str(raw);
        let mut tokens = joined.split('#').next().unwrap_or("").split_ascii_whitespace();
        match tokens.next() {
            Some("v") => {
                for _ in 0..3 {
                    let v: f64 = tokens.next().and_then(|t| t.parse().ok()).ok_or(CodecError::Number { line })?;
                    if !v.is_finite() {
                        return Err(CodecError::NonFinite { at: positions.len() / 3 });
                    }
                    positions.push(v);
                }
            }
            Some("f") => {
                let vertices = (positions.len() / 3) as i64;
                let mut face = Vec::new();
                for token in tokens {
                    let raw: i64 = token.split('/').next().and_then(|t| t.parse().ok()).ok_or(CodecError::Number { line })?;
                    let index = if raw < 0 { vertices.saturating_add(raw) } else { raw - 1 };
                    if index < 0 {
                        return Err(CodecError::IndexOutOfRange { at: faces.len(), index: raw });
                    }
                    face.push(index);
                }
                if face.len() < 3 {
                    return Err(CodecError::Syntax { line, expected: "f a b c" });
                }
                faces.push(face);
            }
            _ => {}
        }
        joined.clear();
    }
    let vertices = u32::try_from(positions.len() / 3).map_err(|_| CodecError::TooLarge)?;
    let mut indices = Vec::new();
    for (at, face) in faces.iter().enumerate() {
        let mut ring = Vec::with_capacity(face.len());
        for &index in face {
            if index >= i64::from(vertices) {
                return Err(CodecError::IndexOutOfRange { at, index: index + 1 });
            }
            ring.push(index as u32);
        }
        triangulate(&positions, ring, &mut indices);
    }
    if indices.is_empty() {
        return Err(CodecError::Empty);
    }
    Ok(Mesh { positions, indices })
}

/// ✂️ Ear clipping in the plane of the polygon's Newell normal; degenerate remainders are fanned.
fn triangulate(positions: &[f64], mut ring: Vec<u32>, out: &mut Vec<u32>) {
    let at = |i: u32| point(positions, i as usize);
    if ring.len() > 3 {
        let mut n = [0.0; 3];
        for (k, &i) in ring.iter().enumerate() {
            let c = cross(sub(at(i), at(ring[0])), sub(at(ring[(k + 1) % ring.len()]), at(ring[0])));
            n = [n[0] + c[0], n[1] + c[1], n[2] + c[2]];
        }
        let turn = |a: u32, b: u32, p: u32| {
            let c = cross(sub(at(b), at(a)), sub(at(p), at(a)));
            c[0] * n[0] + c[1] * n[1] + c[2] * n[2]
        };
        let mut i = 0;
        let mut misses = 0;
        while ring.len() > 3 && misses < ring.len() {
            let len = ring.len();
            let [a, b, c] = [ring[(i + len - 1) % len], ring[i % len], ring[(i + 1) % len]];
            let ear = turn(a, b, c) > 0.0
                && ring.iter().all(|&p| [a, b, c].iter().any(|&q| at(q) == at(p)) || turn(a, b, p) < 0.0 || turn(b, c, p) < 0.0 || turn(c, a, p) < 0.0);
            if ear {
                out.extend([a, b, c]);
                ring.remove(i % len);
                misses = 0;
            } else {
                i += 1;
                misses += 1;
            }
            i %= ring.len();
        }
    }
    for k in 1..ring.len() - 1 {
        out.extend([ring[0], ring[k], ring[k + 1]]);
    }
}

/// 📤️ One `o` object per named mesh.
pub fn export_obj(objects: &[(&str, &Mesh)]) -> Result<String, CodecError> {
    let mut out = String::new();
    let mut base = 1u64;
    for (name, mesh) in objects {
        mesh.validate()?;
        let name: String = name.chars().map(|c| if c.is_whitespace() || c.is_control() || c == '#' || c == '\\' { '_' } else { c }).collect();
        let _ = writeln!(out, "o {name}");
        for p in mesh.positions.chunks_exact(3) {
            let _ = writeln!(out, "v {} {} {}", p[0], p[1], p[2]);
        }
        for t in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| base + u64::from(t[k]));
            let _ = writeln!(out, "f {a} {b} {c}");
        }
        base += (mesh.positions.len() / 3) as u64;
    }
    Ok(out)
}
