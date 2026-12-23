//! 🧭️ The tiles a set of pixel rectangles touches: the work list of a tile-wise pixel operation.

use semio_framework_pixels_tiles::{Rect, TILE_SIDE};
use std::collections::BTreeSet;

/// 🔲️ Every tile of a `width × height` image that shares a pixel with one of `rects`, once each, row major and clipped to
/// the image. Its length is the total of the operation's progress; stopping between two tiles cancels it.
pub fn tiles(rects: impl IntoIterator<Item = Rect>, width: u32, height: u32) -> Vec<Rect> {
    let mut found = BTreeSet::new();
    for rect in rects {
        let (right, bottom) = (rect.x.saturating_add(rect.width).min(width), rect.y.saturating_add(rect.height).min(height));
        if rect.x >= right || rect.y >= bottom {
            continue;
        }
        for row in rect.y / TILE_SIDE..bottom.div_ceil(TILE_SIDE) {
            for column in rect.x / TILE_SIDE..right.div_ceil(TILE_SIDE) {
                found.insert((row, column));
            }
        }
    }
    found.into_iter().map(|(row, column)| Rect { x: column * TILE_SIDE, y: row * TILE_SIDE, width: TILE_SIDE.min(width - column * TILE_SIDE), height: TILE_SIDE.min(height - row * TILE_SIDE) }).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
