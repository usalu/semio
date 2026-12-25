//! 🖼️ A PNG of a paint composite that is patched in place while a stroke is open: stored (uncompressed) deflate blocks,
//! one IDAT chunk per row tile and a base64 text kept beside it, so a tick re-encodes only the tiles the brush touched.
//! The stroke's commit goes back to the compressing encoder.
//! <https://www.w3.org/TR/png-3/> <https://www.rfc-editor.org/rfc/rfc1950> <https://www.rfc-editor.org/rfc/rfc1951#section-3.2.4>

use semio_framework_deflate::checksum::{adler32_update, crc32_update};
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::PaintRect;

pub const LIVE_PNG_TILE: usize = 64;
const ADLER_MODULUS: i64 = 65_521;
const CHUNK_OVERHEAD: usize = 17;

/// 🧱️ A patchable stored-block PNG of one `side`² RGBA image and its base64 text.
pub struct LivePng {
    side: usize,
    tile: usize,
    png: Vec<u8>,
    text: Vec<u8>,
    first: usize,
    adler: (i64, i64),
}

fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    png.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = png.len();
    png.extend_from_slice(kind);
    png.extend_from_slice(data);
    let crc = crc32_update(0, &png[start..]);
    png.extend_from_slice(&crc.to_be_bytes());
}

impl LivePng {
    /// 🆕️ Encodes `pixels` whole; `tile` is the most pixels of a row one chunk carries.
    pub fn new(side: usize, tile: usize, pixels: &[u8]) -> Self {
        let tile = tile.clamp(1, 16_000);
        let mut png = vec![137, 80, 78, 71, 13, 10, 26, 10];
        let mut header = Vec::with_capacity(13);
        header.extend_from_slice(&(side as u32).to_be_bytes());
        header.extend_from_slice(&(side as u32).to_be_bytes());
        header.extend_from_slice(&[8, 6, 0, 0, 0]);
        chunk(&mut png, b"IHDR", &header);
        chunk(&mut png, b"IDAT", &[0x78, 0x01]);
        let first = png.len();
        let mut adler = 1;
        let mut data = Vec::with_capacity(tile * 4 + 6);
        for y in 0..side {
            for x in (0..side).step_by(tile) {
                let width = tile.min(side - x);
                let payload = usize::from(x == 0) + width * 4;
                data.clear();
                data.push(u8::from(y + 1 == side && x + width == side));
                data.extend_from_slice(&(payload as u16).to_le_bytes());
                data.extend_from_slice(&(!(payload as u16)).to_le_bytes());
                if x == 0 {
                    data.push(0);
                }
                data.extend_from_slice(&pixels[(y * side + x) * 4..(y * side + x + width) * 4]);
                adler = adler32_update(adler, &data[5..]);
                chunk(&mut png, b"IDAT", &data);
            }
        }
        chunk(&mut png, b"IDAT", &adler.to_be_bytes());
        chunk(&mut png, b"IEND", &[]);
        let mut text = vec![0; png.len().div_ceil(3) * 4];
        let _ = base64_codec::base64_standard_encode_into(&png, &mut text);
        Self { side, tile, png, text, first, adler: (i64::from(adler & 0xffff), i64::from(adler >> 16)) }
    }

    /// 📄️ The PNG bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.png
    }

    /// 🔤️ The base64 text of [`Self::bytes`].
    pub fn base64(&self) -> &str {
        std::str::from_utf8(&self.text).unwrap_or_default()
    }

    fn encode_text(&mut self, start: usize, end: usize) -> usize {
        let from = start / 3 * 3;
        let to = (end.div_ceil(3) * 3).min(self.png.len());
        let _ = base64_codec::base64_standard_encode_into(&self.png[from..to], &mut self.text[from / 3 * 4..]);
        to - from
    }

    fn seal(&mut self, start: usize, end: usize) -> usize {
        let crc = crc32_update(0, &self.png[start + 4..end - 4]);
        self.png[end - 4..end].copy_from_slice(&crc.to_be_bytes());
        end - start - 8 + self.encode_text(start, end)
    }

    /// 🩹 Rewrites the tiles `rect` touches from `pixels` and returns how many bytes were checksummed or base64-encoded.
    pub fn update(&mut self, pixels: &[u8], rect: PaintRect) -> usize {
        let (side, tile) = (self.side, self.tile);
        let (left, top) = (rect.x, rect.y);
        let (right, bottom) = ((left + rect.width).min(side), (top + rect.height).min(side));
        if left >= right || top >= bottom {
            return 0;
        }
        let row_bytes = 1 + side * 4;
        let stride = side.div_ceil(tile) * CHUNK_OVERHEAD + row_bytes;
        let raw_length = (side * row_bytes) as i64;
        let mut work = 0;
        for y in top..bottom {
            for index in left / tile..=(right - 1) / tile {
                let x = index * tile;
                let width = tile.min(side - x);
                let filter = usize::from(index == 0);
                let start = self.first + y * stride + index * (CHUNK_OVERHEAD + tile * 4) + usize::from(index != 0);
                let payload = start + 13 + filter;
                let raw = y * row_bytes + 1 + x * 4;
                let (mut plain, mut weighted) = (0_i64, 0_i64);
                for (offset, &byte) in pixels[(y * side + x) * 4..(y * side + x + width) * 4].iter().enumerate() {
                    let delta = i64::from(byte) - i64::from(self.png[payload + offset]);
                    plain += delta;
                    weighted += delta * (raw_length - (raw + offset) as i64);
                    self.png[payload + offset] = byte;
                }
                self.adler = ((self.adler.0 + plain).rem_euclid(ADLER_MODULUS), (self.adler.1 + weighted).rem_euclid(ADLER_MODULUS));
                work += self.seal(start, payload + width * 4 + 4);
            }
        }
        let end = self.png.len() - 12;
        let start = end - 16;
        let adler = (self.adler.1 as u32) << 16 | self.adler.0 as u32;
        self.png[start + 8..start + 12].copy_from_slice(&adler.to_be_bytes());
        work + self.seal(start, end)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
