//! 🎨️ Incremental sixteen-color median-cut quantization of one certified thumbnail.
use crate::Cells;
use semio_framework_value::sort::{HeapSortCursor, HeapSortWork};

const COUNT: usize = 256;
const COLORS: usize = 16;

struct SortCursor(HeapSortCursor);
semio_framework_value::artifact_retire_leaf!(SortCursor);

/// 🧵️ Retains every grouping and sorting frontier without owning the source cells.
#[derive(semio_framework_value::RetireOwned)]
pub struct IndexedQuantizer {
    order: [u16; COUNT],
    groups: [(u16, u16); COLORS],
    palette: [[u8; 4]; COLORS],
    indices: [u8; COUNT],
    distinct: [[u8; 4]; COLORS],
    unique: usize,
    distinct_at: usize,
    occupied: bool,
    transparent: bool,
    preserve: bool,
    count: usize,
    phase: u8,
    at: usize,
    group: usize,
    low: [u8; 4],
    high: [u8; 4],
    best: u8,
    chosen: usize,
    channel: usize,
    sort: Option<SortCursor>,
    cut: usize,
    sum: [u32; 4],
    source: usize,
    invalid: bool,
}

impl Default for IndexedQuantizer {
    fn default() -> Self {
        Self {
            order: [0; COUNT], groups: [(0, 0); COLORS], palette: [[0; 4]; COLORS],
            indices: [0; COUNT], distinct: [[0; 4]; COLORS], unique: 0, distinct_at: 0,
            occupied: false, transparent: false, preserve: false, count: 1, phase: 0,
            at: 0, group: 0, low: [255; 4], high: [0; 4], best: 0, chosen: 0,
            channel: 0, sort: None, cut: 0, sum: [0; 4], source: 0, invalid: false,
        }
    }
}

impl IndexedQuantizer {
    /// ⏭️ Performs at most the budgeted cursor actions against the unchanged source.
    pub fn advance(&mut self, cells: &Cells, budget: usize) -> usize {
        if budget == 0 || self.invalid { return 0; }
        let source = cells as *const Cells as usize;
        if self.source == 0 { self.source = source; }
        else if self.source != source { self.invalid = true; return 0; }
        let mut used = 0;
        while used < budget && self.phase != 8 {
            self.step(cells);
            used += 1;
        }
        used
    }

    /// ✅️ Reports whether palette and index results are complete.
    pub fn is_complete(&self) -> bool { self.phase == 8 && !self.invalid }

    /// 🛑️ Reports a refused source change.
    pub fn is_invalid(&self) -> bool { self.invalid }

    /// 🎨️ Borrows the completed palette and its per-cell indices.
    pub fn result(&self) -> Option<(&[[u8; 4]], &[u8; COUNT])> {
        self.is_complete().then_some((&self.palette[..self.count], &self.indices))
    }

    fn step(&mut self, cells: &Cells) {
        match self.phase {
            0 => {
                if self.at == COUNT {
                    self.groups[0] = (0, COUNT as u16);
                    self.preserve = self.unique > COLORS && self.occupied && self.transparent;
                    self.at = 0;
                    self.phase = 1;
                    return;
                }
                let cell = cells[self.at];
                if self.distinct_at == 0 {
                    self.order[self.at] = self.at as u16;
                    self.transparent |= cell[3] == 0;
                    self.occupied |= cell[3] != 0;
                }
                if self.unique > COLORS || self.distinct_at == self.unique {
                    if self.unique <= COLORS {
                        if self.unique == COLORS { self.unique += 1; }
                        else { self.distinct[self.unique] = cell; self.unique += 1; }
                    }
                    self.at += 1;
                    self.distinct_at = 0;
                } else if self.distinct[self.distinct_at] == cell {
                    self.at += 1;
                    self.distinct_at = 0;
                } else {
                    self.distinct_at += 1;
                }
            }
            1 => {
                if self.count == COLORS || self.group == self.count {
                    if self.count == COLORS || self.best == 0 {
                        self.group = 0;
                        self.at = usize::from(self.groups[0].0);
                        self.sum = [0; 4];
                        self.phase = 6;
                    } else {
                        if self.preserve && self.count == 1 { self.chosen = 0; self.channel = 3; }
                        let (start, end) = self.groups[self.chosen];
                        self.sort = Some(SortCursor(HeapSortCursor::new(usize::from(end - start))));
                        self.phase = 2;
                    }
                    return;
                }
                let (start, end) = self.groups[self.group];
                if self.at < usize::from(start) { self.at = usize::from(start); }
                if self.at < usize::from(end) {
                    let cell = cells[usize::from(self.order[self.at])];
                    for c in 0..4 { self.low[c] = self.low[c].min(cell[c]); self.high[c] = self.high[c].max(cell[c]); }
                    self.at += 1;
                } else {
                    for c in 0..4 {
                        let range = self.high[c] - self.low[c];
                        if range > self.best { self.best = range; self.chosen = self.group; self.channel = c; }
                    }
                    self.group += 1;
                    if self.group < self.count { self.at = usize::from(self.groups[self.group].0); }
                    self.low = [255; 4];
                    self.high = [0; 4];
                }
            }
            2 => {
                let start = usize::from(self.groups[self.chosen].0);
                let sort = &mut self.sort.as_mut().expect("sort is present in sorting phase").0;
                match sort.next() {
                    HeapSortWork::Advance => sort.advance(None).expect("advance matches sort action"),
                    HeapSortWork::Compare { left, right } => {
                        let a = cells[usize::from(self.order[start + left])];
                        let b = cells[usize::from(self.order[start + right])];
                        sort.advance(Some((a[self.channel], a).cmp(&(b[self.channel], b)))).expect("comparison matches sort action");
                    }
                    HeapSortWork::Swap { left, right } => {
                        self.order.swap(start + left, start + right);
                        sort.advance(None).expect("swap matches sort action");
                    }
                    HeapSortWork::Complete => {
                        self.sort = None;
                        let (start, end) = self.groups[self.chosen];
                        self.at = if self.preserve && self.count == 1 { usize::from(start) } else { (usize::from(start) + usize::from(end)) / 2 };
                        self.phase = 3;
                    }
                }
            }
            3 => {
                let (start, end) = self.groups[self.chosen];
                let end = usize::from(end);
                if self.preserve && self.count == 1 {
                    if self.at < end && cells[usize::from(self.order[self.at])][3] == 0 { self.at += 1; }
                    else { self.cut = self.at; self.phase = 5; }
                } else if self.at < end {
                    let before = cells[usize::from(self.order[self.at - 1])][self.channel];
                    let after = cells[usize::from(self.order[self.at])][self.channel];
                    if before != after { self.cut = self.at; self.phase = 5; } else { self.at += 1; }
                } else {
                    self.at = (usize::from(start) + end) / 2;
                    self.phase = 4;
                }
            }
            4 => {
                let start = usize::from(self.groups[self.chosen].0);
                self.at -= 1;
                if self.at > start {
                    let before = cells[usize::from(self.order[self.at - 1])][self.channel];
                    let after = cells[usize::from(self.order[self.at])][self.channel];
                    if before != after { self.cut = self.at; self.phase = 5; }
                } else {
                    unreachable!("a group with a positive range has a split");
                }
            }
            5 => {
                let (start, end) = self.groups[self.chosen];
                self.groups[self.chosen] = (start, self.cut as u16);
                self.groups[self.count] = (self.cut as u16, end);
                self.count += 1;
                self.group = 0;
                self.at = 0;
                self.low = [255; 4];
                self.high = [0; 4];
                self.best = 0;
                self.phase = 1;
            }
            6 => {
                if self.group == self.count { self.phase = 8; return; }
                let (start, end) = self.groups[self.group];
                if self.at < usize::from(end) {
                    let index = usize::from(self.order[self.at]);
                    self.indices[index] = self.group as u8;
                    for c in 0..4 { self.sum[c] += u32::from(cells[index][c]); }
                    self.at += 1;
                } else {
                    let count = u32::from(end - start);
                    for c in 0..4 { self.palette[self.group][c] = ((self.sum[c] + count / 2) / count) as u8; }
                    self.group += 1;
                    self.sum = [0; 4];
                    if self.group < self.count { self.at = usize::from(self.groups[self.group].0); }
                }
            }
            _ => unreachable!("invalid quantizer phase"),
        }
    }
}



const RAW: usize = 144;
const PNG_MAX: usize = 300;
const URI_MAX: usize = 422;
const PREFIX: &[u8] = b"data:image/png;base64,";
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// 📦️ Emits an indexed PNG and data URI one bounded byte at a time.
#[derive(semio_framework_value::RetireOwned)]
pub struct IndexedPng {
    raw: [u8; RAW],
    png: [u8; PNG_MAX],
    uri: [u8; URI_MAX],
    phase: u8,
    at: usize,
    chunk: usize,
    chunk_at: usize,
    png_len: usize,
    uri_len: usize,
    crc: u32,
    adler_a: u32,
    adler_b: u32,
    source: usize,
    invalid: bool,
}

impl Default for IndexedPng {
    fn default() -> Self {
        Self { raw: [0; RAW], png: [0; PNG_MAX], uri: [0; URI_MAX], phase: 0, at: 0, chunk: 0, chunk_at: 0, png_len: 0, uri_len: 0, crc: u32::MAX, adler_a: 1, adler_b: 0, source: 0, invalid: false }
    }
}

impl IndexedPng {
    /// ⏭️ Emits no more than the caller-funded number of bytes.
    pub fn advance(&mut self, quantizer: &IndexedQuantizer, budget: usize) -> usize {
        if budget == 0 || self.invalid { return 0; }
        let Some((palette, indices)) = quantizer.result() else { return 0 };
        let source = quantizer.source;
        if self.source == 0 { self.source = source; }
        else if self.source != source { self.invalid = true; return 0; }
        let mut used = 0;
        while used < budget && self.phase != 3 {
            self.step(palette, indices);
            used += 1;
        }
        used
    }

    /// ✅️ Borrows only a complete bounded URI.
    pub fn result(&self) -> Option<&str> {
        (self.phase == 3 && !self.invalid).then(|| std::str::from_utf8(&self.uri[..self.uri_len]).expect("PNG URI is ASCII"))
    }

    fn chunk_info(&self, palette_len: usize) -> (&'static [u8; 4], usize) {
        match self.chunk {
            0 => (b"IHDR", 13),
            1 => (b"PLTE", palette_len * 3),
            2 => (b"tRNS", palette_len),
            3 => (b"IDAT", 155),
            4 => (b"IEND", 0),
            _ => unreachable!("invalid PNG chunk"),
        }
    }

    fn chunk_data(&self, palette: &[[u8; 4]], at: usize) -> u8 {
        match self.chunk {
            0 => [0,0,0,16,0,0,0,16,4,3,0,0,0][at],
            1 => palette[at / 3][at % 3],
            2 => palette[at][3],
            3 => match at {
                0 => 0x78, 1 => 1, 2 => 1, 3 => RAW as u8, 4 => 0,
                5 => !(RAW as u8), 6 => 0xff,
                7..=150 => self.raw[at - 7],
                151..=154 => ((self.adler_b << 16) | self.adler_a).to_be_bytes()[at - 151],
                _ => unreachable!("invalid indexed deflate byte"),
            },
            _ => unreachable!("empty PNG chunk has no data"),
        }
    }

    fn step(&mut self, palette: &[[u8; 4]], indices: &[u8; COUNT]) {
        match self.phase {
            0 => {
                let row = self.at / 9;
                let column = self.at % 9;
                let byte = if column == 0 { 0 } else {
                    let i = row * 16 + (column - 1) * 2;
                    (indices[i] << 4) | indices[i + 1]
                };
                self.raw[self.at] = byte;
                self.adler_a = (self.adler_a + u32::from(byte)) % 65_521;
                self.adler_b = (self.adler_b + self.adler_a) % 65_521;
                self.at += 1;
                if self.at == RAW { self.phase = 1; self.at = 0; }
            }
            1 => {
                if self.at < 8 {
                    self.png[self.png_len] = b"\x89PNG\r\n\x1a\n"[self.at];
                    self.png_len += 1;
                    self.at += 1;
                    return;
                }
                let (kind, len) = self.chunk_info(palette.len());
                let n = self.chunk_at;
                let byte = if n < 4 { (len as u32).to_be_bytes()[n] }
                    else if n < 8 { kind[n - 4] }
                    else if n < 8 + len { self.chunk_data(palette, n - 8) }
                    else { (!self.crc).to_be_bytes()[n - 8 - len] };
                if (4..8 + len).contains(&n) {
                    self.crc ^= u32::from(byte);
                    for _ in 0..8 { self.crc = (self.crc >> 1) ^ (0xEDB8_8320 & (self.crc & 1).wrapping_neg()); }
                }
                self.png[self.png_len] = byte;
                self.png_len += 1;
                self.chunk_at += 1;
                if self.chunk_at == len + 12 {
                    self.chunk += 1;
                    self.chunk_at = 0;
                    self.crc = u32::MAX;
                    if self.chunk == 5 { self.phase = 2; self.at = 0; }
                }
            }
            2 => {
                let total = PREFIX.len() + self.png_len.div_ceil(3) * 4;
                let byte = if self.at < PREFIX.len() { PREFIX[self.at] } else {
                    let i = self.at - PREFIX.len();
                    let group = i / 4 * 3;
                    let part = i % 4;
                    let a = usize::from(self.png[group]);
                    let b = self.png.get(group + 1).filter(|_| group + 1 < self.png_len).copied().unwrap_or(0) as usize;
                    let c = self.png.get(group + 2).filter(|_| group + 2 < self.png_len).copied().unwrap_or(0) as usize;
                    let word = (a << 16) | (b << 8) | c;
                    if part == 2 && group + 1 >= self.png_len || part == 3 && group + 2 >= self.png_len { b'=' }
                    else { ALPHABET[(word >> (18 - 6 * part)) & 63] }
                };
                self.uri[self.at] = byte;
                self.at += 1;
                if self.at == total { self.uri_len = total; self.phase = 3; }
            }
            _ => unreachable!("invalid indexed PNG phase"),
        }
    }
}


/// 🧵️ Retains quantization and indexed PNG emission for one unchanged cell owner.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct IndexedWork {
    quantizer: IndexedQuantizer,
    png: IndexedPng,
}

impl IndexedWork {
    /// ⏭️ Performs at most the funded number of bounded actions.
    pub fn advance(&mut self, cells: &Cells, budget: usize) -> usize {
        if self.quantizer.is_invalid() { return 0; }
        let first = self.quantizer.advance(cells, budget);
        if first == budget || !self.quantizer.is_complete() { return first; }
        first + self.png.advance(&self.quantizer, budget - first)
    }

    /// 🛑️ Reports a refused original cell source.
    pub fn is_invalid(&self) -> bool { self.quantizer.is_invalid() || self.png.invalid }

    /// 🔐️ Checks the original cell owner retained throughout quantization.
    pub fn matches_source(&self, cells: &Cells) -> bool {
        !self.is_invalid() && self.quantizer.source == cells as *const Cells as usize
    }

    /// 📤️ Borrows only a complete indexed data URI bound to the original cell owner.
    pub fn result(&self) -> Option<&str> {
        if self.is_invalid() || self.png.source != self.quantizer.source { None } else { self.png.result() }
    }
}
