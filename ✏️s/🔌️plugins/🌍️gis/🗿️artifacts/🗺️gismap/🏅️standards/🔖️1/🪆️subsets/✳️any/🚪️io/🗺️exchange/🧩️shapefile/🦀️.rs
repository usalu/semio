//! 🧩️ The ESRI Shapefile codec: point, multipoint, polyline and polygon records (with `Z` and `M` variants) of a
//! `.shp`, the attribute table of a `.dbf` in UTF-8 or Windows-1252, and the writer of one layer with its `.shx`.
//!
//! @see <https://www.esri.com/content/dam/esrisites/sitecore-archive/Files/Pdfs/library/whitepapers/pdfs/shapefile.pdf>
use super::shape::{Position, Shape};

/// 📏️ The most bytes of one text cell of a written `.dbf`.
pub const MAX_TEXT_BYTES: usize = 254;
/// 🧮️ The most rings times outer rings one polygon record may compare to place its holes.
const MAX_RING_COMPARISONS: usize = 1_000_000;

/// 🚫️ Why a shapefile part cannot be read.
#[derive(Clone, Debug, PartialEq)]
pub enum ShapefileError {
    Damaged(&'static str),
    ShapeType(u32),
    Encoding(String),
}

impl std::fmt::Display for ShapefileError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Damaged(what) => write!(formatter, "the shapefile {what} is damaged"),
            Self::ShapeType(kind) => write!(formatter, "shape type {kind} is not supported"),
            Self::Encoding(name) => write!(formatter, "the text encoding {name} is not supported"),
        }
    }
}

/// 🏷️ One typed attribute value.
#[derive(Clone, Debug, PartialEq)]
pub enum Attribute {
    Text(String),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}

/// 🧾️ The named values of one record; empty cells are absent.
pub type Row = Vec<(String, Attribute)>;

fn integer(bytes: &[u8], at: usize, what: &'static str) -> Result<u32, ShapefileError> {
    bytes.get(at..at.saturating_add(4)).and_then(|slice| slice.try_into().ok()).map(u32::from_le_bytes).ok_or(ShapefileError::Damaged(what))
}

fn double(bytes: &[u8], at: usize) -> Result<f64, ShapefileError> {
    bytes.get(at..at.saturating_add(8)).and_then(|slice| slice.try_into().ok()).map(f64::from_le_bytes).filter(|value| value.is_finite()).ok_or(ShapefileError::Damaged("geometry"))
}

fn inside(point: &[f64], ring: &[Position]) -> bool {
    let mut within = false;
    let mut previous = ring.len().wrapping_sub(1);
    for (index, vertex) in ring.iter().enumerate() {
        let other = &ring[previous];
        if (vertex[1] > point[1]) != (other[1] > point[1]) && point[0] < (other[0] - vertex[0]) * (point[1] - vertex[1]) / (other[1] - vertex[1]) + vertex[0] {
            within = !within;
        }
        previous = index;
    }
    within
}

fn signed_area(ring: &[Position]) -> f64 {
    ring.iter().zip(ring.iter().cycle().skip(1)).map(|(from, to)| from[0] * to[1] - to[0] * from[1]).sum::<f64>() / 2.0
}

/// 🕳️ Clockwise rings are exteriors; every other ring is the hole of the exterior holding it, or an exterior itself.
fn polygons(rings: Vec<Vec<Position>>) -> Result<Option<Shape>, ShapefileError> {
    let (mut outers, inners): (Vec<_>, Vec<_>) = rings.into_iter().filter(|ring| !ring.is_empty()).partition(|ring| signed_area(ring) <= 0.0);
    if outers.len().saturating_mul(inners.len()) > MAX_RING_COMPARISONS {
        return Err(ShapefileError::Damaged("ring list"));
    }
    let mut holes: Vec<Vec<Vec<Position>>> = vec![Vec::new(); outers.len()];
    let mut orphans = Vec::new();
    for ring in inners {
        match outers.iter().position(|outer| inside(&ring[0], outer)) {
            Some(index) => holes[index].push(ring),
            None => orphans.push(ring),
        }
    }
    let mut polygons: Vec<Vec<Vec<Position>>> = outers.drain(..).zip(holes).map(|(outer, holes)| std::iter::once(outer).chain(holes).collect()).collect();
    polygons.extend(orphans.into_iter().map(|ring| vec![ring]));
    Ok(match polygons.len() {
        0 => None,
        1 => polygons.pop().map(Shape::Polygon),
        _ => Some(Shape::MultiPolygon(polygons)),
    })
}

fn record(content: &[u8]) -> Result<Option<Shape>, ShapefileError> {
    let kind = integer(content, 0, "record")?;
    let high = (11..=18).contains(&kind);
    Ok(match kind {
        0 => None,
        1 | 11 | 21 => {
            let mut position = vec![double(content, 4)?, double(content, 12)?];
            if high {
                position.push(double(content, 20)?);
            }
            Some(Shape::Point(position))
        }
        8 | 18 | 28 => {
            let count = integer(content, 36, "record")? as usize;
            let points = 40usize;
            if count > content.len().saturating_sub(points) / 16 {
                return Err(ShapefileError::Damaged("point count"));
            }
            let heights = points + count * 16 + 16;
            let path = (0..count).map(|index| {
                let mut position = vec![double(content, points + index * 16)?, double(content, points + index * 16 + 8)?];
                if high {
                    position.push(double(content, heights + index * 8)?);
                }
                Ok(position)
            }).collect::<Result<Vec<_>, ShapefileError>>()?;
            (!path.is_empty()).then_some(Shape::MultiPoint(path))
        }
        3 | 13 | 23 | 5 | 15 | 25 => {
            let (parts, count) = (integer(content, 36, "record")? as usize, integer(content, 40, "record")? as usize);
            if parts > content.len() / 4 || count > content.len() / 16 {
                return Err(ShapefileError::Damaged("part or point count"));
            }
            let points = 44 + parts * 4;
            let heights = points + count * 16 + 16;
            let mut starts = (0..parts).map(|index| integer(content, 44 + index * 4, "part list").map(|start| start as usize)).collect::<Result<Vec<_>, _>>()?;
            starts.push(count);
            if (parts > 0 && starts[0] != 0) || starts.windows(2).any(|pair| pair[0] > pair[1]) {
                return Err(ShapefileError::Damaged("part list"));
            }
            let mut paths = Vec::with_capacity(parts);
            for pair in starts.windows(2) {
                let path = (pair[0]..pair[1]).map(|index| {
                    let mut position = vec![double(content, points + index * 16)?, double(content, points + index * 16 + 8)?];
                    if high {
                        position.push(double(content, heights + index * 8)?);
                    }
                    Ok(position)
                }).collect::<Result<Vec<_>, ShapefileError>>()?;
                paths.push(path);
            }
            if matches!(kind, 5 | 15 | 25) {
                polygons(paths)?
            } else {
                match paths.len() {
                    0 => None,
                    1 => paths.pop().map(Shape::Line),
                    _ => Some(Shape::MultiLine(paths)),
                }
            }
        }
        other => return Err(ShapefileError::ShapeType(other)),
    })
}

/// 📏️ Checks the header of a `.shp` and answers where its first record starts.
pub fn first_record(shp: &[u8]) -> Result<usize, ShapefileError> {
    if shp.len() < 100 || shp[..4] != [0, 0, 0x27, 0x0a] || integer(shp, 28, "header")? != 1000 {
        return Err(ShapefileError::Damaged("header"));
    }
    let declared = u32::from_be_bytes([shp[24], shp[25], shp[26], shp[27]]) as usize;
    if declared.saturating_mul(2) != shp.len() {
        return Err(ShapefileError::Damaged("length"));
    }
    Ok(100)
}

/// 🚶️ The geometry of the record at `at`, `None` for a null shape, and moves `at` past it.
pub fn next_record(shp: &[u8], at: &mut usize) -> Result<Option<Shape>, ShapefileError> {
    let length = shp.get(at.saturating_add(4)..at.saturating_add(8)).and_then(|slice| slice.try_into().ok()).map(u32::from_be_bytes).ok_or(ShapefileError::Damaged("record header"))?;
    let length = (length as usize).saturating_mul(2);
    let content = shp.get(at.saturating_add(8)..at.saturating_add(8).saturating_add(length)).ok_or(ShapefileError::Damaged("record"))?;
    *at += 8 + length;
    record(content)
}

/// 📥️ The geometry of every record of a `.shp` in record order.
pub fn shapes(shp: &[u8]) -> Result<Vec<Option<Shape>>, ShapefileError> {
    let (mut at, mut found) = (first_record(shp)?, Vec::new());
    while at < shp.len() {
        found.push(next_record(shp, &mut at)?);
    }
    Ok(found)
}

const WINDOWS_1252: [char; 32] = ['€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ'];

#[derive(Clone, Copy)]
enum Encoding {
    Utf8,
    Windows1252,
    Guessed,
}

impl Encoding {
    fn named(cpg: Option<&str>) -> Result<Self, ShapefileError> {
        let Some(name) = cpg.map(|name| name.trim_start_matches('\u{feff}').trim()).filter(|name| !name.is_empty()) else { return Ok(Self::Guessed) };
        match name.to_ascii_lowercase().replace(['-', '_', ' '], "").as_str() {
            "utf8" | "65001" => Ok(Self::Utf8),
            "1252" | "cp1252" | "windows1252" | "ansi1252" | "iso88591" | "88591" | "latin1" => Ok(Self::Windows1252),
            _ => Err(ShapefileError::Encoding(name.chars().take(20).collect())),
        }
    }

    fn decode(self, bytes: &[u8]) -> String {
        let western = || bytes.iter().map(|byte| match byte {
            0x80..=0x9f => WINDOWS_1252[usize::from(byte - 0x80)],
            _ => char::from(*byte),
        }).collect();
        match self {
            Self::Utf8 => String::from_utf8_lossy(bytes).into_owned(),
            Self::Windows1252 => western(),
            Self::Guessed => std::str::from_utf8(bytes).map_or_else(|_| western(), str::to_string),
        }
    }
}

struct Field {
    name: String,
    kind: u8,
    length: usize,
}

fn value(kind: u8, text: &str) -> Option<Attribute> {
    let text = text.trim_matches(|letter: char| letter == ' ' || letter == '\0');
    if text.is_empty() {
        return None;
    }
    match kind {
        b'N' | b'F' => text.parse::<i64>().ok().map(Attribute::Integer).or_else(|| text.parse::<f64>().ok().filter(|number| number.is_finite()).map(Attribute::Number)),
        b'L' => match text {
            "T" | "t" | "Y" | "y" => Some(Attribute::Boolean(true)),
            "F" | "f" | "N" | "n" => Some(Attribute::Boolean(false)),
            _ => None,
        },
        b'D' if text.len() == 8 && text.bytes().all(|byte| byte.is_ascii_digit()) => (text != "00000000").then(|| Attribute::Text(format!("{}-{}-{}", &text[..4], &text[4..6], &text[6..]))),
        b'M' | b'B' | b'G' => None,
        _ => Some(Attribute::Text(text.to_string())),
    }
}

/// 🧾️ The opened attribute table of a `.dbf`, read record by record.
pub struct Table {
    encoding: Encoding,
    fields: Vec<Field>,
    header: usize,
    width: usize,
    count: usize,
}

impl Table {
    /// 🔎️ Reads the header of `dbf`; `cpg` is the text of the `.cpg` file.
    pub fn open(dbf: &[u8], cpg: Option<&str>) -> Result<Self, ShapefileError> {
        let encoding = Encoding::named(cpg)?;
        let damaged = ShapefileError::Damaged("attribute table");
        if dbf.len() < 33 {
            return Err(damaged);
        }
        let count = integer(dbf, 4, "attribute table")? as usize;
        let header = usize::from(u16::from_le_bytes([dbf[8], dbf[9]]));
        let width = usize::from(u16::from_le_bytes([dbf[10], dbf[11]]));
        let mut fields = Vec::new();
        let mut at = 32;
        while dbf.get(at).is_some_and(|byte| *byte != 0x0d) {
            let descriptor = dbf.get(at..at + 32).ok_or_else(|| damaged.clone())?;
            let name = descriptor[..11].split(|byte| *byte == 0).next().unwrap_or_default();
            let length = if descriptor[11] == b'C' { usize::from(u16::from_le_bytes([descriptor[16], descriptor[17]])) } else { usize::from(descriptor[16]) };
            fields.push(Field { name: encoding.decode(name).trim().to_string(), kind: descriptor[11], length });
            at += 32;
        }
        let used: usize = 1 + fields.iter().map(|field| field.length).sum::<usize>();
        if width < used || header <= at || count.checked_mul(width).and_then(|body| body.checked_add(header)).is_none_or(|end| end > dbf.len()) {
            return Err(damaged);
        }
        Ok(Self { encoding, fields, header, width, count })
    }

    /// 🔢️ The records of the table.
    pub fn len(&self) -> usize {
        self.count
    }

    /// 🕳️ Whether the table has no record.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// 📖️ Record `index` of the same `dbf`, `None` for a deleted one.
    pub fn row(&self, dbf: &[u8], index: usize) -> Option<Row> {
        let record = &dbf[self.header + index * self.width..self.header + (index + 1) * self.width];
        (record[0] != b'*').then(|| {
            let mut at = 1;
            self.fields.iter().filter_map(|field| {
                let cell = &record[at..at + field.length];
                at += field.length;
                value(field.kind, &self.encoding.decode(cell)).map(|value| (field.name.clone(), value))
            }).collect()
        })
    }
}

/// 📥️ Every record of a `.dbf` in record order.
pub fn rows(dbf: &[u8], cpg: Option<&str>) -> Result<Vec<Option<Row>>, ShapefileError> {
    let table = Table::open(dbf, cpg)?;
    Ok((0..table.len()).map(|index| table.row(dbf, index)).collect())
}

/// 🗂️ The files of one written layer.
pub struct Layer {
    pub shp: Vec<u8>,
    pub shx: Vec<u8>,
    pub dbf: Vec<u8>,
}

/// 🧱️ The geometry family of one layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Points,
    Lines,
    Areas,
}

fn header(length: usize, kind: u32, bounds: &[f64; 4], heights: [f64; 2]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(length);
    bytes.extend_from_slice(&9994u32.to_be_bytes());
    bytes.extend_from_slice(&[0; 20]);
    bytes.extend_from_slice(&((length / 2) as u32).to_be_bytes());
    bytes.extend_from_slice(&1000u32.to_le_bytes());
    bytes.extend_from_slice(&kind.to_le_bytes());
    for value in bounds.iter().chain(heights.iter()).chain([0.0, 0.0].iter()) {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

fn box_of<'a>(positions: impl Iterator<Item = &'a Position>) -> ([f64; 4], [f64; 2]) {
    let mut bounds = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    let mut heights = [f64::MAX, f64::MIN];
    let mut any = false;
    for position in positions {
        any = true;
        let height = position.get(2).copied().unwrap_or(0.0);
        bounds = [bounds[0].min(position[0]), bounds[1].min(position[1]), bounds[2].max(position[0]), bounds[3].max(position[1])];
        heights = [heights[0].min(height), heights[1].max(height)];
    }
    if any { (bounds, heights) } else { ([0.0; 4], [0.0; 2]) }
}

fn parts(shape: &Shape) -> Vec<Vec<Position>> {
    match shape {
        Shape::Point(position) => vec![vec![position.clone()]],
        Shape::MultiPoint(path) | Shape::Line(path) => vec![path.clone()],
        Shape::MultiLine(paths) => paths.clone(),
        Shape::Polygon(rings) => wound(rings),
        Shape::MultiPolygon(polygons) => polygons.iter().flat_map(|rings| wound(rings)).collect(),
        Shape::Collection(members) => members.iter().flat_map(parts).collect(),
    }
}

/// 🔁️ Closed rings, the exterior clockwise and the holes counter-clockwise.
fn wound(rings: &[Vec<Position>]) -> Vec<Vec<Position>> {
    rings.iter().enumerate().map(|(index, ring)| {
        let mut ring = ring.clone();
        if ring.first() != ring.last() {
            ring.extend(ring.first().cloned());
        }
        if (signed_area(&ring) > 0.0) != (index > 0) {
            ring.reverse();
        }
        ring
    }).collect()
}

fn content(shape: &Shape, family: Family, high: bool) -> Vec<u8> {
    let kind: u32 = match family { Family::Points => 1, Family::Lines => 3, Family::Areas => 5 } + if high { 10 } else { 0 };
    let mut bytes = kind.to_le_bytes().to_vec();
    let paths = parts(shape);
    let mut put = |value: f64| bytes.extend_from_slice(&value.to_le_bytes());
    let height = |position: &Position| position.get(2).copied().unwrap_or(0.0);
    if family == Family::Points {
        let position = &paths[0][0];
        put(position[0]);
        put(position[1]);
        if high {
            put(height(position));
            put(0.0);
        }
        return bytes;
    }
    let (bounds, heights) = box_of(paths.iter().flatten());
    bounds.into_iter().for_each(&mut put);
    bytes.extend_from_slice(&(paths.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(paths.iter().map(Vec::len).sum::<usize>() as u32).to_le_bytes());
    let mut start = 0u32;
    for path in &paths {
        bytes.extend_from_slice(&start.to_le_bytes());
        start += path.len() as u32;
    }
    for position in paths.iter().flatten() {
        bytes.extend_from_slice(&position[0].to_le_bytes());
        bytes.extend_from_slice(&position[1].to_le_bytes());
    }
    if high {
        for value in heights.into_iter().chain(paths.iter().flatten().map(height)) {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
    bytes
}

/// 📏️ Attribute names of at most ten bytes, unique without regard to case.
fn field_names(names: &[String]) -> Vec<String> {
    let mut taken = std::collections::HashSet::new();
    names.iter().map(|name| {
        let cut = |room: usize| {
            let mut end = name.len().min(room);
            while !name.is_char_boundary(end) {
                end -= 1;
            }
            name[..end].to_string()
        };
        let mut short = cut(10);
        let mut number = 0;
        while !taken.insert(short.to_ascii_lowercase()) {
            number += 1;
            let suffix = format!("_{number}");
            short = format!("{}{suffix}", cut(10 - suffix.len()));
        }
        short
    }).collect()
}

fn cell_text(value: &Attribute) -> String {
    match value {
        Attribute::Text(text) => text.clone(),
        Attribute::Integer(number) => number.to_string(),
        Attribute::Number(number) => number.to_string(),
        Attribute::Boolean(flag) => if *flag { "T" } else { "F" }.to_string(),
    }
}

fn table(names: &[String], rows: &[Vec<Option<Attribute>>]) -> Vec<u8> {
    let columns: Vec<(u8, usize, usize)> = (0..names.len()).map(|column| {
        let values = || rows.iter().filter_map(move |row| row[column].as_ref());
        let longest = values().map(|value| cell_text(value).len()).max().unwrap_or(1);
        if values().all(|value| matches!(value, Attribute::Boolean(_))) && values().next().is_some() {
            (b'L', 1, 0)
        } else if values().all(|value| matches!(value, Attribute::Integer(_) | Attribute::Number(_))) && values().next().is_some() && longest <= 30 {
            let decimals = values().map(|value| cell_text(value).split_once('.').map_or(0, |(_, fraction)| fraction.len())).max().unwrap_or(0);
            let whole = values().map(|value| cell_text(value).split('.').next().map_or(0, str::len)).max().unwrap_or(1);
            (b'N', (whole + decimals + usize::from(decimals > 0)).min(254), decimals.min(30))
        } else {
            (b'C', longest.clamp(1, MAX_TEXT_BYTES), 0)
        }
    }).collect();
    let header = 32 + 32 * names.len() + 1;
    let width = 1 + columns.iter().map(|column| column.1).sum::<usize>();
    let mut bytes = vec![3, 95, 7, 26];
    bytes.extend_from_slice(&(rows.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(header as u16).to_le_bytes());
    bytes.extend_from_slice(&(width as u16).to_le_bytes());
    bytes.resize(32, 0);
    for (name, (kind, length, decimals)) in field_names(names).iter().zip(&columns) {
        let mut descriptor = [0u8; 32];
        descriptor[..name.len()].copy_from_slice(name.as_bytes());
        (descriptor[11], descriptor[16], descriptor[17]) = (*kind, *length as u8, *decimals as u8);
        bytes.extend_from_slice(&descriptor);
    }
    bytes.push(0x0d);
    for row in rows {
        bytes.push(b' ');
        for (value, (kind, length, _)) in row.iter().zip(&columns) {
            let text = value.as_ref().map_or_else(String::new, cell_text);
            let mut end = text.len().min(*length);
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            let padding = std::iter::repeat_n(b' ', length - end);
            if *kind == b'N' {
                bytes.extend(padding);
                bytes.extend_from_slice(&text.as_bytes()[..end]);
            } else {
                bytes.extend_from_slice(&text.as_bytes()[..end]);
                bytes.extend(padding);
            }
        }
    }
    bytes.push(0x1a);
    bytes
}

/// 📤️ One layer: the geometries of one family, the attribute names and one row of values per geometry.
pub fn layer(family: Family, shapes: &[Shape], names: &[String], rows: &[Vec<Option<Attribute>>]) -> Layer {
    let high = shapes.iter().any(|shape| parts(shape).iter().flatten().any(|position| position.len() > 2));
    let kind: u32 = match family { Family::Points => 1, Family::Lines => 3, Family::Areas => 5 } + if high { 10 } else { 0 };
    let positions: Vec<Position> = shapes.iter().flat_map(parts).flatten().collect();
    let (bounds, heights) = box_of(positions.iter());
    let contents: Vec<Vec<u8>> = shapes.iter().map(|shape| content(shape, family, high)).collect();
    let mut shp = header(100 + contents.iter().map(|content| content.len() + 8).sum::<usize>(), kind, &bounds, heights);
    let mut shx = header(100 + contents.len() * 8, kind, &bounds, heights);
    for (number, content) in contents.iter().enumerate() {
        shx.extend_from_slice(&((shp.len() / 2) as u32).to_be_bytes());
        shx.extend_from_slice(&((content.len() / 2) as u32).to_be_bytes());
        shp.extend_from_slice(&(number as u32 + 1).to_be_bytes());
        shp.extend_from_slice(&((content.len() / 2) as u32).to_be_bytes());
        shp.extend_from_slice(content);
    }
    Layer { shp, shx, dbf: table(names, rows) }
}
