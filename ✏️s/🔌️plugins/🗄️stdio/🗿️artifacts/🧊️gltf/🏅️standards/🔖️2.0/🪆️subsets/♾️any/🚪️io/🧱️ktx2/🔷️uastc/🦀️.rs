//! 🔷️ UASTC LDR 4x4: every 128-bit block unpacked to its ASTC endpoints and weights and interpolated to RGBA8.
//!
//! @see https://github.com/BinomialLLC/basis_universal/wiki/UASTC-LDR-4x4-Texture-Specification
//! @see https://registry.khronos.org/OpenGL/extensions/KHR/KHR_texture_compression_astc_hdr.txt

use super::Ktx2Refusal;

/// 🔖️ Code bits and length that start a block of each mode.
const MODE_CODES: [(u8, u32); 19] = [(0x1, 4), (0x35, 6), (0x1d, 5), (0x3, 5), (0x13, 5), (0xb, 5), (0x1b, 5), (0x7, 5), (0x17, 5), (0xf, 5), (0x2, 3), (0x0, 2), (0x6, 3), (0x1f, 5), (0xd, 5), (0x5, 7), (0x15, 6), (0x25, 6), (0x9, 4)];
const SOLID: usize = 8;
const WEIGHT_BITS: [u32; 19] = [4, 2, 3, 2, 2, 3, 2, 2, 0, 2, 4, 2, 3, 1, 2, 4, 2, 2, 5];
const ENDPOINT_RANGES: [usize; 19] = [19, 20, 8, 7, 12, 20, 18, 12, 0, 8, 13, 13, 19, 20, 20, 20, 20, 20, 11];
const SUBSETS: [usize; 19] = [1, 1, 2, 3, 2, 1, 1, 2, 0, 2, 1, 1, 1, 1, 1, 1, 2, 1, 1];
const DUAL: [bool; 19] = [false, false, false, false, false, false, true, false, false, false, false, true, false, true, false, false, false, true, false];
const COMPONENTS: [usize; 19] = [3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 2, 2, 2, 3];
const HINT_BITS: [u32; 19] = [15, 15, 15, 15, 15, 15, 15, 15, 0, 23, 17, 17, 17, 23, 23, 23, 23, 23, 15];

/// 🧮️ Bits, trits and quints of the integer sequence ranges.
const RANGES: [(u32, u32, u32); 21] = [(1, 0, 0), (0, 1, 0), (2, 0, 0), (0, 0, 1), (1, 1, 0), (3, 0, 0), (1, 0, 1), (2, 1, 0), (4, 0, 0), (2, 0, 1), (3, 1, 0), (5, 0, 0), (3, 0, 1), (4, 1, 0), (6, 0, 0), (4, 0, 1), (5, 1, 0), (7, 0, 0), (5, 0, 1), (6, 1, 0), (8, 0, 0)];

const PATTERNS2: [u16; 30] = [0xcccc, 0x8888, 0x1111, 0xecc8, 0x377f, 0xfeec, 0x0137, 0x137f, 0xc800, 0x0013, 0xfe80, 0x17ff, 0x0017, 0x00ff, 0xfff0, 0x0fff, 0xff71, 0x8eff, 0x08ce, 0x008c, 0x7310, 0xceff, 0x7331, 0x088c, 0xceef, 0x6666, 0xf00f, 0x5555, 0x0f0f, 0x36c9];
const PATTERNS2_OF_THREE: [u16; 19] = [0x00f0, 0x4444, 0x0133, 0xcc80, 0xf0ff, 0x2222, 0xffc8, 0xccce, 0x3c03, 0x00ee, 0x7700, 0x3003, 0x00ce, 0xff80, 0x6fff, 0x1333, 0x11ff, 0x136c, 0x00ef];
const PATTERNS3: [[u8; 16]; 11] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 2, 1, 1, 2, 2],
    [1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 2, 2, 2, 2],
    [1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2],
    [1, 1, 1, 1, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 1, 2, 0, 1, 1, 2, 0, 1, 1, 2, 0, 1, 1, 2, 0],
    [0, 1, 1, 2, 0, 1, 1, 2, 0, 1, 1, 2, 0, 1, 1, 2],
    [0, 2, 1, 1, 0, 2, 1, 1, 0, 2, 1, 1, 0, 2, 1, 1],
    [2, 0, 0, 0, 2, 0, 0, 0, 2, 1, 1, 1, 2, 1, 1, 1],
    [2, 0, 1, 2, 2, 0, 1, 2, 2, 0, 1, 2, 2, 0, 1, 2],
    [1, 1, 1, 1, 0, 0, 0, 0, 2, 2, 2, 2, 1, 1, 1, 1],
    [0, 0, 2, 2, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 2, 2],
];

/// ⚖️ The interpolation weights of 1 to 5 weight bits.
const WEIGHTS: [&[u32]; 6] = [&[], &[0, 64], &[0, 21, 43, 64], &[0, 9, 18, 27, 37, 46, 55, 64], &[0, 4, 8, 12, 17, 21, 25, 29, 35, 39, 43, 47, 52, 56, 60, 64], &[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 34, 36, 38, 40, 42, 44, 46, 48, 50, 52, 54, 56, 58, 60, 62, 64]];

struct Bits {
    block: u128,
    at: u32,
}

impl Bits {
    fn take(&mut self, count: u32) -> u32 {
        let value = self.block.checked_shr(self.at).unwrap_or(0) as u32 & ((1 << count) - 1);
        self.at += count;
        value
    }
}

/// 🎚️ One endpoint value of `range` widened to eight bits.
fn unquantized(packed: u32, range: usize) -> u32 {
    let (bits, trits, quints) = RANGES[range];
    if trits == 0 && quints == 0 {
        let mut value = 0;
        let mut left = 8;
        while left > 0 {
            let count = bits.min(left);
            value |= (packed >> (bits - count)) << (left - count);
            left -= count;
        }
        return value;
    }
    let low = packed & ((1 << bits) - 1);
    let digit = packed >> bits;
    let (pattern, factor): (&[u8; 9], u32) = match range {
        4 => (b"000000000", 204),
        6 => (b"000000000", 113),
        7 => (b"b000b0bb0", 93),
        9 => (b"b0000bb00", 54),
        10 => (b"cb000cbcb", 44),
        12 => (b"cb0000cbc", 26),
        13 => (b"dcb000dcb", 22),
        15 => (b"dcb0000dc", 13),
        16 => (b"edcb000ed", 11),
        18 => (b"edcb0000e", 6),
        _ => (b"fedcb000f", 5),
    };
    let a = if low & 1 != 0 { 511 } else { 0 };
    let b = pattern.iter().fold(0, |value, letter| (value << 1) | if *letter == b'0' { 0 } else { (low >> (letter - b'a')) & 1 });
    let value = (digit * factor + b) ^ a;
    (a & 0x80) | (value >> 2)
}

fn interpolate(low: u32, high: u32, weight: u32) -> u8 {
    ((((low * 257) * (64 - weight) + (high * 257) * weight + 32) >> 6) >> 8) as u8
}

/// 🧱️ The sixteen texels of one block, row by row.
fn unpack(block: [u8; 16]) -> Result<[[u8; 4]; 16], Ktx2Refusal> {
    let block = u128::from_le_bytes(block);
    let mode = MODE_CODES.iter().position(|(code, length)| block as u8 & ((1u16 << length) - 1) as u8 == *code).ok_or(Ktx2Refusal::Malformed("UASTC mode"))?;
    let mut bits = Bits { block, at: MODE_CODES[mode].1 };
    if mode == SOLID {
        let color: [u8; 4] = std::array::from_fn(|_| bits.take(8) as u8);
        return Ok([color; 16]);
    }
    bits.at += HINT_BITS[mode];
    let (subsets, components, dual) = (SUBSETS[mode], COMPONENTS[mode], DUAL[mode]);
    let pattern = match subsets {
        2 => bits.take(5) as usize,
        3 => bits.take(4) as usize,
        _ => 0,
    };
    let limit = match (subsets, mode) {
        (2, 7) => PATTERNS2_OF_THREE.len(),
        (2, _) => PATTERNS2.len(),
        (3, _) => PATTERNS3.len(),
        _ => 1,
    };
    if pattern >= limit {
        return Err(Ktx2Refusal::Malformed("UASTC partition"));
    }
    let part: [usize; 16] = std::array::from_fn(|texel| match (subsets, mode) {
        (2, 7) => usize::from((PATTERNS2_OF_THREE[pattern] >> texel) & 1),
        (2, _) => usize::from((PATTERNS2[pattern] >> texel) & 1),
        (3, _) => usize::from(PATTERNS3[pattern][texel]),
        _ => 0,
    });
    let selector = match mode {
        6 | 11 | 13 => bits.take(2) as usize,
        17 => 3,
        _ => 4,
    };
    let count = components * 2 * subsets;
    let range = ENDPOINT_RANGES[mode];
    let (low_bits, trits, quints) = RANGES[range];
    let (group, base) = if trits > 0 { (5, 3) } else if quints > 0 { (3, 5) } else { (1, 1) };
    let mut digits = [0u32; 8];
    if base > 1 {
        let groups = count.div_ceil(group);
        for (index, digit) in digits.iter_mut().enumerate().take(groups) {
            let held = if index + 1 == groups { count - index * group } else { group };
            let width = match (trits > 0, held) {
                (true, 1) => 2,
                (true, 2) => 4,
                (true, 3) => 5,
                (true, 4) => 7,
                (true, _) => 8,
                (false, 1) => 3,
                (false, 2) => 5,
                (false, _) => 7,
            };
            *digit = bits.take(width);
        }
    }
    let mut values = [0u32; 18];
    for (index, value) in values.iter_mut().enumerate().take(count) {
        let mut packed = bits.take(low_bits);
        if base > 1 {
            packed |= (digits[index / group] % base) << low_bits;
            digits[index / group] /= base;
        }
        *value = unquantized(packed, range);
    }
    let mut ends = [[[255u32; 4]; 2]; 3];
    for (subset, end) in ends.iter_mut().enumerate().take(subsets) {
        let own = &values[subset * components * 2..];
        for side in 0..2 {
            end[side] = match components {
                2 => [own[side], own[side], own[side], own[2 + side]],
                3 => [own[side], own[2 + side], own[4 + side], 255],
                _ => [own[side], own[2 + side], own[4 + side], own[6 + side]],
            };
        }
    }
    let width = WEIGHT_BITS[mode];
    let mut anchors = [false; 16];
    for subset in 0..subsets {
        if let Some(first) = part.iter().position(|owner| *owner == subset) {
            anchors[first] = true;
        }
    }
    let planes = 1 + usize::from(dual);
    let mut weights = [[0u32; 2]; 16];
    for (texel, pair) in weights.iter_mut().enumerate() {
        for weight in pair.iter_mut().take(planes) {
            *weight = WEIGHTS[width as usize][bits.take(width - u32::from(anchors[texel])) as usize];
        }
    }
    Ok(std::array::from_fn(|texel| {
        let [low, high] = ends[part[texel]];
        std::array::from_fn(|channel| interpolate(low[channel], high[channel], weights[texel][usize::from(dual && channel == selector)]))
    }))
}

/// 🖼️ Fills `pixels` with the level of `width` by `height` from its blocks.
pub(super) fn decode(data: &[u8], width: u32, height: u32, pixels: &mut [u8]) -> Result<(), Ktx2Refusal> {
    let (width, height) = (width as usize, height as usize);
    let (columns, rows) = (width.div_ceil(4), height.div_ceil(4));
    if data.len() != columns * rows * 16 {
        return Err(Ktx2Refusal::Malformed("UASTC level length"));
    }
    for (index, block) in data.as_chunks::<16>().0.iter().enumerate() {
        let (column, row) = (index % columns, index / columns);
        let texels = unpack(*block)?;
        for y in 0..(height - row * 4).min(4) {
            let at = ((row * 4 + y) * width + column * 4) * 4;
            for x in 0..(width - column * 4).min(4) {
                pixels[at + x * 4..at + x * 4 + 4].copy_from_slice(&texels[y * 4 + x]);
            }
        }
    }
    Ok(())
}
