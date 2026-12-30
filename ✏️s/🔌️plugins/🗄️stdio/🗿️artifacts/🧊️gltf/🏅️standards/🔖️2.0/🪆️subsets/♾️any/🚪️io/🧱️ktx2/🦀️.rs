//! 🧱️ Reader of 2D KTX2 textures as `KHR_texture_basisu` stores them: ETC1S with BasisLZ and UASTC LDR 4x4, plain or
//! Zstandard supercompressed, decoded one mip level at a time to RGBA8. Every offset, length and index taken from the
//! file is checked and the output is bounded before anything is reserved.
//!
//! The tables and decoding steps are derived from the Basis Universal transcoder of Binomial LLC (Apache-2.0) and were changed; see `NOTICE.txt`.
//!
//! @see https://registry.khronos.org/KTX/specs/2.0/ktxspec.v2.html
//! @see https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Khronos/KHR_texture_basisu
//! @see https://github.com/BinomialLLC/basis_universal/wiki/UASTC-LDR-4x4-Texture-Specification

#[path = "🗜️zstd/🦀️.rs"]
pub mod zstd;

#[path = "🅰️etc1s/🦀️.rs"]
mod etc1s;

#[path = "🔷️uastc/🦀️.rs"]
mod uastc;

/// 🚧️ Why a texture was not decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ktx2Refusal {
    /// 🪧️ The bytes do not start like a KTX2 file.
    NotKtx2,
    /// 🌌️ A feature of the format this reader does not decode.
    Unsupported(&'static str),
    /// 💔️ The file contradicts itself or ends early.
    Malformed(&'static str),
    /// 🐘️ The level is larger than the limit allows.
    TooLarge,
}

impl std::fmt::Display for Ktx2Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotKtx2 => formatter.write_str("ktx2: not a KTX2 file"),
            Self::Unsupported(what) => write!(formatter, "ktx2: unsupported {what}"),
            Self::Malformed(what) => write!(formatter, "ktx2: malformed file ({what})"),
            Self::TooLarge => formatter.write_str("ktx2: the texture is larger than allowed"),
        }
    }
}

impl std::error::Error for Ktx2Refusal {}

/// 🧬️ The block coding of the texel data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ktx2Coding {
    Etc1s,
    Uastc,
}

/// 🏷️ What the header and data format descriptor say about a texture, read without decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ktx2Info {
    pub width: u32,
    pub height: u32,
    pub levels: u32,
    pub coding: Ktx2Coding,
    supercompression: u32,
    second_slice: bool,
    red_green: bool,
}

impl Ktx2Info {
    /// 📐️ Width and height of `level`.
    pub fn size(&self, level: u32) -> (u32, u32) {
        ((self.width >> level.min(31)).max(1), (self.height >> level.min(31)).max(1))
    }

    /// 🔎️ The largest level whose longest side is at most `side`, else the smallest level stored.
    pub fn level_within(&self, side: u32) -> u32 {
        (0..self.levels).find(|level| { let (width, height) = self.size(*level); width.max(height) <= side }).unwrap_or(self.levels - 1)
    }
}

/// 🖼️ One decoded level: straight-alpha RGBA8 rows from the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ktx2Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

const IDENTIFIER: &[u8; 12] = b"\xabKTX 20\xbb\r\n\x1a\n";
const HEADER: usize = 80;
const LARGEST_SIDE: u32 = 16384;

pub(crate) fn slice(bytes: &[u8], at: u64, length: u64) -> Result<&[u8], Ktx2Refusal> {
    let start = usize::try_from(at).ok();
    let end = start.and_then(|start| start.checked_add(usize::try_from(length).ok()?));
    start.zip(end).and_then(|(start, end)| bytes.get(start..end)).ok_or(Ktx2Refusal::Malformed("range outside the file"))
}

pub(crate) fn u32_at(bytes: &[u8], at: usize) -> Result<u32, Ktx2Refusal> {
    bytes.get(at..at + 4).map(|four| u32::from_le_bytes([four[0], four[1], four[2], four[3]])).ok_or(Ktx2Refusal::Malformed("short read"))
}

pub(crate) fn u64_at(bytes: &[u8], at: usize) -> Result<u64, Ktx2Refusal> {
    Ok(u64::from(u32_at(bytes, at)?) | u64::from(u32_at(bytes, at + 4)?) << 32)
}

/// 🏷️ Reads and checks the header, level index and data format descriptor.
pub fn info(bytes: &[u8]) -> Result<Ktx2Info, Ktx2Refusal> {
    if !bytes.starts_with(IDENTIFIER) {
        return Err(Ktx2Refusal::NotKtx2);
    }
    let header = |index: usize| u32_at(bytes, 12 + index * 4);
    let (format, type_size, width, height, depth, layers, faces, levels, supercompression) = (header(0)?, header(1)?, header(2)?, header(3)?, header(4)?, header(5)?, header(6)?, header(7)?, header(8)?);
    if width == 0 || height == 0 || type_size != 1 {
        return Err(Ktx2Refusal::Malformed("header"));
    }
    if depth != 0 || layers != 0 || faces != 1 {
        return Err(Ktx2Refusal::Unsupported("texture that is not two-dimensional"));
    }
    if format != 0 {
        return Err(Ktx2Refusal::Unsupported("Vulkan format"));
    }
    if width > LARGEST_SIDE || height > LARGEST_SIDE {
        return Err(Ktx2Refusal::TooLarge);
    }
    if levels == 0 || levels > 32 - width.max(height).leading_zeros() {
        return Err(Ktx2Refusal::Malformed("level count"));
    }
    let (descriptor_at, descriptor_length) = (header(9)?, header(10)?);
    let descriptor = slice(bytes, u64::from(descriptor_at), u64::from(descriptor_length))?;
    if !matches!(descriptor.len(), 44 | 60) || u32_at(descriptor, 0)? as usize != descriptor.len() {
        return Err(Ktx2Refusal::Unsupported("data format descriptor"));
    }
    let channel = |sample: usize| Ok::<u32, Ktx2Refusal>((u32_at(descriptor, 28 + sample * 16)? >> 24) & 15);
    let (coding, second_slice, red_green) = match u32_at(descriptor, 12)? & 255 {
        163 => {
            let second = descriptor.len() == 60;
            (Ktx2Coding::Etc1s, second, second && channel(1)? == 4)
        }
        166 => (Ktx2Coding::Uastc, false, channel(0)? == 5),
        _ => return Err(Ktx2Refusal::Unsupported("color model")),
    };
    match (coding, supercompression) {
        (Ktx2Coding::Etc1s, 1) | (Ktx2Coding::Uastc, 0 | 2) => {}
        _ => return Err(Ktx2Refusal::Unsupported("supercompression")),
    }
    slice(bytes, HEADER as u64, u64::from(levels) * 24)?;
    Ok(Ktx2Info { width, height, levels, coding, supercompression, second_slice, red_green })
}

/// 🖼️ Decodes `level` to RGBA8 of at most `limit` bytes; two-channel textures come out as red and green.
pub fn decode_level(bytes: &[u8], level: u32, limit: usize) -> Result<Ktx2Image, Ktx2Refusal> {
    let info = info(bytes)?;
    if level >= info.levels {
        return Err(Ktx2Refusal::Malformed("no such level"));
    }
    let (width, height) = info.size(level);
    let length = (width as usize).checked_mul(height as usize).and_then(|texels| texels.checked_mul(4)).filter(|length| *length <= limit).ok_or(Ktx2Refusal::TooLarge)?;
    let entry = HEADER + level as usize * 24;
    let data = slice(bytes, u64_at(bytes, entry)?, u64_at(bytes, entry + 8)?)?;
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(length).map_err(|_| Ktx2Refusal::TooLarge)?;
    pixels.resize(length, 255);
    match info.coding {
        Ktx2Coding::Etc1s => {
            let global = slice(bytes, u64_at(bytes, 64)?, u64_at(bytes, 72)?)?;
            etc1s::decode(global, data, level as usize, info.levels as usize, info.second_slice, width, height, &mut pixels)?;
        }
        Ktx2Coding::Uastc => {
            let blocks = (width as usize).div_ceil(4) * (height as usize).div_ceil(4) * 16;
            if info.supercompression == 2 {
                if u64_at(bytes, entry + 16)? != blocks as u64 {
                    return Err(Ktx2Refusal::Malformed("uncompressed level length"));
                }
                let plain = zstd::decompress(data, blocks).map_err(|_| Ktx2Refusal::Malformed("Zstandard data"))?;
                uastc::decode(&plain, width, height, &mut pixels)?;
            } else {
                uastc::decode(data, width, height, &mut pixels)?;
            }
        }
    }
    if info.red_green {
        pixels.as_chunks_mut::<4>().0.iter_mut().for_each(|texel| *texel = [texel[0], texel[3], 0, 255]);
    }
    Ok(Ktx2Image { width, height, pixels })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
