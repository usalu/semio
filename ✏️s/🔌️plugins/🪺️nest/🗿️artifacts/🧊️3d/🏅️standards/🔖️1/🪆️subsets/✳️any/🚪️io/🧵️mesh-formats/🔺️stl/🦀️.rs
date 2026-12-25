//! 🔺️ STL import (ASCII and binary) and export. <https://en.wikipedia.org/wiki/STL_(file_format)>

use super::{cross, sub, CodecError, Mesh};
use std::collections::HashMap;
use std::fmt::Write;

/// 🧲️ Merges corners with identical coordinates into shared vertices.
#[derive(Default)]
struct Welder {
    mesh: Mesh,
    seen: HashMap<[u64; 3], u32>,
}

impl Welder {
    fn push(&mut self, p: [f64; 3]) -> Result<(), CodecError> {
        if !p.iter().all(|v| v.is_finite()) {
            return Err(CodecError::NonFinite { at: self.mesh.indices.len() / 3 });
        }
        let p = p.map(|v| v + 0.0);
        let next = u32::try_from(self.mesh.positions.len() / 3).map_err(|_| CodecError::TooLarge)?;
        let index = *self.seen.entry(p.map(f64::to_bits)).or_insert(next);
        if index == next {
            self.mesh.positions.extend(p);
        }
        self.mesh.indices.push(index);
        Ok(())
    }

    fn finish(self) -> Result<Mesh, CodecError> {
        if self.mesh.indices.is_empty() {
            Err(CodecError::Empty)
        } else {
            Ok(self.mesh)
        }
    }
}

/// 📥️ Reads binary STL when the size matches its triangle count, else ASCII STL when it starts with `solid`. Stored normals are ignored.
pub fn import_stl(bytes: &[u8]) -> Result<Mesh, CodecError> {
    let expected = bytes.get(80..84).map(|c| 84 + 50 * u64::from(u32::from_le_bytes([c[0], c[1], c[2], c[3]])));
    let found = bytes.len() as u64;
    let ascii = bytes.trim_ascii_start().get(..5).is_some_and(|h| h.eq_ignore_ascii_case(b"solid"));
    if expected == Some(found) {
        binary(&bytes[84..])
    } else if ascii {
        self::ascii(std::str::from_utf8(bytes).map_err(|_| CodecError::NotUtf8)?)
    } else {
        Err(CodecError::Truncated { expected: expected.unwrap_or(84), found })
    }
}

fn binary(records: &[u8]) -> Result<Mesh, CodecError> {
    let mut welder = Welder::default();
    for record in records.chunks_exact(50) {
        for corner in record[12..48].chunks_exact(12) {
            welder.push([0, 4, 8].map(|o| f64::from(f32::from_le_bytes([corner[o], corner[o + 1], corner[o + 2], corner[o + 3]]))))?;
        }
    }
    welder.finish()
}

/// 📜️ Line-aware token cursor.
struct Lines<'a> {
    lines: std::iter::Enumerate<std::str::Lines<'a>>,
    number: usize,
}

impl<'a> Lines<'a> {
    fn next(&mut self) -> Option<std::str::SplitAsciiWhitespace<'a>> {
        for (i, line) in self.lines.by_ref() {
            self.number = i + 1;
            if !line.trim_ascii().is_empty() {
                return Some(line.split_ascii_whitespace());
            }
        }
        self.number += 1;
        None
    }

    fn expect(&mut self, words: &'static str) -> Result<std::str::SplitAsciiWhitespace<'a>, CodecError> {
        let fail = |line| CodecError::Syntax { line, expected: words };
        let mut tokens = self.next().ok_or(fail(self.number))?;
        for word in words.split(' ') {
            if !tokens.next().is_some_and(|t| t.eq_ignore_ascii_case(word)) {
                return Err(fail(self.number));
            }
        }
        Ok(tokens)
    }
}

fn ascii(text: &str) -> Result<Mesh, CodecError> {
    let mut lines = Lines { lines: text.lines().enumerate(), number: 0 };
    let mut welder = Welder::default();
    lines.expect("solid")?;
    loop {
        let mut tokens = lines.next().ok_or(CodecError::Syntax { line: lines.number, expected: "endsolid" })?;
        match tokens.next() {
            Some(t) if t.eq_ignore_ascii_case("endsolid") => match lines.next() {
                None => break,
                Some(t) if t.clone().next().is_some_and(|t| t.eq_ignore_ascii_case("solid")) => continue,
                Some(_) => return Err(CodecError::Syntax { line: lines.number, expected: "solid" }),
            },
            Some(t) if t.eq_ignore_ascii_case("facet") => {}
            _ => return Err(CodecError::Syntax { line: lines.number, expected: "facet" }),
        }
        lines.expect("outer loop")?;
        for _ in 0..3 {
            let mut tokens = lines.expect("vertex")?;
            let mut p = [0.0; 3];
            for v in &mut p {
                *v = tokens.next().and_then(|t| t.parse().ok()).ok_or(CodecError::Number { line: lines.number })?;
            }
            welder.push(p)?;
        }
        lines.expect("endloop")?;
        lines.expect("endfacet")?;
    }
    welder.finish()
}

fn normal([a, b, c]: [[f64; 3]; 3]) -> [f64; 3] {
    let n = cross(sub(b, a), sub(c, a));
    let len = n.iter().map(|v| v * v).sum::<f64>().sqrt();
    if len.is_finite() && len > 0.0 {
        n.map(|v| v / len)
    } else {
        [0.0; 3]
    }
}

/// 📤️ ASCII STL with normals from the winding.
pub fn export_stl_ascii(name: &str, mesh: &Mesh) -> Result<String, CodecError> {
    mesh.validate()?;
    let name: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let mut out = format!("solid {name}\n");
    for t in mesh.triangles() {
        let [x, y, z] = normal(t);
        let _ = writeln!(out, "facet normal {x} {y} {z}\nouter loop");
        for [x, y, z] in t {
            let _ = writeln!(out, "vertex {x} {y} {z}");
        }
        out.push_str("endloop\nendfacet\n");
    }
    let _ = writeln!(out, "endsolid {name}");
    Ok(out)
}

/// 💾️ Binary STL (32-bit floats).
pub fn export_stl_binary(mesh: &Mesh) -> Result<Vec<u8>, CodecError> {
    mesh.validate()?;
    let count = mesh.indices.len() / 3;
    let mut out = vec![0u8; 80];
    out[..11].copy_from_slice(b"semio nest3");
    out.extend((count as u32).to_le_bytes());
    for (at, t) in mesh.triangles().enumerate() {
        for v in [normal(t), t[0], t[1], t[2]].into_iter().flatten() {
            let v = v as f32;
            if !v.is_finite() {
                return Err(CodecError::NonFinite { at });
            }
            out.extend(v.to_le_bytes());
        }
        out.extend([0, 0]);
    }
    Ok(out)
}
