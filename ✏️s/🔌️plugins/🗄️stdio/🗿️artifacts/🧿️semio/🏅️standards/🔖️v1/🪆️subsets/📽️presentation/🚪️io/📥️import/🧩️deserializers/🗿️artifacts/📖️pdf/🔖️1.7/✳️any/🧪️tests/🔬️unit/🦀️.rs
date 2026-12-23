use super::*;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::export::text_document;
use semio_s_artifact_stdio_semio_document::schema::snapshot::DocBlock;
use semio_s_artifact_stdio_semio_presentation::schema::snapshot::SlideShape;

#[semio_framework_async_macros::async_test]
async fn reads_the_text_of_each_page_as_one_slide() {
    let pdf = text_document(&[(960.0, 540.0, "first"), (960.0, 540.0, "second")]);
    let deck = ::semio_framework_async::poll::resolve_ready(SemioPresentationFromPdf::deserialize(&pdf)).expect("deserialize");
    assert_eq!(deck.slides.len(), 2);
    assert!(matches!(&deck.slides[1].shapes[0], SlideShape::TextBox { blocks, .. } if *blocks == [DocBlock::paragraph("second")]));
}
