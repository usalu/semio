use crate::serializers::artifacts::semio::v1::{document::drawing_to_document, image::drawing_to_image};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_document::schema::snapshot::DocBlock;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_drawing_import::deserializers::artifacts::semio::v1::image::image_to_drawing;

/// 📐️ An L-shaped, off-centre polygon, so a flipped or swapped axis shows.
fn drawing() -> SemioDrawingSnapshot {
    let at = |x, y| SemioPoint2 { x, y };
    let segments = vec![PathSegment::MoveTo { to: at(5.0, 4.0) }, PathSegment::LineTo { to: at(45.0, 4.0) }, PathSegment::LineTo { to: at(45.0, 14.0) }, PathSegment::LineTo { to: at(15.0, 14.0) }, PathSegment::LineTo { to: at(15.0, 28.0) }, PathSegment::LineTo { to: at(5.0, 28.0) }, PathSegment::Close];
    SemioDrawingSnapshot {
        canvas: DrawCanvas { width: 64.0, height: 32.0, background: Some(SemioRgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }) },
        styles: vec![DrawStyle { name: "ink".into(), fill: Some(SemioRgba { r: 0.8, g: 0.1, b: 0.1, a: 1.0 }), stroke: None, stroke_width: None, opacity: None, paint: None }],
        layers: vec![DrawLayer { id: "a".into(), name: "a".into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children: vec![DrawNode::Path { segments, style: Some("ink".into()) }] } }],
        ..SemioDrawingSnapshot::default()
    }
}

#[test]
fn raster_matches_resvg_of_the_svg_export() {
    let image = drawing_to_image(&drawing()).unwrap();
    assert_eq!((image.value.width, image.value.height), (64, 32));
    assert!(image.notices.iter().any(|notice| notice.code.as_str() == "convert.vectorRasterized"));
    let svg = semio_s_artifact_stdio_semio_drawing_svg_export::svg_from_drawing(&drawing()).unwrap().value.export_utf8().unwrap();
    let tree = resvg::usvg::Tree::from_data(&svg, &Default::default()).unwrap();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(64, 32).unwrap();
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    let ours = &image.value.frames[0].rgba8;
    let theirs = pixmap.data();
    let off = ours.iter().zip(theirs).filter(|(a, b)| a.abs_diff(**b) > 24).count();
    assert!(off * 200 <= ours.len(), "{off} of {} channels differ", ours.len());
}

#[test]
fn image_placed_in_a_drawing_paints_the_same_pixels() {
    let image = drawing_to_image(&drawing()).unwrap().value;
    let placed = image_to_drawing(&image).unwrap();
    assert!(placed.notices.is_empty());
    assert_eq!(drawing_to_image(&placed.value).unwrap().value, image);
}

#[test]
fn document_embeds_the_painting_as_a_figure() {
    let document = drawing_to_document(&drawing()).unwrap().value;
    let DocBlock::Image { image_id, width, height, .. } = &document.blocks[0] else { panic!("no figure") };
    assert_eq!((image_id.as_str(), *width, *height), (document.images[0].id.as_str(), Some(64.0), Some(32.0)));
    let decoded = resvg::tiny_skia::Pixmap::decode_png(&document.images[0].bytes).unwrap();
    assert_eq!(decoded.data(), drawing_to_image(&drawing()).unwrap().value.frames[0].rgba8.as_slice());
}
