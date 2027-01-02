//! 📦️ Bounded streaming OBJ room-envelope reader.
use super::room_shell::{dimensions_in_metres, StlLengthUnit};

const INVALID: &str = "Expected a closed axis-aligned rectangular OBJ shell.";
const MAXIMUM: usize = 65_536;
const LINE: usize = 512;
const POINTS: usize = 36;
const FACES: usize = 12;

/// 🌊️ Incrementally parses a bounded OBJ without retaining its source.
pub struct ObjStream {
    extent: usize, received: usize, line: [u8; LINE], line_len: usize,
    points: [[f64; 3]; POINTS], count: usize, used: [bool; POINTS],
    triangles: [[[f64; 3]; 3]; FACES], faces: usize, textures: usize, normals: usize,
    hint: Option<StlLengthUnit>, first: bool, finished: bool,
}

fn number(text: &str) -> Result<f64, &'static str> {
    let value: f64 = text.parse().map_err(|_| INVALID)?;
    if !value.is_finite() { return Err(INVALID); }
    Ok(value)
}
fn index(text: &str, count: usize) -> Result<usize, &'static str> {
    let value: isize = text.parse().map_err(|_| INVALID)?;
    if value == 0 { return Err(INVALID); }
    let index = if value > 0 { value.checked_sub(1) } else { (count as isize).checked_add(value) }.ok_or(INVALID)?;
    if index < 0 || index as usize >= count { return Err(INVALID); }
    Ok(index as usize)
}

impl ObjStream {
    /// 📏️ Creates a reader for a declared file extent of at most 64 KiB.
    pub fn new(extent: usize) -> Result<Self, &'static str> {
        if !(1..=MAXIMUM).contains(&extent) { return Err(INVALID); }
        Ok(Self { extent, received: 0, line: [0; LINE], line_len: 0, points: [[0.0; 3]; POINTS], count: 0, used: [false; POINTS], triangles: [[[0.0; 3]; 3]; FACES], faces: 0, textures: 0, normals: 0, hint: None, first: true, finished: false })
    }

    /// 📄️ Consumes a bounded source page, including split UTF-8 sequences.
    pub fn push(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        if self.finished || bytes.len() > self.extent.saturating_sub(self.received) { return Err(INVALID); }
        self.received += bytes.len();
        for &byte in bytes {
            if byte == b'\n' || byte == b'\r' { self.line()?; }
            else { if self.line_len == LINE { return Err(INVALID); } self.line[self.line_len] = byte; self.line_len += 1; }
        }
        Ok(())
    }

    fn line(&mut self) -> Result<(), &'static str> {
        let data = self.line;
        let text = std::str::from_utf8(&data[..self.line_len]).map_err(|_| INVALID)?;
        self.line_len = 0;
        let text = if self.first { text.strip_prefix('\u{feff}').unwrap_or(text) } else { text };
        self.first = false;
        let text = text.trim();
        if let Some(comment) = text.strip_prefix('#') {
            if let Some(unit) = StlLengthUnit::from_solid_name(comment.trim()) {
                if self.hint.is_some_and(|old| old != unit) { return Err(INVALID); }
                self.hint = Some(unit);
            }
            return Ok(());
        }
        let mut words = text.split('#').next().unwrap_or("").split_whitespace();
        let Some(kind) = words.next() else { return Ok(()); };
        match kind {
            "v" => {
                if self.count == POINTS { return Err(INVALID); }
                let mut point = [0.0; 3];
                for value in &mut point { *value = number(words.next().ok_or(INVALID)?)?; }
                if words.next().is_some() { return Err(INVALID); }
                self.points[self.count] = point; self.count += 1;
            }
            "vt" | "vn" => {
                let mut count = 0;
                for word in words { number(word)?; count += 1; }
                if (kind == "vt" && !(1..=3).contains(&count)) || (kind == "vn" && count != 3) { return Err(INVALID); }
                if kind == "vt" { self.textures += 1; } else { self.normals += 1; }
            }
            "f" => {
                let mut indices = [0usize; 4]; let mut count = 0;
                for word in words {
                    if count == 4 { return Err(INVALID); }
                    let mut fields = word.split('/');
                    let point = index(fields.next().ok_or(INVALID)?, self.count)?;
                    if let Some(texture) = fields.next() {
                        if texture.is_empty() {
                            index(fields.next().filter(|s| !s.is_empty()).ok_or(INVALID)?, self.normals)?;
                        } else {
                            index(texture, self.textures)?;
                            if let Some(normal) = fields.next() { index(normal, self.normals)?; }
                        }
                        if fields.next().is_some() { return Err(INVALID); }
                    }
                    indices[count] = point; self.used[point] = true; count += 1;
                }
                if !(3..=4).contains(&count) || self.faces + count - 2 > FACES { return Err(INVALID); }
                self.triangles[self.faces] = [indices[0], indices[1], indices[2]].map(|i| self.points[i]); self.faces += 1;
                if count == 4 { self.triangles[self.faces] = [indices[0], indices[2], indices[3]].map(|i| self.points[i]); self.faces += 1; }
            }
            "o" | "g" | "s" | "usemtl" | "mtllib" => {}
            _ => return Err(INVALID),
        }
        Ok(())
    }

    /// 🏁️ Validates the complete shell and converts its dimensions to metres.
    pub fn finish(&mut self, unit: Option<StlLengthUnit>) -> Result<[f64; 3], &'static str> {
        if self.finished || self.received != self.extent { return Err(INVALID); }
        self.line()?; self.finished = true;
        if self.used[..self.count].iter().any(|used| !used) { return Err(INVALID); }
        dimensions_in_metres(&self.triangles[..self.faces], unit.or(self.hint).unwrap_or(StlLengthUnit::M), false)
    }
}


struct Record { bytes: [u8; 128], len: usize }
impl std::fmt::Write for Record {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.len.checked_add(text.len()).ok_or(std::fmt::Error)?;
        let target = self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?;
        target.copy_from_slice(text.as_bytes()); self.len = end; Ok(())
    }
}

/// 📤️ Emits a canonical metre/Z-up OBJ envelope in bounded chunks.
#[derive(Default)]
pub struct ObjEncodeCursor { dimensions: Option<[f64; 3]>, record: usize, offset: usize }
impl ObjEncodeCursor {
    /// 📄️ Advances by at most the supplied byte budget.
    pub fn advance(&mut self, dimensions: [f64; 3], max: usize) -> Result<Option<Vec<u8>>, &'static str> {
        use std::fmt::Write;
        if max == 0 { return Ok(Some(Vec::new())); }
        if dimensions.iter().any(|value| !value.is_finite() || !(0.5..=100.0).contains(value)) { return Err(INVALID); }
        if self.dimensions.is_some_and(|prior| prior != dimensions) { return Err(INVALID); }
        self.dimensions = Some(dimensions);
        let mut buffer = Record { bytes: [0; 128], len: 0 };
        match self.record {
            0 => buffer.write_str("# semio-acoustic-room-metres-z-up\n"),
            1..=8 => {
                let i = self.record - 1;
                write!(buffer, "v {} {} {}\n", if i & 1 != 0 { dimensions[0] } else { 0.0 }, if i & 2 != 0 { dimensions[1] } else { 0.0 }, if i & 4 != 0 { dimensions[2] } else { 0.0 })
            }
            9..=14 => buffer.write_str(["f 1 5 7 3\n", "f 2 4 8 6\n", "f 1 2 6 5\n", "f 3 7 8 4\n", "f 1 3 4 2\n", "f 5 6 8 7\n"][self.record - 9]),
            _ => return Ok(None),
        }.map_err(|_| INVALID)?;
        let end = self.offset.saturating_add(max).min(buffer.len);
        let bytes = buffer.bytes[self.offset..end].to_vec();
        self.offset = end;
        if end == buffer.len { self.record += 1; self.offset = 0; }
        Ok(Some(bytes))
    }
}
