use super::*;
use semio_s_artifact_stdio_semio_document::schema::snapshot::DocBlock;
use semio_s_artifact_stdio_semio_presentation::schema::snapshot::{Slide, SlideFrame, SlideShape};

#[semio_framework_async_macros::async_test]
async fn writes_one_page_per_slide() {
    let slide = |id: &str, text: &str| Slide { id: id.into(), layout_id: None, shapes: vec![SlideShape::TextBox { frame: SlideFrame { width: 9_000_000.0, height: 1_000_000.0, ..Default::default() }, blocks: vec![DocBlock::paragraph(text)] }], notes: Vec::new() };
    let deck = SemioPresentationSnapshot { slides: vec![slide("slide1", "first"), slide("slide2", "second")], ..Default::default() };
    let pdf = ::semio_framework_async::poll::resolve_ready(SemioPresentationToPdf::serialize(&deck)).expect("serialize");
    assert_eq!(pdf.pages.len(), 2);
}
