//! 📷️ png export: the committed unit cube as an isometric picture, read back by the third-party `png` crate.

use crate::unit_cube_semio_mesh;
use semio_s_artifact_procedural_3d_io_export::serializers::artifacts::png::v1_2::any as export;

#[test]
fn png_export_is_a_picture_of_the_cube_the_third_party_reader_decodes() {
    let bytes = export::serialize_mesh_bytes(&unit_cube_semio_mesh()).expect("the unit cube exports as png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().expect("the png crate reads our header");
    let mut pixels = vec![0; reader.output_buffer_size().expect("bounded picture")];
    let info = reader.next_frame(&mut pixels).expect("the png crate decodes our picture");
    let (width, height) = (info.width as usize, info.height as usize);
    assert_eq!((width, height), (512, 512));
    let channels = info.line_size / width;
    let pixel = |x: usize, y: usize| pixels[y * info.line_size + x * channels..][..3].to_vec();
    assert_eq!(pixel(0, 0), vec![255, 255, 255], "the ground is white");
    assert_ne!(pixel(width / 2, height / 2), vec![255, 255, 255], "the cube covers the centre");
}
