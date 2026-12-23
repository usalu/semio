//! 🧊️ The geometry of a glTF 2.0 file: node hierarchy, triangle primitives and their position and index accessors.
//!
//! @see <https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html>

use super::{Fault, Soup};

const BROKEN: Fault = Fault::Broken(["the glTF structure is inconsistent", "der glTF-Aufbau ist widersprüchlich"]);
const IDENTITY: [f64; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
const HARMLESS: [&str; 4] = ["KHR_materials_", "KHR_texture_", "KHR_lights_", "KHR_mesh_quantization"];

enum Json {
    Null,
    Flag(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Self::Object(entries) => entries.iter().find(|(name, _)| name == key).map(|(_, value)| value),
            _ => None,
        }
    }

    fn list(&self, key: &str) -> &[Json] {
        match self.get(key) {
            Some(Self::List(items)) => items,
            _ => &[],
        }
    }

    fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    fn index(&self, key: &str) -> Option<usize> {
        match self.get(key) {
            Some(Self::Number(number)) if *number >= 0.0 && number.fract() == 0.0 && *number < 1e12 => Some(*number as usize),
            _ => None,
        }
    }

    fn reals<const N: usize>(&self, key: &str, default: [f64; N]) -> Result<[f64; N], Fault> {
        if self.get(key).is_none() {
            return Ok(default);
        }
        let items = self.list(key);
        let mut out = default;
        if items.len() != N {
            return Err(BROKEN);
        }
        for (target, item) in out.iter_mut().zip(items) {
            let Self::Number(number) = item else { return Err(BROKEN) };
            *target = *number;
        }
        Ok(out)
    }

    fn parse(text: &str) -> Result<Json, Fault> {
        let mut at = 0;
        let value = Self::value(text.as_bytes(), &mut at, 0)?;
        space(text.as_bytes(), &mut at);
        if at == text.len() { Ok(value) } else { Err(BROKEN) }
    }

    fn value(bytes: &[u8], at: &mut usize, depth: usize) -> Result<Json, Fault> {
        space(bytes, at);
        let first = *bytes.get(*at).ok_or(BROKEN)?;
        if depth > 128 {
            return Err(BROKEN);
        }
        Ok(match first {
            b'{' | b'[' => {
                let end = if first == b'{' { b'}' } else { b']' };
                let (mut items, mut entries) = (Vec::new(), Vec::new());
                *at += 1;
                space(bytes, at);
                if bytes.get(*at) == Some(&end) {
                    *at += 1;
                } else {
                    loop {
                        if first == b'{' {
                            let Self::Text(key) = Self::value(bytes, at, depth + 1)? else { return Err(BROKEN) };
                            space(bytes, at);
                            if bytes.get(*at) != Some(&b':') {
                                return Err(BROKEN);
                            }
                            *at += 1;
                            entries.push((key, Self::value(bytes, at, depth + 1)?));
                        } else {
                            items.push(Self::value(bytes, at, depth + 1)?);
                        }
                        space(bytes, at);
                        let next = *bytes.get(*at).ok_or(BROKEN)?;
                        *at += 1;
                        if next == end {
                            break;
                        }
                        if next != b',' {
                            return Err(BROKEN);
                        }
                    }
                }
                if first == b'{' { Self::Object(entries) } else { Self::List(items) }
            }
            b'"' => {
                let mut out = Vec::new();
                *at += 1;
                loop {
                    let byte = *bytes.get(*at).ok_or(BROKEN)?;
                    *at += 1;
                    match byte {
                        b'"' => break,
                        b'\\' => {
                            let escape = *bytes.get(*at).ok_or(BROKEN)?;
                            *at += 1;
                            match escape {
                                b'n' => out.push(b'\n'),
                                b't' => out.push(b'\t'),
                                b'r' => out.push(b'\r'),
                                b'b' => out.push(8),
                                b'f' => out.push(12),
                                b'u' => {
                                    let digits = bytes.get(*at..*at + 4).and_then(|digits| std::str::from_utf8(digits).ok()).and_then(|digits| u32::from_str_radix(digits, 16).ok()).ok_or(BROKEN)?;
                                    *at += 4;
                                    out.extend(char::from_u32(digits).unwrap_or('\u{fffd}').to_string().bytes());
                                }
                                other => out.push(other),
                            }
                        }
                        other => out.push(other),
                    }
                }
                Self::Text(String::from_utf8(out).map_err(|_| BROKEN)?)
            }
            _ => {
                let start = *at;
                while bytes.get(*at).is_some_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.')) {
                    *at += 1;
                }
                match std::str::from_utf8(&bytes[start..*at]).unwrap_or_default() {
                    "true" => Self::Flag(true),
                    "false" => Self::Flag(false),
                    "null" => Self::Null,
                    word => Self::Number(word.parse().ok().filter(|number: &f64| number.is_finite()).ok_or(BROKEN)?),
                }
            }
        })
    }
}

fn space(bytes: &[u8], at: &mut usize) {
    while bytes.get(*at).is_some_and(u8::is_ascii_whitespace) {
        *at += 1;
    }
}

struct Accessor {
    buffer: usize,
    offset: usize,
    stride: usize,
    count: usize,
    component: usize,
    normalized: bool,
}

impl Accessor {
    fn read(&self, buffers: &[Vec<u8>], row: usize, lane: usize) -> f64 {
        let size = component_size(self.component);
        let at = self.offset + row * self.stride + lane * size;
        let mut raw = [0u8; 4];
        raw[..size].copy_from_slice(&buffers[self.buffer][at..at + size]);
        let (value, scale) = match self.component {
            5120 => (f64::from(raw[0] as i8), 127.0),
            5121 => (f64::from(raw[0]), 255.0),
            5122 => (f64::from(i16::from_le_bytes([raw[0], raw[1]])), 32767.0),
            5123 => (f64::from(u16::from_le_bytes([raw[0], raw[1]])), 65535.0),
            5125 => (f64::from(u32::from_le_bytes(raw)), 1.0),
            _ => (f64::from(f32::from_le_bytes(raw)), 1.0),
        };
        if self.normalized { (value / scale).max(-1.0) } else { value }
    }
}

fn component_size(component: usize) -> usize {
    match component {
        5120 | 5121 => 1,
        5122 | 5123 => 2,
        _ => 4,
    }
}

struct Draw {
    matrix: [f64; 16],
    mode: usize,
    positions: Accessor,
    indices: Option<Accessor>,
}

/// 🧊️ A parsed scene, emitted one vertex or triangle per record.
pub struct Gltf {
    buffers: Vec<Vec<u8>>,
    draws: Vec<Draw>,
    draw: usize,
    at: usize,
    vertices: Vec<u32>,
}

impl Gltf {
    /// 📥️ Reads the container, the buffers and the scene.
    pub fn open(bytes: &[u8]) -> Result<Self, Fault> {
        let (json, binary) = container(bytes)?;
        let root = Json::parse(std::str::from_utf8(json).map_err(|_| BROKEN)?)?;
        if root.get("asset").and_then(|asset| asset.get("version")).and_then(Json::text).is_none_or(|version| !version.starts_with("2.")) {
            return Err(Fault::Unsupported(["only glTF 2 is read", "nur glTF 2 wird gelesen"]));
        }
        if root.list("extensionsRequired").iter().any(|name| name.text().is_none_or(|name| !HARMLESS.iter().any(|prefix| name.starts_with(prefix)))) {
            return Err(Fault::Unsupported(["the glTF requires an extension, such as mesh compression", "die glTF-Datei verlangt eine Erweiterung, etwa Netzkompression"]));
        }
        let buffers = root
            .list("buffers")
            .iter()
            .enumerate()
            .map(|(index, buffer)| {
                let data = match buffer.get("uri").and_then(Json::text) {
                    None => binary.filter(|_| index == 0).ok_or(BROKEN)?.to_vec(),
                    Some(uri) => base64(uri.strip_prefix("data:").and_then(|uri| uri.split_once(";base64,")).ok_or(Fault::Unsupported(["the glTF keeps its data in other files; link a GLB instead", "die glTF-Datei hält ihre Daten in anderen Dateien; bitte eine GLB verknüpfen"]))?.1)?,
                };
                (data.len() >= buffer.index("byteLength").ok_or(BROKEN)?).then_some(data).ok_or(Fault::Broken(["a glTF buffer is shorter than declared", "ein glTF-Puffer ist kürzer als angegeben"]))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let nodes = root.list("nodes");
        let mut roots: Vec<usize> = Vec::new();
        let scene = root.list("scenes").get(root.index("scene").unwrap_or(0));
        match scene {
            Some(scene) => roots.extend(scene.list("nodes").iter().map(|node| if let Json::Number(number) = node { *number as usize } else { usize::MAX })),
            None => roots.extend(0..nodes.len()),
        }
        let mut pending: Vec<(usize, [f64; 16])> = roots.into_iter().rev().map(|node| (node, IDENTITY)).collect();
        let mut draws = Vec::new();
        let mut visited = 0;
        while let Some((index, parent)) = pending.pop() {
            let node = nodes.get(index).ok_or(BROKEN)?;
            visited += 1;
            if visited > 100_000 {
                return Err(Fault::Broken(["the glTF node tree loops", "der glTF-Knotenbaum enthält eine Schleife"]));
            }
            let matrix = multiply(&parent, &local(node)?);
            if let Some(mesh) = node.index("mesh") {
                for primitive in root.list("meshes").get(mesh).ok_or(BROKEN)?.list("primitives") {
                    let mode = primitive.index("mode").unwrap_or(4);
                    let Some(position) = primitive.get("attributes").and_then(|attributes| attributes.index("POSITION")) else { continue };
                    if (4..=6).contains(&mode) {
                        let positions = accessor(&root, &buffers, position, 3)?;
                        let indices = primitive.index("indices").map(|indices| accessor(&root, &buffers, indices, 1)).transpose()?;
                        draws.push(Draw { matrix, mode, positions, indices });
                    }
                }
            }
            for child in node.list("children").iter().rev() {
                let Json::Number(child) = child else { return Err(BROKEN) };
                pending.push((*child as usize, matrix));
            }
        }
        Ok(Self { buffers, draws, draw: 0, at: 0, vertices: Vec::new() })
    }

    /// 📊️ Vertices and corners to emit.
    pub fn size(&self) -> usize {
        self.draws.iter().map(|draw| draw.positions.count + draw.indices.as_ref().map_or(draw.positions.count, |indices| indices.count) / 3).sum::<usize>() + 1
    }

    /// 👣️ Emits one vertex or one triangle; `true` when nothing is left.
    pub fn record(&mut self, soup: &mut Soup) -> Result<bool, Fault> {
        let Some(draw) = self.draws.get(self.draw) else { return Ok(true) };
        if self.vertices.len() < draw.positions.count {
            let local: [f64; 3] = std::array::from_fn(|lane| draw.positions.read(&self.buffers, self.vertices.len(), lane));
            let m = &draw.matrix;
            self.vertices.push(soup.vertex(std::array::from_fn(|row| m[row] * local[0] + m[4 + row] * local[1] + m[8 + row] * local[2] + m[12 + row]))?);
            return Ok(false);
        }
        let count = draw.indices.as_ref().map_or(draw.positions.count, |indices| indices.count);
        let triangles = if draw.mode == 4 { count / 3 } else { count.saturating_sub(2) };
        if self.at < triangles {
            let places = match draw.mode {
                4 => [self.at * 3, self.at * 3 + 1, self.at * 3 + 2],
                5 => [self.at, self.at + 1 + self.at % 2, self.at + 2 - self.at % 2],
                _ => [self.at + 1, self.at + 2, 0],
            };
            let mut corners = [0; 3];
            for (corner, place) in corners.iter_mut().zip(places) {
                let vertex = draw.indices.as_ref().map_or(place, |indices| indices.read(&self.buffers, place, 0) as usize);
                *corner = *self.vertices.get(vertex).ok_or(Fault::Broken(["a face names a missing vertex", "eine Fläche verweist auf eine fehlende Ecke"]))?;
            }
            soup.triangle(corners)?;
            self.at += 1;
            return Ok(false);
        }
        self.vertices.clear();
        (self.draw, self.at) = (self.draw + 1, 0);
        Ok(self.draw == self.draws.len())
    }
}

fn container(bytes: &[u8]) -> Result<(&[u8], Option<&[u8]>), Fault> {
    if !bytes.starts_with(b"glTF") {
        return Ok((bytes, None));
    }
    let word = |at: usize| bytes.get(at..at + 4).map(|word| u32::from_le_bytes([word[0], word[1], word[2], word[3]]) as usize).ok_or(Fault::Broken(["the GLB is cut short", "die GLB ist abgeschnitten"]));
    if word(4)? != 2 {
        return Err(Fault::Unsupported(["only glTF 2 is read", "nur glTF 2 wird gelesen"]));
    }
    if word(8)? > bytes.len() {
        return Err(Fault::Broken(["the GLB is cut short", "die GLB ist abgeschnitten"]));
    }
    let chunk = |at: usize, kind: &[u8]| -> Result<&[u8], Fault> {
        let length = word(at)?;
        if bytes.get(at + 4..at + 8) != Some(kind) {
            return Err(Fault::Broken(["a GLB chunk is out of order", "ein GLB-Abschnitt steht an falscher Stelle"]));
        }
        bytes.get(at + 8..(at + 8).saturating_add(length)).ok_or(Fault::Broken(["the GLB is cut short", "die GLB ist abgeschnitten"]))
    };
    let json = chunk(12, b"JSON")?;
    let next = 20 + json.len();
    let binary = if next < word(8)? { Some(chunk(next, b"BIN\0")?) } else { None };
    Ok((json, binary))
}

fn accessor(root: &Json, buffers: &[Vec<u8>], index: usize, lanes: usize) -> Result<Accessor, Fault> {
    let accessor = root.list("accessors").get(index).ok_or(BROKEN)?;
    if accessor.get("sparse").is_some() {
        return Err(Fault::Unsupported(["sparse glTF accessors are not read", "dünn besetzte glTF-Accessoren werden nicht gelesen"]));
    }
    let component = accessor.index("componentType").filter(|component| [5120, 5121, 5122, 5123, 5125, 5126].contains(component)).ok_or(BROKEN)?;
    if accessor.get("type").and_then(Json::text) != Some(["SCALAR", "", "VEC3"][lanes - 1]) {
        return Err(BROKEN);
    }
    let view = root.list("bufferViews").get(accessor.index("bufferView").ok_or(BROKEN)?).ok_or(BROKEN)?;
    let buffer = view.index("buffer").filter(|buffer| *buffer < buffers.len()).ok_or(BROKEN)?;
    let count = accessor.index("count").ok_or(BROKEN)?;
    let width = component_size(component) * lanes;
    let stride = view.index("byteStride").unwrap_or(width);
    let offset = view.index("byteOffset").unwrap_or(0) + accessor.index("byteOffset").unwrap_or(0);
    let end = count.checked_sub(1).map_or(Some(offset), |rows| rows.checked_mul(stride).and_then(|size| size.checked_add(offset + width)));
    if stride < width || end.is_none_or(|end| end > buffers[buffer].len()) {
        return Err(Fault::Broken(["a glTF accessor reads past its buffer", "ein glTF-Accessor liest über seinen Puffer hinaus"]));
    }
    Ok(Accessor { buffer, offset, stride, count, component, normalized: matches!(accessor.get("normalized"), Some(Json::Flag(true))) })
}

fn local(node: &Json) -> Result<[f64; 16], Fault> {
    if node.get("matrix").is_some() {
        return node.reals("matrix", IDENTITY);
    }
    let [x, y, z, w] = node.reals("rotation", [0.0, 0.0, 0.0, 1.0])?;
    let [sx, sy, sz] = node.reals("scale", [1.0; 3])?;
    let [tx, ty, tz] = node.reals("translation", [0.0; 3])?;
    Ok([
        (1.0 - 2.0 * (y * y + z * z)) * sx,
        2.0 * (x * y + z * w) * sx,
        2.0 * (x * z - y * w) * sx,
        0.0,
        2.0 * (x * y - z * w) * sy,
        (1.0 - 2.0 * (x * x + z * z)) * sy,
        2.0 * (y * z + x * w) * sy,
        0.0,
        2.0 * (x * z + y * w) * sz,
        2.0 * (y * z - x * w) * sz,
        (1.0 - 2.0 * (x * x + y * y)) * sz,
        0.0,
        tx,
        ty,
        tz,
        1.0,
    ])
}

fn multiply(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    std::array::from_fn(|cell| (0..4).map(|k| a[k * 4 + cell % 4] * b[cell / 4 * 4 + k]).sum())
}

fn base64(text: &str) -> Result<Vec<u8>, Fault> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut word, mut bits) = (0u32, 0);
    for byte in text.bytes().take_while(|byte| *byte != b'=') {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(Fault::Broken(["the embedded glTF data is not base64", "die eingebetteten glTF-Daten sind kein Base64"])),
        };
        word = word << 6 | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((word >> bits) as u8);
        }
    }
    Ok(out)
}
