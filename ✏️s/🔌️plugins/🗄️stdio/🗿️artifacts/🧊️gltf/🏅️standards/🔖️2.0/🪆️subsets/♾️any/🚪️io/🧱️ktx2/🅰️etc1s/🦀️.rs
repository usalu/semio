//! 🅰️ ETC1S with BasisLZ supercompression: the shared endpoint and selector palettes and Huffman tables, and the slice of
//! one level decoded straight to RGBA8.
//!
//! @see https://github.com/BinomialLLC/basis_universal/wiki/.basis-File-Format-and-ETC1S-Texture-Video-Specification

use super::{slice, u32_at, Ktx2Refusal};

const INTENSITIES: [[i32; 4]; 8] = [[-8, -2, 2, 8], [-17, -5, 5, 17], [-29, -9, 9, 29], [-42, -13, 13, 42], [-60, -18, 18, 60], [-80, -24, 24, 80], [-106, -33, 33, 106], [-183, -47, 47, 183]];
const CODELENGTH_ORDER: [usize; 21] = [17, 18, 19, 20, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15, 16];
const LONGEST_CODE: u32 = 16;
const MOST_SYMBOLS: usize = 1 << 14;

fn broken<T>(what: &'static str) -> Result<T, Ktx2Refusal> {
    Err(Ktx2Refusal::Malformed(what))
}

struct Bits<'a> {
    bytes: &'a [u8],
    at: usize,
    held: u64,
    count: u32,
}

impl<'a> Bits<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0, held: 0, count: 0 }
    }

    fn peek(&mut self, count: u32) -> u32 {
        while self.count < count {
            self.held |= u64::from(self.bytes.get(self.at).copied().unwrap_or(0)) << self.count;
            self.at += 1;
            self.count += 8;
        }
        (self.held & ((1 << count) - 1)) as u32
    }

    fn take(&mut self, count: u32) -> u32 {
        let value = self.peek(count);
        self.held >>= count;
        self.count -= count;
        value
    }

    fn overrun(&self) -> bool {
        self.at > self.bytes.len() + 8
    }

    fn variable(&mut self, chunk: u32) -> Result<u32, Ktx2Refusal> {
        let (mut value, mut shift) = (0u64, 0);
        loop {
            let part = self.take(chunk + 1);
            value |= u64::from(part & ((1 << chunk) - 1)) << shift;
            shift += chunk;
            if part >> chunk == 0 {
                return u32::try_from(value).or_else(|_| broken("number too large"));
            }
            if shift >= 32 {
                return broken("number too large");
            }
        }
    }
}

/// 🌳️ A canonical Huffman code read least significant bit first, as a direct lookup by the next `width` bits.
struct Code {
    width: u32,
    lookup: Vec<u32>,
}

impl Code {
    fn build(sizes: &[u8]) -> Result<Self, Ktx2Refusal> {
        let mut counts = [0u32; LONGEST_CODE as usize + 1];
        for size in sizes {
            *counts.get_mut(usize::from(*size)).ok_or(Ktx2Refusal::Malformed("code length"))? += 1;
        }
        let used = sizes.len() as u32 - counts[0];
        let Some(width) = (1..=LONGEST_CODE).rev().find(|length| counts[*length as usize] > 0) else { return Ok(Self { width: 0, lookup: Vec::new() }) };
        let room: u64 = (1..=width).map(|length| u64::from(counts[length as usize]) << (width - length)).sum();
        if room > 1 << width || (room != 1 << width && used != 1) {
            return broken("Huffman code");
        }
        let mut next = [0u32; LONGEST_CODE as usize + 1];
        for length in 1..LONGEST_CODE as usize {
            next[length + 1] = (next[length] + counts[length]) << 1;
        }
        let mut lookup = vec![u32::MAX; 1 << width];
        for (symbol, size) in sizes.iter().enumerate().filter(|(_, size)| **size > 0) {
            let size = u32::from(*size);
            let code = next[size as usize];
            next[size as usize] += 1;
            let mut at = (code.reverse_bits() >> (32 - size)) as usize;
            while at < lookup.len() {
                lookup[at] = (size << 16) | symbol as u32;
                at += 1 << size;
            }
        }
        Ok(Self { width, lookup })
    }

    fn read(bits: &mut Bits<'_>) -> Result<Self, Ktx2Refusal> {
        let total = bits.take(14) as usize;
        if total == 0 {
            return Self::build(&[]);
        }
        if total > MOST_SYMBOLS {
            return broken("symbol count");
        }
        let meta = bits.take(5) as usize;
        if meta == 0 || meta > CODELENGTH_ORDER.len() {
            return broken("code length count");
        }
        let mut meta_sizes = [0u8; 21];
        for at in CODELENGTH_ORDER.iter().take(meta) {
            meta_sizes[*at] = bits.take(3) as u8;
        }
        let meta = Self::build(&meta_sizes)?;
        let mut sizes = vec![0u8; total];
        let mut at = 0;
        while at < total {
            match meta.decode(bits)? {
                value @ 0..=16 => {
                    sizes[at] = value as u8;
                    at += 1;
                }
                17 => at += bits.take(3) as usize + 3,
                18 => at += bits.take(7) as usize + 11,
                repeat => {
                    let run = if repeat == 19 { bits.take(2) as usize + 3 } else { bits.take(7) as usize + 7 };
                    let previous = at.checked_sub(1).map(|previous| sizes[previous]).filter(|size| *size != 0).ok_or(Ktx2Refusal::Malformed("repeated code length"))?;
                    sizes.get_mut(at..at + run).ok_or(Ktx2Refusal::Malformed("code length run"))?.fill(previous);
                    at += run;
                }
            }
        }
        if at != total {
            return broken("code length run");
        }
        Self::build(&sizes)
    }

    fn decode(&self, bits: &mut Bits<'_>) -> Result<u32, Ktx2Refusal> {
        let entry = self.lookup.get(bits.peek(self.width) as usize).copied().filter(|entry| *entry != u32::MAX).ok_or(Ktx2Refusal::Malformed("Huffman symbol"))?;
        bits.take(entry >> 16);
        Ok(entry & 0xffff)
    }
}

struct Endpoint {
    color: [u8; 3],
    intensity: u8,
}

impl Endpoint {
    fn colors(&self) -> [[u8; 3]; 4] {
        let base = self.color.map(|value| i32::from((value << 3) | (value >> 2)));
        INTENSITIES[usize::from(self.intensity & 7)].map(|offset| base.map(|value| (value + offset).clamp(0, 255) as u8))
    }
}

fn endpoints(bytes: &[u8], count: usize) -> Result<Vec<Endpoint>, Ktx2Refusal> {
    let mut bits = Bits::new(bytes);
    let colors = [Code::read(&mut bits)?, Code::read(&mut bits)?, Code::read(&mut bits)?];
    let intensities = Code::read(&mut bits)?;
    let channels = if bits.take(1) == 1 { 1 } else { 3 };
    let (mut previous, mut intensity) = ([16u32; 3], 0u32);
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        intensity = (intensities.decode(&mut bits)? + intensity) & 7;
        for value in previous.iter_mut().take(channels) {
            let code = &colors[usize::from(*value > 9) + usize::from(*value > 21)];
            *value = (*value + code.decode(&mut bits)?) & 31;
        }
        if channels == 1 {
            previous = [previous[0]; 3];
        }
        out.push(Endpoint { color: previous.map(|value| value as u8), intensity: intensity as u8 });
    }
    if bits.overrun() {
        return broken("endpoint palette ends early");
    }
    Ok(out)
}

fn selectors(bytes: &[u8], count: usize) -> Result<Vec<[u8; 4]>, Ktx2Refusal> {
    let mut bits = Bits::new(bytes);
    if bits.take(1) == 1 || bits.take(1) == 1 {
        return Err(Ktx2Refusal::Unsupported("global selector codebook"));
    }
    let mut out = Vec::with_capacity(count);
    if bits.take(1) == 1 {
        out.extend((0..count).map(|_| std::array::from_fn(|_| bits.take(8) as u8)));
    } else {
        let deltas = Code::read(&mut bits)?;
        let mut previous: [u8; 4] = std::array::from_fn(|_| bits.take(8) as u8);
        out.push(previous);
        for _ in 1..count {
            for row in &mut previous {
                *row ^= deltas.decode(&mut bits)? as u8;
            }
            out.push(previous);
        }
    }
    if bits.overrun() {
        return broken("selector palette ends early");
    }
    Ok(out)
}

struct Tables {
    predictors: Code,
    deltas: Code,
    selectors: Code,
    runs: Code,
    history: usize,
}

fn tables(bytes: &[u8]) -> Result<Tables, Ktx2Refusal> {
    let mut bits = Bits::new(bytes);
    let tables = Tables { predictors: Code::read(&mut bits)?, deltas: Code::read(&mut bits)?, selectors: Code::read(&mut bits)?, runs: Code::read(&mut bits)?, history: bits.take(13) as usize };
    if tables.history == 0 {
        return broken("selector history size");
    }
    Ok(tables)
}

/// 🧩️ Calls `block` with the endpoint and selector index of every block of a slice in row order.
fn blocks(data: &[u8], tables: &Tables, columns: usize, rows: usize, endpoints: usize, selectors: usize, mut block: impl FnMut(usize, usize, usize, usize)) -> Result<(), Ktx2Refusal> {
    let mut bits = Bits::new(data);
    let mut history = vec![0usize; tables.history];
    let mut rover = history.len() / 2;
    let mut below = vec![0u8; columns];
    let (mut above, mut current) = (vec![0usize; columns], vec![0usize; columns]);
    let (mut predictors, mut last_symbol, mut repeats, mut endpoint, mut run) = (0u32, 0u32, 0u32, 0usize, 0usize);
    for row in 0..rows {
        for column in 0..columns {
            if column % 2 == 0 {
                if row % 2 == 0 {
                    if repeats > 0 {
                        repeats -= 1;
                        predictors = last_symbol;
                    } else {
                        predictors = tables.predictors.decode(&mut bits)?;
                        if predictors == 256 {
                            repeats = bits.variable(4)?.saturating_add(2);
                            predictors = last_symbol;
                        } else {
                            last_symbol = predictors;
                        }
                    }
                    below[column] = (predictors >> 4) as u8;
                } else {
                    predictors = u32::from(below[column]);
                }
            }
            let predictor = predictors & 3;
            predictors >>= 2;
            endpoint = match predictor {
                0 if column > 0 => endpoint,
                1 if row > 0 => above[column],
                2 if row > 0 && column > 0 => above[column - 1],
                3 => {
                    let next = tables.deltas.decode(&mut bits)? as usize + endpoint;
                    if next >= endpoints { next - endpoints } else { next }
                }
                _ => return broken("endpoint predicted from outside the slice"),
            };
            let mut symbol = selectors;
            if run > 0 {
                run -= 1;
            } else {
                symbol = tables.selectors.decode(&mut bits)? as usize;
                if symbol == selectors + tables.history {
                    let length = tables.runs.decode(&mut bits)?;
                    let length = if length == 63 { bits.variable(7)? as usize } else { length as usize }.saturating_add(3);
                    if length > columns * rows {
                        return broken("selector run");
                    }
                    run = length - 1;
                    symbol = selectors;
                }
            }
            let selector = if symbol >= selectors {
                let index = symbol - selectors;
                let chosen = *history.get(index).ok_or(Ktx2Refusal::Malformed("selector history index"))?;
                if index > 0 {
                    history.swap(index / 2, index);
                }
                chosen
            } else {
                history[rover] = symbol;
                rover += 1;
                if rover == history.len() {
                    rover = history.len() / 2;
                }
                symbol
            };
            if endpoint >= endpoints || selector >= selectors {
                return broken("palette index");
            }
            current[column] = endpoint;
            block(column, row, endpoint, selector);
        }
        std::mem::swap(&mut above, &mut current);
        if bits.overrun() {
            return broken("slice ends early");
        }
    }
    Ok(())
}

/// 🖼️ Fills `pixels` with the level: color from the first slice, alpha from the green channel of the second.
#[expect(clippy::too_many_arguments, reason = "one level: its global data, its bytes and its place")]
pub(super) fn decode(global: &[u8], data: &[u8], level: usize, levels: usize, second: bool, width: u32, height: u32, pixels: &mut [u8]) -> Result<(), Ktx2Refusal> {
    let half = |at: usize| global.get(at..at + 2).map(|two| usize::from(u16::from_le_bytes([two[0], two[1]]))).ok_or(Ktx2Refusal::Malformed("short global data"));
    let (endpoint_count, selector_count) = (half(0)?, half(2)?);
    if endpoint_count == 0 || selector_count == 0 {
        return broken("empty palette");
    }
    let start = 20 + levels as u64 * 20;
    let lengths = [u64::from(u32_at(global, 4)?), u64::from(u32_at(global, 8)?), u64::from(u32_at(global, 12)?)];
    let endpoint_data = slice(global, start, lengths[0])?;
    let selector_data = slice(global, start + lengths[0], lengths[1])?;
    let table_data = slice(global, start + lengths[0] + lengths[1], lengths[2])?;
    let description = 20 + level * 20;
    let field = |index: usize| u32_at(global, description + index * 4).map(u64::from);
    if field(0)? & 2 != 0 {
        return Err(Ktx2Refusal::Unsupported("texture video frame"));
    }
    let tables = tables(table_data)?;
    let palette: Vec<[[u8; 3]; 4]> = endpoints(endpoint_data, endpoint_count)?.iter().map(Endpoint::colors).collect();
    let patterns = selectors(selector_data, selector_count)?;
    let (width, height) = (width as usize, height as usize);
    let (columns, rows) = (width.div_ceil(4), height.div_ceil(4));
    for pass in 0..1 + usize::from(second) {
        let stream = slice(data, field(1 + pass * 2)?, field(2 + pass * 2)?)?;
        blocks(stream, &tables, columns, rows, palette.len(), patterns.len(), |column, row, endpoint, selector| {
            let (colors, pattern) = (&palette[endpoint], &patterns[selector]);
            for y in 0..(height - row * 4).min(4) {
                for x in 0..(width - column * 4).min(4) {
                    let color = colors[usize::from((pattern[y] >> (x * 2)) & 3)];
                    let at = ((row * 4 + y) * width + column * 4 + x) * 4;
                    if pass == 0 {
                        pixels[at..at + 3].copy_from_slice(&color);
                    } else {
                        pixels[at + 3] = color[1];
                    }
                }
            }
        })?;
    }
    Ok(())
}
