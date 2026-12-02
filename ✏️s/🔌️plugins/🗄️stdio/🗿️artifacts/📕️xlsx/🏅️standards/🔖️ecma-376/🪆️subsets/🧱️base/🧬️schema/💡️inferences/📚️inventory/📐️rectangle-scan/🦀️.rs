//! 📐️ Budgeted overlap scanning of independently enumerated worksheet rectangles.

/// 📐️ Inclusive one-based row and zero-based column bounds.
pub type Rectangle = (u32, u32, u32, u32);

/// 📍️ Tests whether the closed worksheet rectangles share at least one cell.
pub fn rectangle_intersects(left: Rectangle, right: Rectangle) -> bool {
    left.0 <= right.2 && right.0 <= left.2 && left.1 <= right.3 && right.1 <= left.3
}
