//! 📥️ Resumable std-only mesh decoders for OBJ, STL, PLY and glTF 2.0, all feeding one welded triangle soup.
//!
//! @see 🧊️ `🧊️gltf/🦀️.rs` for glTF and GLB.

#[path = "🧊️gltf/🦀️.rs"]
mod gltf;

use std::collections::{HashMap, HashSet};

/// 📏️ The most triangles one card draws.
pub const MAXIMUM_TRIANGLES: usize = 1_000_000;

/// ⛔️ Why bytes are no mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    Broken([&'static str; 2]),
    Unsupported([&'static str; 2]),
    Empty,
    TooLarge,
}

/// 🔺️ Triangles over vertices that are shared whenever their positions are equal.
#[derive(Default)]
pub struct Soup {
    pub positions: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    welded: HashMap<[u64; 3], u32>,
    seen: HashSet<[u32; 3]>,
}

impl Soup {
    /// 📍️ The index of the vertex at `position`.
    pub fn vertex(&mut self, position: [f64; 3]) -> Result<u32, Fault> {
        if !position.iter().all(|value| value.is_finite() && value.abs() < 1e18) {
            return Err(Fault::Broken(["a vertex is not a finite number", "eine Ecke ist keine endliche Zahl"]));
        }
        let key = position.map(|value| (value + 0.0).to_bits());
        let next = self.positions.len() as u32;
        let index = *self.welded.entry(key).or_insert(next);
        if index == next {
            self.positions.push(position);
        }
        Ok(index)
    }

    /// 🔺️ Adds one triangle unless it has no area or is already there.
    pub fn triangle(&mut self, corners: [u32; 3]) -> Result<(), Fault> {
        let [a, b, c] = corners.map(|corner| self.positions.get(corner as usize).copied());
        let (Some(a), Some(b), Some(c)) = (a, b, c) else { return Err(Fault::Broken(["a face names a missing vertex", "eine Fläche verweist auf eine fehlende Ecke"])) };
        let (u, v) = (std::array::from_fn::<f64, 3, _>(|axis| b[axis] - a[axis]), std::array::from_fn::<f64, 3, _>(|axis| c[axis] - a[axis]));
        let cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let mut key = corners;
        key.sort_unstable();
        if cross.iter().map(|value| value * value).sum::<f64>() > 0.0 && self.seen.insert(key) {
            if self.triangles.len() == MAXIMUM_TRIANGLES {
                return Err(Fault::TooLarge);
            }
            self.triangles.push(corners);
        }
        Ok(())
    }

    /// 🔷️ Adds a planar, possibly concave polygon by clipping its ears.
    pub fn polygon(&mut self, corners: &[u32]) -> Result<(), Fault> {
        if corners.len() < 4 {
            return if let [a, b, c] = *corners { self.triangle([a, b, c]) } else { Err(Fault::Broken(["a face has fewer than three corners", "eine Fläche hat weniger als drei Ecken"])) };
        }
        if corners.len() > 4096 {
            return Err(Fault::Unsupported(["a face has more than 4096 corners", "eine Fläche hat mehr als 4096 Ecken"]));
        }
        let points: Vec<[f64; 3]> = corners.iter().map(|corner| self.positions.get(*corner as usize).copied().ok_or(Fault::Broken(["a face names a missing vertex", "eine Fläche verweist auf eine fehlende Ecke"]))).collect::<Result<_, _>>()?;
        let mut normal = [0.0f64; 3];
        for (index, a) in points.iter().enumerate() {
            let b = points[(index + 1) % points.len()];
            for axis in 0..3 {
                let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                normal[axis] += (a[u] - b[u]) * (a[v] + b[v]);
            }
        }
        let axis = (0..3).max_by(|a, b| normal[*a].abs().total_cmp(&normal[*b].abs())).unwrap_or(2);
        let turn = normal[axis].signum();
        let flat: Vec<[f64; 2]> = points.iter().map(|point| [point[(axis + 1) % 3], point[(axis + 2) % 3]]).collect();
        let area = |a: usize, b: usize, c: usize| turn * ((flat[b][0] - flat[a][0]) * (flat[c][1] - flat[a][1]) - (flat[b][1] - flat[a][1]) * (flat[c][0] - flat[a][0]));
        let mut ring: Vec<usize> = (0..corners.len()).collect();
        while ring.len() > 3 {
            let count = ring.len();
            let ear = (0..count).find(|at| {
                let (a, b, c) = (ring[(at + count - 1) % count], ring[*at], ring[(at + 1) % count]);
                area(a, b, c) > 0.0 && ring.iter().all(|&p| [a, b, c].contains(&p) || flat[p] == flat[a] || flat[p] == flat[b] || flat[p] == flat[c] || area(a, b, p) < 0.0 || area(b, c, p) < 0.0 || area(c, a, p) < 0.0)
            });
            let at = ear.unwrap_or(0);
            let (a, b, c) = (ring[(at + count - 1) % count], ring[at], ring[(at + 1) % count]);
            self.triangle([corners[a], corners[b], corners[c]])?;
            ring.remove(at);
        }
        self.triangle([corners[ring[0]], corners[ring[1]], corners[ring[2]]])
    }
}

/// 🧵️ One decoder between two turns.
pub struct Decoder {
    bytes: Vec<u8>,
    at: usize,
    state: State,
}

enum State {
    Cube,
    Obj { vertices: Vec<u32> },
    StlText { corners: Vec<u32>, closed: bool },
    StlBinary { left: usize },
    Ply(Box<Ply>),
    Gltf(Box<gltf::Gltf>),
}

impl Decoder {
    /// 🎲️ The unit cube a card without an asset shows.
    pub fn cube() -> Self {
        Self { bytes: Vec::new(), at: 0, state: State::Cube }
    }

    /// 🔎️ Recognizes the format from the bytes, with the media type as a hint.
    pub fn open(mime: &str, bytes: Vec<u8>) -> Result<Self, Fault> {
        let mime = mime.to_ascii_lowercase();
        let start = if bytes.starts_with(&[0xef, 0xbb, 0xbf]) { 3 } else { 0 };
        let head = bytes[start..].iter().position(|byte| !byte.is_ascii_whitespace()).map_or(&bytes[..0], |at| &bytes[start + at..]);
        let records = bytes.get(80..84).map(|count| u32::from_le_bytes([count[0], count[1], count[2], count[3]]) as usize);
        let exact = records.is_some_and(|count| count.checked_mul(50).and_then(|size| size.checked_add(84)) == Some(bytes.len()));
        let state = if bytes.starts_with(b"glTF") || head.starts_with(b"{") {
            State::Gltf(Box::new(gltf::Gltf::open(&bytes[if bytes.starts_with(b"glTF") { 0 } else { start }..])?))
        } else if head.starts_with(b"ply") {
            let (ply, at) = Ply::open(&bytes)?;
            return Ok(Self { bytes, at, state: State::Ply(Box::new(ply)) });
        } else if exact {
            let left = records.unwrap_or_default();
            if left > MAXIMUM_TRIANGLES {
                return Err(Fault::TooLarge);
            }
            return Ok(Self { bytes, at: 84, state: State::StlBinary { left } });
        } else if head.starts_with(b"solid") {
            State::StlText { corners: Vec::new(), closed: false }
        } else if mime.contains("stl") || mime.contains("ply") || mime.contains("gltf") || bytes.contains(&0) {
            return Err(Fault::Broken(["the file is cut short or not a mesh", "die Datei ist abgeschnitten oder kein Netz"]));
        } else {
            State::Obj { vertices: Vec::new() }
        };
        Ok(Self { bytes, at: start, state })
    }

    /// 📊️ A measure of the whole input, in the units `step` spends.
    pub fn size(&self) -> usize {
        match &self.state {
            State::Cube => 12,
            State::Gltf(gltf) => gltf.size(),
            _ => self.bytes.len() / 32 + 1,
        }
    }

    /// 👣️ Decodes until `left` is spent; `true` once the soup is complete.
    pub fn step(&mut self, soup: &mut Soup, left: &mut usize) -> Result<bool, Fault> {
        loop {
            let done = match &mut self.state {
                State::Cube => {
                    cube(soup)?;
                    true
                }
                State::Obj { vertices } => match line(&self.bytes, &mut self.at) {
                    Some(text) => {
                        obj(text, vertices, soup)?;
                        false
                    }
                    None => true,
                },
                State::StlText { corners, closed } => match line(&self.bytes, &mut self.at) {
                    Some(text) => {
                        stl(text, corners, closed, soup)?;
                        false
                    }
                    None if *closed => true,
                    None => return Err(Fault::Broken(["the STL text ends before endsolid", "der STL-Text endet vor endsolid"])),
                },
                State::StlBinary { left: records } => {
                    if *records > 0 {
                        let record = &self.bytes[self.at..self.at + 50];
                        let mut corners = [0; 3];
                        for (index, corner) in corners.iter_mut().enumerate() {
                            *corner = soup.vertex(std::array::from_fn(|axis| {
                                let at = 12 + index * 12 + axis * 4;
                                f64::from(f32::from_le_bytes([record[at], record[at + 1], record[at + 2], record[at + 3]]))
                            }))?;
                        }
                        soup.triangle(corners)?;
                        self.at += 50;
                        *records -= 1;
                    }
                    *records == 0
                }
                State::Ply(ply) => ply.record(&self.bytes, &mut self.at, soup)?,
                State::Gltf(gltf) => gltf.record(soup)?,
            };
            *left = left.saturating_sub(1);
            if done {
                return if soup.triangles.is_empty() { Err(Fault::Empty) } else { Ok(true) };
            }
            if *left == 0 {
                return Ok(false);
            }
        }
    }
}

fn cube(soup: &mut Soup) -> Result<(), Fault> {
    let mut corners = [0; 8];
    for (index, corner) in corners.iter_mut().enumerate() {
        *corner = soup.vertex(std::array::from_fn(|axis| if index >> axis & 1 == 1 { 0.5 } else { -0.5 }))?;
    }
    for face in [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]] {
        soup.polygon(&face.map(|index: usize| corners[index]))?;
    }
    Ok(())
}

fn line<'a>(bytes: &'a [u8], at: &mut usize) -> Option<&'a [u8]> {
    let rest = bytes.get(*at..).filter(|rest| !rest.is_empty())?;
    let end = rest.iter().position(|byte| *byte == b'\n').unwrap_or(rest.len());
    *at += end + 1;
    Some(&rest[..end])
}

fn words(text: &[u8]) -> impl Iterator<Item = &str> {
    text.split(u8::is_ascii_whitespace).filter(|word| !word.is_empty()).map(|word| std::str::from_utf8(word).unwrap_or("\u{fffd}"))
}

fn real(word: Option<&str>) -> Result<f64, Fault> {
    word.and_then(|word| word.parse().ok()).ok_or(Fault::Broken(["a number is missing or unreadable", "eine Zahl fehlt oder ist unlesbar"]))
}

fn obj(text: &[u8], vertices: &mut Vec<u32>, soup: &mut Soup) -> Result<(), Fault> {
    let mut words = words(text);
    match words.next() {
        Some("v") => {
            let position = [real(words.next())?, real(words.next())?, real(words.next())?];
            vertices.push(soup.vertex(position)?);
        }
        Some("f") => {
            let corners = words
                .take_while(|word| !word.starts_with('#'))
                .filter(|word| *word != "\\")
                .map(|word| {
                    let index: i64 = word.split('/').next().and_then(|index| index.parse().ok()).ok_or(Fault::Broken(["a face index is unreadable", "ein Flächenindex ist unlesbar"]))?;
                    let at = if index < 0 { vertices.len() as i64 + index } else { index - 1 };
                    usize::try_from(at).ok().and_then(|at| vertices.get(at).copied()).ok_or(Fault::Broken(["a face names a missing vertex", "eine Fläche verweist auf eine fehlende Ecke"]))
                })
                .collect::<Result<Vec<_>, _>>()?;
            soup.polygon(&corners)?;
        }
        _ => {}
    }
    Ok(())
}

fn stl(text: &[u8], corners: &mut Vec<u32>, closed: &mut bool, soup: &mut Soup) -> Result<(), Fault> {
    let mut words = words(text);
    match words.next() {
        Some("vertex") => {
            let position = [real(words.next())?, real(words.next())?, real(words.next())?];
            corners.push(soup.vertex(position)?);
        }
        Some("endloop") => {
            soup.polygon(corners)?;
            corners.clear();
        }
        Some("endsolid") => *closed = true,
        Some("solid") => *closed = false,
        _ => {}
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Scalar {
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    F32,
    F64,
}

impl Scalar {
    fn named(name: &str) -> Result<Self, Fault> {
        Ok(match name {
            "char" | "int8" => Self::I8,
            "uchar" | "uint8" => Self::U8,
            "short" | "int16" => Self::I16,
            "ushort" | "uint16" => Self::U16,
            "int" | "int32" => Self::I32,
            "uint" | "uint32" => Self::U32,
            "float" | "float32" => Self::F32,
            "double" | "float64" => Self::F64,
            _ => return Err(Fault::Broken(["the PLY header names an unknown type", "der PLY-Kopf nennt einen unbekannten Typ"])),
        })
    }
}

struct Property {
    name: String,
    count: Option<Scalar>,
    kind: Scalar,
}

struct Element {
    name: String,
    count: usize,
    properties: Vec<Property>,
}

#[derive(Clone, Copy, PartialEq)]
enum PlyFormat {
    Ascii,
    Little,
    Big,
}

struct Ply {
    format: PlyFormat,
    elements: Vec<Element>,
    element: usize,
    row: usize,
    vertices: Vec<u32>,
}

impl Ply {
    fn open(bytes: &[u8]) -> Result<(Self, usize), Fault> {
        let mut at = 0;
        let mut format = None;
        let mut elements: Vec<Element> = Vec::new();
        loop {
            let text = line(bytes, &mut at).ok_or(Fault::Broken(["the PLY header does not end", "der PLY-Kopf endet nicht"]))?;
            let mut words = words(text);
            match words.next() {
                Some("format") => {
                    format = Some(match words.next() {
                        Some("ascii") => PlyFormat::Ascii,
                        Some("binary_little_endian") => PlyFormat::Little,
                        Some("binary_big_endian") => PlyFormat::Big,
                        _ => return Err(Fault::Unsupported(["the PLY encoding is unknown", "die PLY-Kodierung ist unbekannt"])),
                    });
                }
                Some("element") => {
                    let name = words.next().unwrap_or_default().to_owned();
                    let count = words.next().and_then(|count| count.parse().ok()).ok_or(Fault::Broken(["a PLY element has no count", "einem PLY-Element fehlt die Anzahl"]))?;
                    elements.push(Element { name, count, properties: Vec::new() });
                }
                Some("property") => {
                    let mut kind = words.next().unwrap_or_default();
                    let count = (kind == "list").then(|| Scalar::named(words.next().unwrap_or_default())).transpose()?;
                    if count.is_some() {
                        kind = words.next().unwrap_or_default();
                    }
                    let property = Property { kind: Scalar::named(kind)?, count, name: words.next().unwrap_or_default().to_owned() };
                    elements.last_mut().ok_or(Fault::Broken(["a PLY property has no element", "eine PLY-Eigenschaft gehört zu keinem Element"]))?.properties.push(property);
                }
                Some("end_header") => break,
                _ => {}
            }
        }
        let format = format.ok_or(Fault::Broken(["the PLY header names no format", "der PLY-Kopf nennt kein Format"]))?;
        if elements.iter().any(|element| element.count > bytes.len() || (element.count > 0 && element.properties.is_empty())) {
            return Err(Fault::Broken(["the PLY file is shorter than its header says", "die PLY-Datei ist kürzer als im Kopf angegeben"]));
        }
        Ok((Self { format, elements, element: 0, row: 0, vertices: Vec::new() }, at))
    }

    fn record(&mut self, bytes: &[u8], at: &mut usize, soup: &mut Soup) -> Result<bool, Fault> {
        while self.elements.get(self.element).is_some_and(|element| self.row >= element.count) {
            (self.element, self.row) = (self.element + 1, 0);
        }
        let Some(element) = self.elements.get(self.element) else { return Ok(true) };
        let short = Fault::Broken(["the PLY file is shorter than its header says", "die PLY-Datei ist kürzer als im Kopf angegeben"]);
        let mut text = if self.format == PlyFormat::Ascii { Some(words(line(bytes, at).ok_or(short.clone())?)) } else { None };
        let format = self.format;
        let mut read = |kind: Scalar| -> Result<f64, Fault> {
            if let Some(words) = text.as_mut() {
                return real(words.next());
            }
            let size = match kind {
                Scalar::I8 | Scalar::U8 => 1,
                Scalar::I16 | Scalar::U16 => 2,
                Scalar::I32 | Scalar::U32 | Scalar::F32 => 4,
                Scalar::F64 => 8,
            };
            let mut raw = [0u8; 8];
            raw[..size].copy_from_slice(bytes.get(*at..*at + size).ok_or(short.clone())?);
            *at += size;
            if format == PlyFormat::Big {
                raw[..size].reverse();
            }
            let four = [raw[0], raw[1], raw[2], raw[3]];
            Ok(match kind {
                Scalar::I8 => f64::from(raw[0] as i8),
                Scalar::U8 => f64::from(raw[0]),
                Scalar::I16 => f64::from(i16::from_le_bytes([raw[0], raw[1]])),
                Scalar::U16 => f64::from(u16::from_le_bytes([raw[0], raw[1]])),
                Scalar::I32 => f64::from(i32::from_le_bytes(four)),
                Scalar::U32 => f64::from(u32::from_le_bytes(four)),
                Scalar::F32 => f64::from(f32::from_le_bytes(four)),
                Scalar::F64 => f64::from_le_bytes(raw),
            })
        };
        let mut position = [None; 3];
        for property in &element.properties {
            if let Some(count) = property.count {
                let count = read(count)?;
                if !(0.0..=65536.0).contains(&count) {
                    return Err(Fault::Broken(["a PLY list has an impossible length", "eine PLY-Liste hat eine unmögliche Länge"]));
                }
                let values = (0..count as usize).map(|_| read(property.kind)).collect::<Result<Vec<_>, _>>()?;
                if element.name == "face" && matches!(property.name.as_str(), "vertex_indices" | "vertex_index") {
                    let corners = values
                        .iter()
                        .map(|index| (*index >= 0.0).then(|| self.vertices.get(*index as usize).copied()).flatten().ok_or(Fault::Broken(["a face names a missing vertex", "eine Fläche verweist auf eine fehlende Ecke"])))
                        .collect::<Result<Vec<_>, _>>()?;
                    soup.polygon(&corners)?;
                }
            } else {
                let value = read(property.kind)?;
                if let Some(axis) = ["x", "y", "z"].iter().position(|name| *name == property.name) {
                    position[axis] = Some(value);
                }
            }
        }
        if element.name == "vertex" {
            let [Some(x), Some(y), Some(z)] = position else { return Err(Fault::Broken(["a PLY vertex lacks x, y or z", "einer PLY-Ecke fehlt x, y oder z"])) };
            self.vertices.push(soup.vertex([x, y, z])?);
        }
        self.row += 1;
        Ok(false)
    }
}
