//! 🖼️ Tree row thumbnails: a 16×16 picture of an RGBA8 image as an indexed PNG data URL short enough for one `UiText`.
//!
//! The work per thumbnail is bounded by [`SIDE`]² cells of at most [`SAMPLES`]² samples, whatever the image size. TypeScript twin: `🟦️.ts`.

/// 📐️ Edge length of every thumbnail.
pub const SIDE: usize = 16;
/// 🎯️ Most samples one cell takes along one axis.
pub const SAMPLES: usize = 4;
const CELLS: usize = SIDE * SIDE;
const COLORS: usize = 16;
const ROW: usize = 1 + SIDE / 2;
const PREFIX: &str = "data:image/png;base64,";
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// 🧱️ One thumbnail's pixels, row-major straight RGBA.
pub type Cells = [[u8; 4]; CELLS];

fn fitted(width: usize, height: usize) -> (usize, usize) {
    let long = width.max(height);
    let fit = |side: usize| ((side * SIDE * 2 + long) / (long * 2)).clamp(1, SIDE);
    (fit(width), fit(height))
}

fn cell_samples(cell: usize, cells: usize, extent: usize) -> impl Iterator<Item = usize> {
    let start = cell * extent / cells;
    let span = ((cell + 1) * extent).div_ceil(cells) - start;
    let count = span.min(SAMPLES);
    (0..count).map(move |index| start + (2 * index + 1) * span / (2 * count))
}

/// 🔬️ Fits the image into the square, centred on transparency, by alpha-weighted averaging; `None` for an empty or short image.
pub fn sample(rgba: &[u8], width: usize, height: usize) -> Option<Cells> {
    let bytes = width.checked_mul(height)?.checked_mul(4)?;
    if bytes == 0 || rgba.len() < bytes {
        return None;
    }
    let (columns, rows) = fitted(width, height);
    let (left, top) = ((SIDE - columns) / 2, (SIDE - rows) / 2);
    let mut cells = [[0; 4]; CELLS];
    for row in 0..rows {
        for column in 0..columns {
            let (mut color, mut alpha, mut count) = ([0_u32; 3], 0_u32, 0_u32);
            for y in cell_samples(row, rows, height) {
                for x in cell_samples(column, columns, width) {
                    let pixel = &rgba[(y * width + x) * 4..][..4];
                    let weight = u32::from(pixel[3]);
                    for channel in 0..3 {
                        color[channel] += u32::from(pixel[channel]) * weight;
                    }
                    alpha += weight;
                    count += 1;
                }
            }
            if alpha > 0 {
                let channel = |index: usize| ((color[index] + alpha / 2) / alpha) as u8;
                cells[(top + row) * SIDE + left + column] = [channel(0), channel(1), channel(2), ((alpha + count / 2) / count) as u8];
            }
        }
    }
    Some(cells)
}

fn widest(group: &[usize], cells: &Cells) -> (u8, usize) {
    (0..4).fold((0, 0), |best, channel| {
        let values = group.iter().map(|&at| cells[at][channel]);
        let range = values.clone().max().unwrap_or(0) - values.min().unwrap_or(0);
        if range > best.0 { (range, channel) } else { best }
    })
}

/// 🎨️ Median cut to at most sixteen colors that keeps equal colors together, so sixteen or fewer survive exactly.
fn quantize(cells: &Cells) -> (Vec<[u8; 4]>, [u8; CELLS]) {
    let mut groups: Vec<Vec<usize>> = vec![(0..CELLS).collect()];
    while groups.len() < COLORS {
        let mut chosen = None;
        let mut most = 0;
        for (index, group) in groups.iter().enumerate() {
            let (range, channel) = widest(group, cells);
            if range > most {
                most = range;
                chosen = Some((index, channel));
            }
        }
        let Some((index, channel)) = chosen else { break };
        let mut group = std::mem::take(&mut groups[index]);
        group.sort_by_key(|&at| (cells[at][channel], cells[at]));
        let differs = |at: usize| cells[group[at]][channel] != cells[group[at - 1]][channel];
        let middle = group.len() / 2;
        let cut = (middle.max(1)..group.len()).find(|&at| differs(at)).or_else(|| (1..middle).rev().find(|&at| differs(at))).expect("a group with a range has a boundary");
        let upper = group.split_off(cut);
        groups[index] = group;
        groups.push(upper);
    }
    let mut indices = [0; CELLS];
    let palette = groups
        .iter()
        .enumerate()
        .map(|(color, group)| {
            let mut sum = [0_u32; 4];
            for &at in group {
                indices[at] = color as u8;
                for channel in 0..4 {
                    sum[channel] += u32::from(cells[at][channel]);
                }
            }
            let count = group.len() as u32;
            sum.map(|total| ((total + count / 2) / count) as u8)
        })
        .collect();
    (palette, indices)
}

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, &byte| (0..8).fold(crc ^ u32::from(byte), |crc, _| (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg())))
}

fn adler32(bytes: &[u8]) -> u32 {
    let (low, high) = bytes.iter().fold((1_u32, 0_u32), |(low, high), &byte| {
        let low = (low + u32::from(byte)) % 65_521;
        (low, (high + low) % 65_521)
    });
    (high << 16) | low
}

fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    png.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = png.len();
    png.extend_from_slice(kind);
    png.extend_from_slice(data);
    let crc = crc32(&png[start..]);
    png.extend_from_slice(&crc.to_be_bytes());
}

fn base64(bytes: &[u8], output: &mut String) {
    for group in bytes.chunks(3) {
        let word = (0..3).fold(0_u32, |word, index| (word << 8) | u32::from(group.get(index).copied().unwrap_or(0)));
        for index in 0..4 {
            output.push(if index <= group.len() { ALPHABET[(word >> (18 - 6 * index)) as usize & 63] as char } else { '=' });
        }
    }
}

fn unbase64(text: &str) -> Option<Vec<u8>> {
    let (mut bytes, mut word, mut bits) = (Vec::new(), 0_u32, 0);
    for byte in text.bytes().take_while(|&byte| byte != b'=') {
        word = (word << 6) | ALPHABET.iter().position(|&entry| entry == byte)? as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((word >> bits) as u8);
        }
    }
    Some(bytes)
}

/// 📦️ Writes the cells as a 4-bit indexed PNG with a stored deflate block, as a data URL.
pub fn data_url(cells: &Cells) -> String {
    let (palette, indices) = quantize(cells);
    let mut raw = [0; ROW * SIDE];
    for (at, &index) in indices.iter().enumerate() {
        raw[(at / SIDE) * ROW + 1 + (at % SIDE) / 2] |= index << if at % 2 == 0 { 4 } else { 0 };
    }
    let mut stream = vec![0x78, 0x01, 0x01];
    stream.extend_from_slice(&(raw.len() as u16).to_le_bytes());
    stream.extend_from_slice(&(!(raw.len() as u16)).to_le_bytes());
    stream.extend_from_slice(&raw);
    stream.extend_from_slice(&adler32(&raw).to_be_bytes());
    let mut header = [0; 13];
    header[..4].copy_from_slice(&(SIDE as u32).to_be_bytes());
    header[4..8].copy_from_slice(&(SIDE as u32).to_be_bytes());
    header[8] = 4;
    header[9] = 3;
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut png, b"IHDR", &header);
    chunk(&mut png, b"PLTE", &palette.iter().flat_map(|color| [color[0], color[1], color[2]]).collect::<Vec<_>>());
    chunk(&mut png, b"tRNS", &palette.iter().map(|color| color[3]).collect::<Vec<_>>());
    chunk(&mut png, b"IDAT", &stream);
    chunk(&mut png, b"IEND", &[]);
    let mut url = PREFIX.to_owned();
    base64(&png, &mut url);
    url
}

/// 🖼️ The thumbnail of an RGBA8 image.
pub fn render(rgba: &[u8], width: usize, height: usize) -> Option<String> {
    sample(rgba, width, height).map(|cells| data_url(&cells))
}

/// 🔎️ Reads back the pixels of a URL [`data_url`] wrote, for a renderer that paints the cells itself; anything else is `None`.
pub fn decode(url: &str) -> Option<Cells> {
    let png = unbase64(url.strip_prefix(PREFIX)?)?;
    let mut rest = png.strip_prefix(&b"\x89PNG\r\n\x1a\n"[..])?;
    let (mut colors, mut alphas, mut raw) = (&[][..], &[][..], &[][..]);
    while rest.len() >= 12 {
        let length = u32::from_be_bytes(rest[..4].try_into().ok()?) as usize;
        let data = rest.get(8..8 + length)?;
        match &rest[4..8] {
            b"PLTE" => colors = data,
            b"tRNS" => alphas = data,
            b"IDAT" => raw = data.get(7..7 + ROW * SIDE)?,
            _ => {}
        }
        rest = rest.get(12 + length..)?;
    }
    if raw.is_empty() {
        return None;
    }
    let mut cells = [[0; 4]; CELLS];
    for (at, cell) in cells.iter_mut().enumerate() {
        let byte = raw[(at / SIDE) * ROW + 1 + (at % SIDE) / 2];
        let index = usize::from(if at % 2 == 0 { byte >> 4 } else { byte & 15 });
        let color = colors.get(index * 3..index * 3 + 3)?;
        *cell = [color[0], color[1], color[2], *alphas.get(index)?];
    }
    Some(cells)
}

/// 🗃️ Least-recently-used thumbnails keyed by the content identity of the image they show.
pub struct Cache {
    capacity: usize,
    entries: Vec<(String, String)>,
}

impl Cache {
    /// 🌱️ An empty cache holding at most `capacity` thumbnails.
    pub const fn new(capacity: usize) -> Self {
        Self { capacity, entries: Vec::new() }
    }

    /// 🧲️ The cached thumbnail of `key`, else one made while `budget` lasts; a row left over keeps its icon until the next render.
    pub fn resolve(&mut self, key: &str, budget: &mut usize, make: impl FnOnce() -> Option<String>) -> Option<String> {
        if let Some(at) = self.entries.iter().position(|(entry, _)| entry == key) {
            let entry = self.entries.remove(at);
            let url = entry.1.clone();
            self.entries.push(entry);
            return Some(url);
        }
        *budget = budget.checked_sub(1)?;
        let url = make()?;
        if self.entries.len() >= self.capacity.max(1) {
            self.entries.remove(0);
        }
        self.entries.push((key.to_owned(), url.clone()));
        Some(url)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
