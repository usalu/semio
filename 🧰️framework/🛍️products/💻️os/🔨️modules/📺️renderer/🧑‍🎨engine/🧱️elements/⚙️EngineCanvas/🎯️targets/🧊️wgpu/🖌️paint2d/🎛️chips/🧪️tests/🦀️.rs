//! 🧪️ Which controls each tool state offers, where they sit and how Tab walks them.

use super::*;

#[test]
fn the_state_decides_the_offered_controls() {
    use TransformChip::{Apply, Cancel, FlipHorizontal, FlipVertical};
    let chips = |flip, confirm| transform_chips(TransformChipState { flip, confirm, tab_passes: false });
    assert_eq!(chips(true, false), [FlipHorizontal, FlipVertical]);
    assert_eq!(chips(true, true), [FlipHorizontal, FlipVertical, Apply, Cancel]);
    assert_eq!(chips(false, true), [Apply, Cancel]);
    assert!(chips(false, false).is_empty());
}

#[test]
fn the_row_ends_one_gap_inside_the_bottom_right_corner() {
    let rects = transform_chip_layout(&[40.0, 60.0], Rect { x: 10.0, y: 20.0, w: 300.0, h: 200.0 }, 24.0, 8.0);
    assert_eq!((rects[0].x, rects[0].y, rects[1].x, rects[1].x + rects[1].w, rects[1].y + rects[1].h), (194.0, 188.0, 242.0, 302.0, 212.0));
}

#[test]
fn tab_walks_the_row_and_leaves_at_either_end() {
    assert_eq!(transform_chip_step(None, 2, false), Some(0));
    assert_eq!(transform_chip_step(None, 2, true), Some(1));
    assert_eq!(transform_chip_step(Some(1), 2, false), None);
    assert_eq!(transform_chip_step(Some(0), 2, true), None);
    assert_eq!(transform_chip_step(None, 0, false), None);
}
