//! 📤️ `s.nest.nest2d` parts → RFC 4180 part list, the same in every language: field tokens, decimal point, CRLF.
//! 📎 https://www.rfc-editor.org/rfc/rfc4180

use super::fields::{path_data, path_data_all, part_field, PART_FIELDS};
use super::geometry::{bounds, flatten, number, FLATTEN_TOLERANCE};
use crate::schema::snapshot::Nest2dSnapshot;

fn field(value: &str) -> String {
    if value.contains([',', ';', '"', '\n', '\r']) || value.starts_with(' ') || value.ends_with(' ') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// 🛫️ One header record and one record per part; `width` and `height` are the outline's bounding box.
pub fn serialize(snapshot: &Nest2dSnapshot) -> String {
    let mut out = PART_FIELDS.iter().copied().chain(["width", "height", "outline", "holes"]).collect::<Vec<_>>().join(",");
    out.push_str("\r\n");
    for part in &snapshot.parts {
        let b = bounds(flatten(&part.outline, FLATTEN_TOLERANCE));
        let holes = path_data_all(&part.holes);
        let values = PART_FIELDS.iter().map(|f| part_field(part, f)).chain([number(b[2] - b[0]), number(b[3] - b[1]), path_data(&part.outline), holes]);
        out.push_str(&values.map(|v| field(&v)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    out
}

/// 🛫️ The CSV bytes.
pub fn serialize_bytes(snapshot: &Nest2dSnapshot) -> Vec<u8> {
    serialize(snapshot).into_bytes()
}
