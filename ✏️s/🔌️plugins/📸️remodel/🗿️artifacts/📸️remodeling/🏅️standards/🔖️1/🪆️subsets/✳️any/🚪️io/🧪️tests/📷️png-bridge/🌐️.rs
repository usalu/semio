//! 🌐️ Public PNG import ownership law.
use super::*;

const PNG_FIXTURE: &[u8] = include_bytes!("../🧫️fixtures/📷️two-by-two.png");

#[test]
fn png_import_publishes_owned_frame_bytes_for_reconstruction() {
    let scene = scene_from_png_bytes(PNG_FIXTURE).unwrap();
    let frame = &scene.streams[0].frames[0];
    let content = remodeling_asset_chunk_source(&scene, &frame.asset_id).unwrap();
    assert_eq!((content.width, content.height, content.mime.as_str()), (2, 2, "image/png"));
    let bytes: Vec<_> = content.leaves.iter().flat_map(|leaf| leaf.iter().copied()).collect();
    assert_eq!(bytes, PNG_FIXTURE);
}

#[test]
fn png_bridge_preserves_the_independent_fixture_pixels() {
    let source = ImageAsset { mime: "image/png".into(), data: base64_codec::base64_standard_encode(PNG_FIXTURE), width: 2, height: 2 };
    let decoded = semio_image_snapshot_from_image_asset(&source).unwrap();
    assert_eq!((decoded.width, decoded.height), (2, 2));
    assert_eq!(decoded.frames[0].rgba8, [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255]);
    let encoded = image_asset_from_semio_image_snapshot(&decoded).unwrap();
    assert_eq!(semio_image_snapshot_from_image_asset(&encoded).unwrap(), decoded);
}
