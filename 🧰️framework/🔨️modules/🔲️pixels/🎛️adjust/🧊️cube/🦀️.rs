//! 🧊️ Three-dimensional colour lookup tables in the [Cube LUT format](https://resolve.cafe/developers/luts/), read into
//! 8-bit entries with red running fastest, and applied by tetrahedral interpolation in exact integers. Twin of `🟦️.ts`.
//!
//! Cost per pixel: 3 multiplications and divisions to find the cell, 3 comparisons to pick the tetrahedron, then 12
//! multiplications, 9 additions and 3 divisions.

use crate::schema::AdjustError;

/// 📏️ The largest number of entries along one axis of a table.
pub const MAXIMUM_CUBE_SIZE: usize = 65;

/// 🎲️ A table of `size³` colours.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cube {
    pub size: u32,
    pub table: Vec<[u8; 3]>,
}

/// 📖️ Reads a `.cube` text: `LUT_3D_SIZE`, an optional `TITLE` and unit domain, then `size³` rows of three numbers.
/// One-dimensional tables and other domains are refused.
pub fn parse_cube(text: &str) -> Result<Cube, AdjustError> {
    let fault = AdjustError::Parameter;
    let mut size = 0_usize;
    let mut table = Vec::new();
    for line in text.strip_prefix('\u{feff}').unwrap_or(text).lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("TITLE") {
            continue;
        }
        let mut words = line.split_whitespace();
        let first = words.next().unwrap_or("");
        if first == "LUT_3D_SIZE" {
            if size != 0 {
                return Err(fault("The cube states its size twice"));
            }
            size = words.next().and_then(|word| word.parse().ok()).filter(|size| (2..=MAXIMUM_CUBE_SIZE).contains(size)).ok_or(fault("The cube size must be 2 to 65"))?;
            table.reserve_exact(size * size * size);
            continue;
        }
        if first == "DOMAIN_MIN" || first == "DOMAIN_MAX" {
            let unit = if first == "DOMAIN_MIN" { 0.0 } else { 1.0 };
            if words.clone().count() != 3 || words.any(|word| word.parse::<f64>() != Ok(unit)) {
                return Err(fault("Only the unit domain is supported"));
            }
            continue;
        }
        if first == "LUT_3D_INPUT_RANGE" {
            if words.clone().count() != 2 || !words.map(str::parse::<f64>).eq([Ok(0.0), Ok(1.0)]) {
                return Err(fault("Only the unit domain is supported"));
            }
            continue;
        }
        let mut entry = [0; 3];
        let mut values = std::iter::once(first).chain(words);
        for channel in &mut entry {
            let value: f64 = values.next().and_then(|word| word.parse().ok()).filter(|value: &f64| value.is_finite()).ok_or(fault("A cube row holds three numbers"))?;
            *channel = (value.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        if values.next().is_some() || table.len() >= size * size * size {
            return Err(fault("The cube has too many values"));
        }
        table.push(entry);
    }
    if size == 0 || table.len() != size * size * size {
        return Err(fault("The cube is incomplete"));
    }
    Ok(Cube { size: size as u32, table })
}

/// 🔺️ The colour `table` of side `size` gives `color`, weighted over the four corners of its tetrahedron.
pub fn lookup(size: u32, table: &[[u8; 3]], color: [u8; 3]) -> [u8; 3] {
    let size = size as usize;
    let steps = [1, size, size * size];
    let mut base = 0;
    let mut fraction = [(0_u32, 0_usize); 3];
    for axis in 0..3 {
        let position = usize::from(color[axis]) * (size - 1);
        let cell = (position / 255).min(size - 2);
        base += cell * steps[axis];
        fraction[axis] = ((position - cell * 255) as u32, steps[axis]);
    }
    fraction.sort_by(|left, right| right.0.cmp(&left.0));
    let [(high, first), (middle, second), (low, third)] = fraction;
    let corners = [table[base], table[base + first], table[base + first + second], table[base + first + second + third]];
    let weights = [255 - high, high - middle, middle - low, low];
    std::array::from_fn(|c| ((corners.iter().zip(weights).map(|(corner, weight)| u32::from(corner[c]) * weight).sum::<u32>() + 127) / 255) as u8)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
