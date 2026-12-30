#[test]
fn owned_png_respects_parsed_pixel_limit_and_unique_header() {
    let image = gradient_checkerboard(2, 2);
    let png = encode_png(&image).unwrap();
    assert_eq!(decode_png_owned(png.clone(), 4).unwrap(), image);
    assert!(decode_png_owned(png.clone(), 3).is_err());
    let mut duplicate = png[..33].to_vec();
    duplicate.extend_from_slice(&png[8..33]);
    duplicate.extend_from_slice(&png[33..]);
    assert!(decode_png_owned(duplicate, 4).is_err());
    let end = png.len() - 12;
    let mut late = png[..end].to_vec();
    late.extend_from_slice(&png[8..33]);
    late.extend_from_slice(&png[end..]);
    assert!(decode_png_owned(late, 4).is_err());
}
