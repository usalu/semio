//! 🧵️ A stroke path as text pages, for a host whose action holds too few values for one number per coordinate. Points are
//! sixteenths of a pixel; each coordinate is the difference to the point before (the first to the origin) as a base64
//! variable-length quantity, the encoding source maps use: five bits a digit, least significant first, the sign in the
//! lowest bit. Pages are one string cut anywhere.
//! @see https://tc39.es/ecma426/#sec-mappings
use crate::schema::{AdjustError, MAXIMUM_STROKE_POINTS};

/// ✉️ The bytes one page holds.
pub const PATH_PAGE_BYTES: usize = 4_096;
const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// 📏️ The bytes one coordinate difference takes.
pub fn path_value_bytes(value: i32) -> usize {
    let mut rest = (u64::from(value.unsigned_abs()) << 1) >> 5;
    let mut bytes = 1;
    while rest > 0 {
        rest >>= 5;
        bytes += 1;
    }
    bytes
}

/// 📤️ `points` as pages of at most [`PATH_PAGE_BYTES`].
pub fn encode_path(points: &[[i32; 2]]) -> Vec<String> {
    let mut text = String::new();
    let mut last = [0_i32; 2];
    for point in points {
        for axis in 0..2 {
            let difference = i64::from(point[axis]) - i64::from(last[axis]);
            let mut rest = (difference.unsigned_abs() << 1) | u64::from(difference < 0);
            loop {
                let digit = (rest & 31) as usize;
                rest >>= 5;
                text.push(char::from(DIGITS[digit | if rest > 0 { 32 } else { 0 }]));
                if rest == 0 {
                    break;
                }
            }
        }
        last = *point;
    }
    text.as_bytes().chunks(PATH_PAGE_BYTES).map(|page| page.iter().map(|&byte| char::from(byte)).collect()).collect()
}

/// 📥️ The points of `pages`, refusing anything that is not a whole number of points within a stroke's limit.
pub fn decode_path<'a>(pages: impl IntoIterator<Item = &'a str>) -> Result<Vec<[i32; 2]>, AdjustError> {
    const BROKEN: AdjustError = AdjustError::Parameter("Stroke path pages are broken");
    let mut points = Vec::new();
    let (mut last, mut point, mut axis, mut rest, mut shift) = ([0_i64; 2], [0_i32; 2], 0, 0_u64, 0);
    for byte in pages.into_iter().flat_map(str::bytes) {
        let digit = DIGITS.iter().position(|&known| known == byte).ok_or(BROKEN)? as u64;
        if shift > 30 {
            return Err(BROKEN);
        }
        rest |= (digit & 31) << shift;
        if digit & 32 != 0 {
            shift += 5;
            continue;
        }
        let difference = if rest & 1 == 1 { -((rest >> 1) as i64) } else { (rest >> 1) as i64 };
        last[axis] += difference;
        point[axis] = i32::try_from(last[axis]).map_err(|_| BROKEN)?;
        (rest, shift, axis) = (0, 0, 1 - axis);
        if axis == 0 {
            if points.len() >= MAXIMUM_STROKE_POINTS {
                return Err(AdjustError::Parameter("A stroke takes 1 to 8192 points"));
            }
            points.push(point);
        }
    }
    if axis != 0 || shift != 0 {
        return Err(BROKEN);
    }
    Ok(points)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
