//! 🎞️ Painting a canvas in horizontal bands: which rows a band holds and which rows of a shape it needs, so that shapes and
//! effects keep their unbanded geometry and only the rows outside the band are left out. Twin of `🟦️.ts`.

/// 📐️ One tile row of the banded compositor, and a multiple of the JPEG unit height.
pub const BAND_ROWS: u32 = 256;

/// 📦️ The canvas rows `top .. top + rows`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Band {
    pub top: u32,
    pub rows: u32,
}

pub fn band_count(height: u32) -> u32 {
    height.div_ceil(BAND_ROWS)
}

pub fn band(height: u32, index: u32) -> Option<Band> {
    (index < band_count(height)).then(|| {
        let top = index * BAND_ROWS;
        Band { top, rows: BAND_ROWS.min(height - top) }
    })
}

/// ✂️ The rows of a shape covering the canvas rows `top .. bottom` (which may leave the canvas) that a band needs when up to
/// `margin` rows around it reach into the band: the first one counted from `top`, and how many. The shape keeps its own
/// origin, so its pixels are those of an unbanded paint.
pub fn shape_rows(top: i64, bottom: i64, band: Band, margin: u32) -> Option<(u32, u32)> {
    let low = top.max(i64::from(band.top) - i64::from(margin));
    let high = bottom.min(i64::from(band.top) + i64::from(band.rows) + i64::from(margin));
    (high > low).then(|| ((low - top) as u32, (high - low) as u32))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
