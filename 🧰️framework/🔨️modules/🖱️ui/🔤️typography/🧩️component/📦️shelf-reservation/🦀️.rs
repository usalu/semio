//! 📦️ A checked, mutation-free reservation in one glyph atlas shelf.

/// 🚫️ Why a glyph could not be admitted to its atlas page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphAdmissionRefusal { InvalidSize, Overflow, Full, InvalidBitmap, Allocation }

/// 📏️ The current page and shelf, before a glyph is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shelf { pub width: u32, pub height: u32, pub x: u32, pub y: u32, pub row_height: u32 }

/// 📍️ An approved position and its successor shelf; committing remains the caller's responsibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reservation { pub x: u32, pub y: u32, pub next: Shelf }

/// 🧮️ Checks all page and bitmap arithmetic before returning a position.
pub fn reserve(shelf: Shelf, width: u32, height: u32, channels: usize, bitmap_len: usize, page_len: usize) -> Result<Reservation, GlyphAdmissionRefusal> {
    use GlyphAdmissionRefusal::{Full, InvalidBitmap, Overflow};
    if channels != 1 && channels != 4 { return Err(InvalidBitmap); }
    let pixels = (width as usize).checked_mul(height as usize).and_then(|n| n.checked_mul(channels)).ok_or(Overflow)?;
    if pixels != bitmap_len { return Err(InvalidBitmap); }
    if pixels == 0 { return Ok(Reservation { x: 0, y: 0, next: shelf }); }
    let capacity = (shelf.width as usize).checked_mul(shelf.height as usize).and_then(|n| n.checked_mul(channels)).ok_or(Overflow)?;
    if capacity > page_len { return Err(InvalidBitmap); }
    let edge = shelf.x.checked_add(width).and_then(|n| n.checked_add(2)).ok_or(Overflow)?;
    let (x, y, row) = if edge >= shelf.width {
        (1, shelf.y.checked_add(shelf.row_height).and_then(|n| n.checked_add(2)).ok_or(Overflow)?, 0)
    } else { (shelf.x, shelf.y, shelf.row_height) };
    if x.checked_add(width).ok_or(Overflow)? > shelf.width || y.checked_add(height).ok_or(Overflow)? > shelf.height { return Err(Full); }
    let next = Shelf { x: x.checked_add(width).and_then(|n| n.checked_add(2)).ok_or(Overflow)?, y, row_height: row.max(height), ..shelf };
    Ok(Reservation { x, y, next })
}
