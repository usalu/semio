use crate::serializers::artifacts::semio::v1::{document::image_to_document, video::image_to_video};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_image_import::deserializers::artifacts::semio::v1::video::video_to_image;

fn image(frames: u8) -> SemioImageSnapshot {
    let frame = |index: u8| SemioImageFrame { delay_ms: 40, rgba8: vec![index, 2, 3, 255, 4, 5, 6, 255, 7, 8, 9, 128, 10, 11, 12, 0, 13, 14, 15, 255, 16, 17, 18, 255] };
    SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: 3, height: 2, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: (0..frames).map(frame).collect(), icc: None, metadata: Vec::new() }
}

#[test]
fn one_frame_survives_the_way_through_a_video() {
    let video = image_to_video(&image(1)).unwrap();
    assert!(video.notices.is_empty());
    let back = video_to_image(&video.value).unwrap();
    assert_eq!(back.value.frames[0].rgba8, image(1).frames[0].rgba8);
    assert!(back.notices.is_empty());
}

#[test]
fn the_stated_frame_is_the_first_and_the_others_are_named() {
    let video = image_to_video(&image(3)).unwrap().value;
    assert_eq!(video.streams[0].samples.iter().map(|sample| sample.pts).collect::<Vec<_>>(), [0, 40, 80]);
    let back = video_to_image(&video).unwrap();
    assert_eq!(back.value.frames[0].rgba8[0], 0);
    assert_eq!(back.notices[0].code.as_str(), "convert.framesDropped");
}

#[test]
fn an_undecodable_codec_is_refused() {
    let mut video = image_to_video(&image(1)).unwrap().value;
    video.streams[0].codec = "avc1".into();
    assert!(video_to_image(&video).unwrap_err().contains("avc1"));
}

#[test]
fn a_document_figure_is_a_png_of_the_first_frame() {
    let document = image_to_document(&image(1)).unwrap().value;
    let png = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png(&document.images[0].bytes).unwrap();
    assert_eq!((png.image.width, png.image.height), (3, 2));
}
