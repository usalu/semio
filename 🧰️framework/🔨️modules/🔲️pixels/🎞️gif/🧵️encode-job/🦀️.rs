//! ✍️ GIF writing as resumable work: variable-width LZW, colour tables, data sub-blocks and the single-frame GIF89a file; twin of `🟦️.ts`.
//! <https://www.w3.org/Graphics/GIF/spec-gif89a.txt>

use semio_framework_pixels_pages::{Pages, PAGE_BYTES};
use std::collections::HashMap;

pub const GIF_MAXIMUM_PIXELS: u64 = 16_777_216;
/// ⏱️ Most pixels one [`GifEncodeJob::advance`] call works through.
pub const GIF_MAXIMUM_ENCODE_TURN: usize = 65_536;
/// 🧮️ The largest size in bytes of every buffer a writer job holds; its dictionary is a map of at most 4096 entries.
pub const GIF_WRITE_BUFFERS: [(&str, usize); 3] = [("page", PAGE_BYTES), ("subBlock", 255), ("palette", 256 * 3)];

/// 🖼️ One palette image; `transparent_index` names the entry that paints nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GifIndexedImage {
    pub width: u32,
    pub height: u32,
    pub palette: Vec<[u8; 3]>,
    pub indices: Pages<u8>,
    pub transparent_index: Option<u8>,
    /// Every opaque pixel kept its colour.
    pub exact: bool,
}

/// 📐️ The packed size field `N` of a colour table: the smallest with `2^(N+1)` entries for `len` colours.
pub fn color_table_size_field(len: usize) -> u8 {
    let mut size = 0_u8;
    while (1_usize << (u32::from(size) + 1)) < len.max(1) {
        size += 1;
    }
    size
}

/// 📐️ The smallest legal LZW minimum code size, 2 to 8, covering `palette_len` entries.
pub fn min_code_size_for(palette_len: usize) -> u8 {
    let mut bits = 2_u8;
    while (1_usize << bits) < palette_len.max(1) {
        bits += 1;
    }
    bits
}

/// 🎨️ Appends `palette` padded with black to its power-of-two size on disk.
pub fn write_color_table(out: &mut Vec<u8>, palette: &[[u8; 3]]) {
    for at in 0..1_usize << (color_table_size_field(palette.len()) + 1) {
        out.extend_from_slice(&palette.get(at).copied().unwrap_or([0; 3]));
    }
}

/// 🧱️ Frames a byte stream as length-prefixed sub-blocks of at most 255 bytes, one byte at a time.
pub struct GifSubBlocks {
    block: [u8; 255],
    filled: usize,
}

impl Default for GifSubBlocks {
    fn default() -> Self {
        Self { block: [0; 255], filled: 0 }
    }
}

impl GifSubBlocks {
    pub fn push(&mut self, byte: u8, emit: &mut impl FnMut(u8)) {
        self.block[self.filled] = byte;
        self.filled += 1;
        if self.filled == self.block.len() {
            self.flush(emit);
        }
    }

    /// 🏁️ Emits the last block and the empty one that ends the sequence.
    pub fn finish(&mut self, emit: &mut impl FnMut(u8)) {
        self.flush(emit);
        emit(0);
    }

    fn flush(&mut self, emit: &mut impl FnMut(u8)) {
        if self.filled != 0 {
            emit(self.filled as u8);
            self.block[..self.filled].iter().for_each(|&byte| emit(byte));
            self.filled = 0;
        }
    }
}

/// 📦️ `data` as one terminated sub-block sequence.
pub fn pack_sub_blocks(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + data.len() / 255 + 2);
    let mut blocks = GifSubBlocks::default();
    for &byte in data {
        blocks.push(byte, &mut |framed| out.push(framed));
    }
    blocks.finish(&mut |framed| out.push(framed));
    out
}

/// 🧬️ Resumable GIF LZW over a stream of indices: clear and end codes, widths up to 12 bits, table reset when full.
/// The width grows one entry later than a decoder's, because the encoder learns each string one symbol earlier.
pub struct GifLzwEncoder {
    minimum: u32,
    dictionary: HashMap<u32, u16>,
    held: u32,
    bits: u32,
    code_size: u32,
    next_code: u32,
    current: Option<u32>,
    fresh: bool,
    started: bool,
}

impl GifLzwEncoder {
    /// 🌱️ `minimum_code_size` is 2 to 8 and every index is below `1 << minimum_code_size`.
    pub fn new(minimum_code_size: u8) -> Self {
        let minimum = u32::from(minimum_code_size);
        Self { minimum, dictionary: HashMap::with_capacity(4096), held: 0, bits: 0, code_size: minimum + 1, next_code: (1 << minimum) + 2, current: None, fresh: false, started: false }
    }

    /// ▶️ Consumes the next `indices` of the stream and emits the finished code bytes.
    pub fn feed(&mut self, indices: &[u8], emit: &mut impl FnMut(u8)) {
        self.start(emit);
        let clear = 1_u32 << self.minimum;
        for &index in indices {
            let symbol = u32::from(index);
            let Some(current) = self.current else {
                self.current = Some(symbol);
                continue;
            };
            let key = (current << 8) | symbol;
            if let Some(&known) = self.dictionary.get(&key) {
                self.current = Some(u32::from(known));
                continue;
            }
            self.write(current, emit);
            self.fresh = true;
            self.dictionary.insert(key, self.next_code as u16);
            self.next_code += 1;
            self.grow();
            if self.next_code >= 4096 {
                self.write(clear, emit);
                self.dictionary.clear();
                self.code_size = self.minimum + 1;
                self.next_code = clear + 2;
                self.fresh = false;
            }
            self.current = Some(symbol);
        }
    }

    /// 🏁️ Emits the last code, the end code and the partial byte.
    pub fn finish(mut self, emit: &mut impl FnMut(u8)) {
        self.start(emit);
        if let Some(current) = self.current {
            self.write(current, emit);
        }
        if self.fresh {
            self.next_code += 1;
            self.grow();
        }
        self.write((1 << self.minimum) + 1, emit);
        if self.bits > 0 {
            emit(self.held as u8);
        }
    }

    fn start(&mut self, emit: &mut impl FnMut(u8)) {
        if !self.started {
            self.write(1 << self.minimum, emit);
            self.started = true;
        }
    }

    fn write(&mut self, code: u32, emit: &mut impl FnMut(u8)) {
        self.held |= code << self.bits;
        self.bits += self.code_size;
        while self.bits >= 8 {
            emit(self.held as u8);
            self.held >>= 8;
            self.bits -= 8;
        }
    }

    fn grow(&mut self) {
        if self.next_code > 1 << self.code_size && self.code_size < 12 {
            self.code_size += 1;
        }
    }
}

/// 🧬️ The whole LZW code stream of `indices` in one call, without sub-block framing; its size is not bounded like a job's buffers.
pub fn lzw_encode(indices: &[u8], minimum_code_size: u8) -> Vec<u8> {
    let mut out = Vec::new();
    let mut lzw = GifLzwEncoder::new(minimum_code_size);
    lzw.feed(indices, &mut |byte| out.push(byte));
    lzw.finish(&mut |byte| out.push(byte));
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GifEncodeRefusal {
    Extent,
    IndexLength,
    Palette,
    Index,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GifEncodeProgress {
    pub completed: usize,
    pub total: usize,
    pub done: bool,
    pub cancelled: bool,
}

/// 📤️ Resumable single-frame GIF89a file. Work is counted in pixels. It consumes the image's index pages, releasing each when encoded, and its
/// file leaves page by page: [`GifEncodeJob::take_page`] may be called at any time, so only the pages not yet taken are held.
pub struct GifEncodeJob {
    indices: Pages<u8>,
    entries: usize,
    lzw: Option<GifLzwEncoder>,
    blocks: GifSubBlocks,
    file: Pages<u8>,
    at: usize,
    total: usize,
    trash: Vec<Vec<u8>>,
    finished: bool,
    cancelled: bool,
    refusal: Option<GifEncodeRefusal>,
}

impl GifEncodeJob {
    pub fn new(image: GifIndexedImage) -> Result<Self, GifEncodeRefusal> {
        let GifIndexedImage { width, height, palette, indices, transparent_index, .. } = image;
        let pixels = u64::from(width) * u64::from(height);
        if width == 0 || height == 0 || width > 65_535 || height > 65_535 || pixels > GIF_MAXIMUM_PIXELS {
            return Err(GifEncodeRefusal::Extent);
        }
        if indices.len() as u64 != pixels {
            return Err(GifEncodeRefusal::IndexLength);
        }
        let entries = palette.len();
        if entries == 0 || entries > 256 {
            return Err(GifEncodeRefusal::Palette);
        }
        if transparent_index.is_some_and(|index| usize::from(index) >= entries) {
            return Err(GifEncodeRefusal::Index);
        }
        let minimum = min_code_size_for(entries);
        let (wide, high) = ((width as u16).to_le_bytes(), (height as u16).to_le_bytes());
        let mut head = b"GIF89a".to_vec();
        head.extend_from_slice(&wide);
        head.extend_from_slice(&high);
        head.extend_from_slice(&[0x80 | color_table_size_field(entries), 0, 0]);
        write_color_table(&mut head, &palette);
        head.extend_from_slice(&[0x21, 0xf9, 4, u8::from(transparent_index.is_some()), 0, 0, transparent_index.unwrap_or(0), 0]);
        head.extend_from_slice(&[0x2c, 0, 0, 0, 0, wide[0], wide[1], high[0], high[1], 0, minimum]);
        let total = indices.len();
        Ok(Self { indices, entries, lzw: Some(GifLzwEncoder::new(minimum)), blocks: GifSubBlocks::default(), file: Pages::from(head.as_slice()), at: 0, total, trash: Vec::new(), finished: false, cancelled: false, refusal: None })
    }

    /// 🛑️ Stops the job; further `advance` calls release one page each until [`GifEncodeJob::released`].
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.indices.discard(&mut self.trash);
        self.file.discard(&mut self.trash);
    }

    pub fn released(&self) -> bool {
        self.trash.is_empty()
    }

    /// ⚖️ Bytes allocated for the index pages, the file pages not yet taken and what waits for release; a caller meters a step by the difference.
    pub fn held_bytes(&self) -> usize {
        self.indices.held_bytes() + self.file.held_bytes() + self.trash.iter().map(Vec::capacity).sum::<usize>()
    }

    pub fn progress(&self) -> GifEncodeProgress {
        GifEncodeProgress { completed: self.at, total: self.total, done: self.finished && self.released() && !self.cancelled, cancelled: self.cancelled }
    }

    /// 📤️ The next page of the file, at most 1 MiB: a full one while encoding, any remaining one once done; else `None`.
    pub fn take_page(&mut self) -> Option<Vec<u8>> {
        if self.cancelled || (!self.progress().done && self.file.pages() < 2) {
            return None;
        }
        self.file.pop_front()
    }

    /// ▶️ Releases one page or encodes at most `maximum` (at most 65536) pixels; an index past the palette refuses the job for good.
    pub fn advance(&mut self, maximum: usize) -> Result<GifEncodeProgress, GifEncodeRefusal> {
        if let Some(refusal) = self.refusal {
            return Err(refusal);
        }
        if self.trash.pop().is_some() || self.cancelled || self.finished || maximum == 0 {
            return Ok(self.progress());
        }
        let run = self.indices.run(self.at);
        let chunk = &run[..run.len().min(maximum).min(GIF_MAXIMUM_ENCODE_TURN).min(self.total - self.at)];
        if chunk.iter().any(|&index| usize::from(index) >= self.entries) {
            self.refusal = Some(GifEncodeRefusal::Index);
            return Err(GifEncodeRefusal::Index);
        }
        let (file, blocks) = (&mut self.file, &mut self.blocks);
        if let Some(lzw) = &mut self.lzw {
            lzw.feed(chunk, &mut |byte| blocks.push(byte, &mut |framed| file.push(framed)));
        }
        self.at += chunk.len();
        if self.at % Pages::<u8>::ITEMS == 0 || self.at == self.total {
            self.trash.extend(self.indices.pop_front());
        }
        if self.at == self.total {
            if let Some(lzw) = self.lzw.take() {
                lzw.finish(&mut |byte| blocks.push(byte, &mut |framed| file.push(framed)));
            }
            blocks.finish(&mut |framed| file.push(framed));
            file.push(0x3b);
            self.finished = true;
        }
        Ok(self.progress())
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
