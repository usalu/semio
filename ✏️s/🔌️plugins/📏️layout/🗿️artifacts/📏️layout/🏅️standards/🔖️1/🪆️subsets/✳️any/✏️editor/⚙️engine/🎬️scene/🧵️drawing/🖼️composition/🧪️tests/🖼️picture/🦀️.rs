//! 🖼️ A placed drawing's photo travels as its imported file; only a crop decodes it.
use super::picture_proxy;

fn file(prefix: &str, proxy: &str) -> Vec<u8> {
    semio_framework_value::bytes::decode_base64(proxy.strip_prefix(prefix).expect("data url")).expect("base64")
}

fn photo() -> Vec<u8> {
    semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: 3, height: 2, pixels: (0..6u8).flat_map(|at| [at, 10 * at, 20 * at, 255]).collect() }).unwrap()
}

#[test]
fn an_uncropped_picture_travels_unchanged() {
    let original = photo();
    let (proxy, turn) = picture_proxy("image/png", &original, [3, 2], None).unwrap();
    assert_eq!(file("data:image/png;base64,", &proxy), original);
    assert_eq!(turn, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
}

#[test]
fn a_crop_is_cut_from_the_decoded_pixels() {
    let (proxy, _) = picture_proxy("image/png", &photo(), [3, 2], Some([1.0, 1.0, 2.0, 1.0])).unwrap();
    let cut = semio_framework_pixels::decode_png(&file("data:image/png;base64,", &proxy)).unwrap();
    assert_eq!((cut.width, cut.height), (2, 1));
    assert_eq!(cut.pixels, [4, 40, 80, 255, 5, 50, 100, 255]);
}
