use super::*;
use semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::construction::minimal::build_minimal_pptx;
use semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{PptxParagraph, PptxPresentation, PptxRun, PptxShape, PptxSlide, PptxTransform};
use semio_s_artifact_stdio_semio_document::schema::snapshot::DocBlock;
use semio_s_artifact_stdio_semio_presentation::schema::snapshot::SlideShape;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

fn sample_pptx() -> PptxSnapshot {
    build_minimal_pptx(PptxPresentation {
        slides: vec![PptxSlide {
            shapes: vec![
                PptxShape::TextBox { text_frame: vec![PptxParagraph { runs: vec![PptxRun { text: "Hello".into(), bold: true, italic: false, font_size: Some(2400) }] }], position: PptxTransform { x: 0, y: 0, cx: 100, cy: 20 } },
                PptxShape::Picture { blip_rel_id: "rId2".into(), position: PptxTransform { x: 0, y: 30, cx: 50, cy: 50 } },
                PptxShape::Placeholder { kind: "title".into(), text_frame: vec![PptxParagraph::text("Title text")], position: PptxTransform { x: 0, y: 0, cx: 200, cy: 40 } },
                PptxShape::Other { node: XmlNode::Element { name: "p:graphicFrame".into(), attrs: Vec::new(), children: Vec::new() } },
            ],
        }],
    })
}

#[semio_framework_async_macros::async_test]
async fn maps_text_and_title_and_leaves_out_what_has_no_content() {
    let semio = ::semio_framework_async::poll::resolve_ready(SemioPresentationFromPptx::deserialize(&sample_pptx())).expect("deserialize");
    assert!(semio.masters.is_empty() && semio.layouts.is_empty());
    assert_eq!(semio.slides.len(), 1);
    let slide = &semio.slides[0];
    assert_eq!(slide.id, "slide1");
    assert_eq!(slide.shapes.len(), 2, "the dangling picture and the empty graphic frame have no content: {:?}", slide.shapes);
    assert!(matches!(&slide.shapes[0], SlideShape::TextBox { blocks, .. } if matches!(&blocks[0], DocBlock::Paragraph { runs, .. } if runs[0].text == "Hello" && runs[0].style.bold)));
    assert!(matches!(&slide.shapes[1], SlideShape::TextBox { blocks, .. } if matches!(&blocks[0], DocBlock::Heading { level: 1, runs, .. } if runs[0].text == "Title text")));
}
