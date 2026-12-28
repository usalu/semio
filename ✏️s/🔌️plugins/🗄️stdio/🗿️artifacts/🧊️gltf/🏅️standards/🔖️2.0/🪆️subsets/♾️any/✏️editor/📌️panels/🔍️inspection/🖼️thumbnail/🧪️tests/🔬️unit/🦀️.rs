//! 🧪️ A large PNG shrinks to a thumbnail that still decodes; a flat colour stays that colour.

use super::*;

#[test]
fn a_large_picture_is_box_filtered_to_the_thumbnail_side() {
    let pixels: Vec<u8> = std::iter::repeat_n([10_u8, 20, 30, 255], 512 * 256).flatten().collect();
    let (width, height, small) = reduce(512, 256, &pixels);
    assert_eq!((width, height), (128, 64));
    assert!(small.chunks_exact(4).all(|pixel| pixel == [10, 20, 30, 255]));
    let png = semio_framework_pixels_png::encode_png_rgba8(width, height, &small).expect("encodes");
    assert!(of_bytes(&png, "image/png").is_some_and(|source| source.starts_with("data:image/png;base64,")));
}
