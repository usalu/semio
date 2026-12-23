//! 🗜️ Exporting one drawing at several scales in one step: the typed scale set, the file names and the pixel sizes; twin of `🟦️.ts`.

pub const EXPORT_SCALE_CAPACITY: usize = 8;
pub const EXPORT_SCALE_LIMIT: f64 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScaleRefusal {
    Empty,
    Syntax,
    Range,
    TooMany,
}

fn decimal(word: &str) -> Option<f64> {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let well_formed = match word.split_once('.') {
        Some((whole, fraction)) => (whole.is_empty() || digits(whole)) && digits(fraction),
        None => digits(word),
    };
    word.parse().ok().filter(|_| well_formed)
}

/// 🔢️ Reads `1, 2x 0.5`: scales above 0 and up to the limit, each once, ascending.
pub fn parse_scales(text: &str) -> Result<Vec<f64>, ScaleRefusal> {
    let words: Vec<&str> = text.split(|character: char| character.is_whitespace() || character == ',' || character == ';').filter(|word| !word.is_empty()).collect();
    if words.is_empty() {
        return Err(ScaleRefusal::Empty);
    }
    let mut scales: Vec<f64> = Vec::new();
    for word in words {
        let scale = decimal(word.strip_suffix(['x', 'X']).unwrap_or(word)).ok_or(ScaleRefusal::Syntax)?;
        if !(scale > 0.0 && scale <= EXPORT_SCALE_LIMIT) {
            return Err(ScaleRefusal::Range);
        }
        if !scales.contains(&scale) {
            scales.push(scale);
        }
    }
    if scales.len() > EXPORT_SCALE_CAPACITY {
        return Err(ScaleRefusal::TooMany);
    }
    scales.sort_by(f64::total_cmp);
    Ok(scales)
}

/// 🏷️ `stem.png` for the authored size, else `stem@2x.png`.
pub fn scaled_file_name(stem: &str, scale: f64, extension: &str) -> String {
    if scale == 1.0 { format!("{stem}.{extension}") } else { format!("{stem}@{scale}x.{extension}") }
}

/// 📐️ The pixel size at `scale`, never below one pixel; `None` above `maximum_pixels`.
pub fn scaled_pixel_size(width: f64, height: f64, scale: f64, maximum_pixels: u64) -> Option<[u64; 2]> {
    let side = |length: f64| (length * scale - 1e-9).ceil().max(1.0) as u64;
    let size = [side(width), side(height)];
    (size[0].saturating_mul(size[1]) <= maximum_pixels).then_some(size)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
