use super::*;
use semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::PptxShape;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocRun, RunStyle};
use semio_s_artifact_stdio_semio_presentation::schema::snapshot::{PlaceholderKind, Slide, SlideFrame, SlidePictureImage, SlideShape, STDIO_SEMIOPRESENTATION_DOCUMENT_SCHEMA};

/// 🧪️ One slide with a bold text box, a picture and an empty title placeholder.
pub(crate) fn sample_semio() -> SemioPresentationSnapshot {
    let frame = |y: f64| SlideFrame { origin: SemioPoint2 { x: 0.0, y }, width: 100.0, height: 20.0 };
    SemioPresentationSnapshot {
        schema: STDIO_SEMIOPRESENTATION_DOCUMENT_SCHEMA.into(),
        masters: Vec::new(),
        layouts: Vec::new(),
        slides: vec![Slide {
            id: "slide1".into(),
            layout_id: None,
            shapes: vec![
                SlideShape::TextBox { frame: frame(0.0), blocks: vec![DocBlock::Paragraph { style_id: None, runs: vec![DocRun { text: "Hi".into(), style: RunStyle { bold: true, ..Default::default() } }] }] },
                SlideShape::Picture { frame: frame(30.0), image: SlidePictureImage { asset_id: "logo".into(), mime: "image/png".into(), bytes: vec![1, 2, 3] } },
                SlideShape::Placeholder { frame: frame(60.0), kind: PlaceholderKind::Title },
            ],
            notes: vec![DocBlock::paragraph("say hi")],
        }],
    }
}

#[semio_framework_async_macros::async_test]
async fn maps_shapes_positions_and_placeholder_kind() {
    let pptx = ::semio_framework_async::poll::resolve_ready(SemioPresentationToPptx::serialize(&sample_semio())).expect("serialize");
    let presentation = pptx.presentation().expect("typed presentation view");
    assert_eq!(presentation.slides.len(), 1);
    let shapes = &presentation.slides[0].shapes;
    assert_eq!(shapes.len(), 3);
    assert!(matches!(&shapes[0], PptxShape::TextBox { text_frame, position } if text_frame[0].runs[0].text == "Hi" && text_frame[0].runs[0].bold && position.cx == 100));
    assert!(matches!(&shapes[1], PptxShape::Picture { .. }));
    assert!(matches!(&shapes[2], PptxShape::Placeholder { kind, .. } if kind == "title"));
}
