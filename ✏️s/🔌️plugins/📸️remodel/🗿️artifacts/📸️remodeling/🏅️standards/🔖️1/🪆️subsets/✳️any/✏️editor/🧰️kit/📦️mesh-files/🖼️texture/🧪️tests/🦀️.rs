use super::*;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::{decode_png, encode_png};

fn shrink(texture: MeshTexture, edge: u32) -> MeshTexture {
    let mut scaler = MeshTextureScaler::new(texture, edge).expect("scaler");
    let mut before = 0;
    while !scaler.step().expect("step") {
        let (done, total) = scaler.progress();
        assert!(done >= before && done <= total);
        before = done;
    }
    let (done, total) = scaler.progress();
    assert_eq!(done, total);
    scaler.finish()
}

fn stripes() -> MeshTexture {
    let data = (0..4u32).flat_map(|y| (0..8u32).flat_map(move |x| [if x % 2 == 0 { 0 } else { 200 }, (y * 40) as u8, 7, 255])).collect();
    MeshTexture { bytes: encode_png(&ImageRgba8 { width: 8, height: 4, data }).expect("png"), mime: MeshTextureMime::Png }
}

#[test]
fn a_png_is_averaged_to_the_wanted_edge_with_its_aspect() {
    let smaller = shrink(stripes(), 4);
    let image = decode_png(&smaller.bytes).expect("decodes");
    assert_eq!((image.width, image.height), (4, 2));
    assert_eq!(&image.data[..4], &[100, 20, 7, 255]);
    assert_eq!(&image.data[16..20], &[100, 100, 7, 255]);
}

#[test]
fn a_texture_within_the_edge_keeps_its_bytes() {
    assert_eq!(shrink(stripes(), 8), stripes());
    assert_eq!(shrink(stripes(), 4096), stripes());
}

#[test]
fn the_fit_never_enlarges_and_keeps_a_side() {
    assert_eq!(mesh_texture_fit((100, 50), 200), (100, 50));
    assert_eq!(mesh_texture_fit((8192, 4096), 2048), (2048, 1024));
    assert_eq!(mesh_texture_fit((4096, 1), 1024), (1024, 1));
    assert_eq!(mesh_texture_edge("original"), Some(None));
    assert_eq!(mesh_texture_edge("2048"), Some(Some(2048)));
    assert_eq!(mesh_texture_edge("512"), None);
}
