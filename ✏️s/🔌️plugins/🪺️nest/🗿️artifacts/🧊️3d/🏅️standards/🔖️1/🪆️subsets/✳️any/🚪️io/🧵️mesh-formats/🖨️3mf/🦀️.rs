//! 🖨️ 3MF core export: an OPC package in a stored zip. <https://3mf.io/specification/>

use super::{CodecError, Mesh, Pose};
use std::fmt::Write;

/// 🧩️ A mesh resource, shared by all its placed copies.
pub struct Part3mf<'a> {
    pub name: &'a str,
    pub mesh: &'a Mesh,
}

/// 📌️ A build item: `parts[part]` at `pose`.
pub struct Item3mf {
    pub part: usize,
    pub pose: Pose,
}

const TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/></Types>"#;

const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rel0" Target="/3D/3dmodel.model" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/></Relationships>"#;

/// 📤️ Millimetre 3MF package; triangles with repeated indices are dropped as the format forbids them.
pub fn export_3mf(parts: &[Part3mf], items: &[Item3mf]) -> Result<Vec<u8>, CodecError> {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<model unit=\"millimeter\" xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\"><resources>",
    );
    for (i, part) in parts.iter().enumerate() {
        part.mesh.validate()?;
        let _ = write!(xml, "<object id=\"{}\" type=\"model\" name=\"{}\"><mesh><vertices>", i + 1, escape(part.name));
        for p in part.mesh.positions.chunks_exact(3) {
            let _ = write!(xml, "<vertex x=\"{}\" y=\"{}\" z=\"{}\"/>", p[0], p[1], p[2]);
        }
        xml.push_str("</vertices><triangles>");
        let mut written = 0;
        for t in part.mesh.indices.chunks_exact(3).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]) {
            let _ = write!(xml, "<triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>", t[0], t[1], t[2]);
            written += 1;
        }
        if written == 0 {
            return Err(CodecError::Empty);
        }
        xml.push_str("</triangles></mesh></object>");
    }
    xml.push_str("</resources><build>");
    for (at, item) in items.iter().enumerate() {
        if item.part >= parts.len() {
            return Err(CodecError::UnknownPart { at });
        }
        let columns = item.pose.rotation()?;
        let matrix: Vec<String> = columns.iter().flatten().chain(&[item.pose.x, item.pose.y, item.pose.z]).map(f64::to_string).collect();
        let _ = write!(xml, "<item objectid=\"{}\" transform=\"{}\"/>", item.part + 1, matrix.join(" "));
    }
    xml.push_str("</build></model>");
    zip(&[("[Content_Types].xml", TYPES.as_bytes()), ("_rels/.rels", RELS.as_bytes()), ("3D/3dmodel.model", xml.as_bytes())])
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c if c < ' ' || c == '\u{fffe}' || c == '\u{ffff}' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// 🧮️ CRC-32 (IEEE, reflected).
pub(super) fn crc32(data: &[u8]) -> u32 {
    let table: [u32; 256] = std::array::from_fn(|i| (0..8).fold(i as u32, |c, _| if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 }));
    !data.iter().fold(!0u32, |c, &b| table[((c ^ u32::from(b)) & 255) as usize] ^ (c >> 8))
}

/// 🗜️ Deterministic zip with stored entries, without zip64.
fn zip(entries: &[(&str, &[u8])]) -> Result<Vec<u8>, CodecError> {
    let size = |n: usize| u32::try_from(n).map_err(|_| CodecError::TooLarge);
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let offset = size(out.len())?;
        let mut header = Vec::new();
        for v in [20u16, 0x0800, 0, 0, 0x0021] {
            header.extend(v.to_le_bytes());
        }
        for v in [crc32(data), size(data.len())?, size(data.len())?] {
            header.extend(v.to_le_bytes());
        }
        header.extend((name.len() as u16).to_le_bytes());
        header.extend(0u16.to_le_bytes());
        out.extend(0x0403_4b50u32.to_le_bytes());
        out.extend(&header);
        out.extend(name.as_bytes());
        out.extend(*data);
        central.extend(0x0201_4b50u32.to_le_bytes());
        central.extend(20u16.to_le_bytes());
        central.extend(&header);
        central.extend([0; 10]);
        central.extend(offset.to_le_bytes());
        central.extend(name.as_bytes());
    }
    let start = size(out.len())?;
    let length = size(central.len())?;
    out.extend(&central);
    out.extend(0x0605_4b50u32.to_le_bytes());
    for v in [0, 0, entries.len() as u16, entries.len() as u16] {
        out.extend(v.to_le_bytes());
    }
    out.extend(length.to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    size(out.len())?;
    Ok(out)
}
